//! Explicit capabilities addressed to the verified Noise key. The peer only
//! sends operation names and opaque volume IDs, never host filesystem paths.
use super::{folder::Folder, ftp, Agent, Channel, Net, Result, FAILED, OFF, READY};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

pub const MANAGE: u8 = 9;
const DENIED: &str = "Host action required. Review this controller under Permissions on the host.";
const CHANGED: &str =
    "Storage changed or permission lost. Reconnect the original volume or review Permissions.";
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Volume {
    pub label: String,
    pub path: PathBuf,
    #[serde(default)]
    pub media: String,
    #[serde(default)]
    pub removable: bool,
}
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    pub network: String,
    pub read: Vec<String>,
    pub write: bool,
    pub delete: bool,
    pub site: bool,
    pub ftp: Vec<String>,
    #[serde(rename = "ftpWrite")]
    pub ftp_write: bool,
    pub future: bool,
    pub future_ftp: bool,
    pub remember: bool,
    pub auto: bool,
    pub port: u16,
    pub limit: usize,
    pub excluded: Vec<String>,
}
pub type Roots = BTreeMap<String, Arc<Folder>>;

#[derive(Default)]
pub struct Access {
    pub volumes: BTreeMap<String, Volume>,
    pub profile: Option<String>,
    pub session: String,
    pub active: BTreeMap<String, Policy>,
    pub roots: BTreeMap<String, Roots>,
    pub sockets: BTreeMap<String, std::net::TcpStream>,
    pub serial: Arc<std::sync::Mutex<()>>,
    pub ftp_owner: Option<String>,
    pub site_owner: Option<String>,
}
pub fn scope(net: Net) -> String {
    format!("{}/{}", net.ip, net.mask)
}
fn pin(v: &Volume) -> Result<(String, Folder)> {
    let f = Folder::new(&v.path, false, false, 0)?;
    let id = format!("{}:{}", v.media, f.id);
    Ok((id, f))
}
impl Access {
    pub fn choices(&self) -> Value {
        json!(self
            .volumes
            .iter()
            .map(|(id, v)| json!({"id":id,"label":v.label,"removable":v.removable}))
            .collect::<Vec<_>>())
    }
    pub fn roots_for(&self, policy: &Policy) -> Result<Roots> {
        let mut roots = Roots::new();
        for (id, v) in &self.volumes {
            if policy.read.contains(id) || (policy.future && v.removable) {
                let (actual, folder) = pin(v)?;
                if actual != *id {
                    return Err(CHANGED);
                }
                let mut folder = folder.grant(policy.write)?;
                folder.restrict(policy.delete && policy.write, &policy.excluded);
                roots.insert(v.label.clone(), Arc::new(folder));
            }
        }
        Ok(roots)
    }
    pub fn clear(&mut self, id: &str) {
        if let Some(socket) = self.sockets.remove(id) {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
        if let Some(roots) = self.roots.remove(id) {
            for folder in roots.values() {
                folder.revoke()
            }
        }
        self.active.remove(id);
    }
    pub fn reset(&mut self) {
        for (_, socket) in std::mem::take(&mut self.sockets) {
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
        for (_, roots) in std::mem::take(&mut self.roots) {
            for f in roots.values() {
                f.revoke()
            }
        }
        self.active.clear();
        self.ftp_owner = None;
        self.site_owner = None;
    }
}
impl Agent {
    pub fn network_scope(&self, net: Net) -> String {
        if cfg!(test) && self.access.profile.is_none() {
            return scope(net);
        }
        let profile = self.access.profile.as_ref().unwrap_or(&self.access.session);
        let digest = sha2::Sha256::digest(format!("{}:{profile}", scope(net)));
        super::folder::hex(&digest)
    }
    pub fn volume_folder(&self, id: &str) -> Result<Folder> {
        let volume = self.access.volumes.get(id).ok_or(CHANGED)?;
        let (actual, folder) = pin(volume)?;
        if actual != id {
            return Err(CHANGED);
        }
        Ok(folder)
    }
    pub fn set_volumes(&mut self, volumes: Vec<Volume>) -> Result<()> {
        let next: BTreeMap<_, _> = volumes
            .into_iter()
            .filter_map(|v| pin(&v).ok().map(|(id, _)| (id, v)))
            .collect();
        if self.access.volumes.keys().eq(next.keys()) {
            return Ok(());
        }
        self.access.volumes = next;
        let active = self.access.active.clone();
        for id in active.keys() {
            self.access.clear(id);
        }
        for (id, policy) in active {
            let roots = self.access.roots_for(&policy)?;
            self.access.roots.insert(id.clone(), roots);
            self.access.active.insert(id, policy);
        }
        Ok(())
    }
    pub fn revoke_access(&mut self, id: &str) -> Result<()> {
        self.access.clear(id);
        if self.access.ftp_owner.as_deref() == Some(id) {
            self.ftp = None;
            self.access.ftp_owner = None;
        }
        if self
            .hosting
            .owner
            .is_some_and(|key| super::folder::hex(&key) == id)
        {
            self.hosting = Default::default();
            self.access.site_owner = None;
        }
        if self.share.as_ref().is_some_and(|s| s.id() == id) {
            self.share = None;
        }
        self.keys.grants.remove(id);
        self.store.save(&self.keys)
    }
    pub fn approve(&mut self, cfg: Value) -> Result<()> {
        let id = cfg["id"].as_str().ok_or(DENIED)?.to_owned();
        let net = self
            .net
            .filter(|_| self.role.listens() && self.pending.is_none())
            .ok_or(OFF)?;
        if !self.keys.peers.iter().any(|peer| peer.id() == id) {
            return Err(DENIED);
        }
        let mut p: Policy = serde_json::from_value(cfg).map_err(|_| DENIED)?;
        if p.network != self.network_scope(net) {
            return Err("Network changed. Review the selected LAN.");
        }
        if p.read
            .iter()
            .chain(p.ftp.iter())
            .any(|v| !self.access.volumes.contains_key(v))
        {
            return Err(CHANGED);
        }
        if p.port == 0 {
            p.port = 2121
        }
        if p.limit == 0 {
            p.limit = 4
        }
        if p.port < 1024 || p.port == super::PORT || p.limit > 16 {
            return Err("Check the FTP port and client limit.");
        }
        if p.remember && !cfg!(test) && self.access.profile.is_none() {
            return Err(
                "Network identity unavailable. Uncheck Remember to grant this session only.",
            );
        }
        p.auto &= p.remember;
        let roots = self.access.roots_for(&p)?;
        if self.access.ftp_owner.as_deref() == Some(&id)
            && self.access.active.get(&id).is_some_and(|old| {
                old.ftp != p.ftp
                    || old.ftp_write != p.ftp_write
                    || old.future_ftp != p.future_ftp
                    || old.excluded != p.excluded
            })
        {
            self.ftp = None;
            self.access.ftp_owner = None;
        }
        self.access.clear(&id);
        if !p.site && self.access.site_owner.as_deref() == Some(&id) {
            self.access.site_owner = None;
            self.hosting = Default::default();
        }
        if self.share.as_ref().is_some_and(|share| share.id() == id) {
            self.share = None;
        }
        let previous = self.keys.grants.remove(&id);
        if p.remember {
            self.keys.grants.insert(id.clone(), p.clone());
        }
        if let Err(error) = self.store.save(&self.keys) {
            self.keys.grants.remove(&id);
            if let Some(previous) = previous {
                self.keys.grants.insert(id.clone(), previous);
            }
            return Err(error);
        }
        self.access.roots.insert(id.clone(), roots);
        self.access.active.insert(id, p);
        self.notice = "Permissions updated for this controller.";
        Ok(())
    }
    pub fn restore_grants(&mut self, auto: bool) -> Result<()> {
        let net = self.net.filter(|_| self.role.listens()).ok_or(OFF)?;
        for (id, p) in self.keys.grants.clone() {
            if (!auto || p.auto)
                && p.network == self.network_scope(net)
                && self.keys.peers.iter().any(|x| x.id() == id)
                && !self.access.active.contains_key(&id)
            {
                let roots = self.access.roots_for(&p)?;
                self.access.roots.insert(id.clone(), roots);
                self.access.active.insert(id, p);
            }
        }
        Ok(())
    }
    pub fn management(&mut self, id: &str, q: Value) -> Result<Value> {
        let net = self.net.ok_or(OFF)?;
        if !self.keys.peers.iter().any(|p| p.id() == id) {
            return Err(DENIED);
        }
        let policy = self
            .access
            .active
            .get(id)
            .filter(|p| p.network == self.network_scope(net))
            .cloned()
            .unwrap_or_default();
        let roots = self.access.roots.get(id);
        let options: Vec<_> = self
            .access
            .volumes
            .iter()
            .filter(|(k, v)| policy.ftp.contains(k) || (policy.future_ftp && v.removable))
            .map(|(k, v)| json!({"id":k,"label":v.label}))
            .collect();
        let owner = self.access.ftp_owner.as_deref() == Some(id);
        match q["op"].as_str() {
            Some("status") => (),
            Some("start") if self.ftp.is_some() => {
                return Err("FTP is already running. Refresh its status.")
            }
            Some("start") => {
                if options.is_empty() {
                    return Err(DENIED);
                }
                self.ftp_request = Some((id.to_owned(), std::time::Instant::now() + super::TTL));
            }
            Some("stop") if owner => {
                self.ftp = None;
                self.access.ftp_owner = None;
            }
            Some("disconnect") if owner => self
                .ftp
                .as_ref()
                .ok_or(OFF)?
                .disconnect(q["client"].as_u64().ok_or(DENIED)?),
            _ => return Err(DENIED),
        }
        let managed = self.access.ftp_owner.as_deref() == Some(id);
        Ok(
            json!({"platform":std::env::consts::OS,"identity":self.identity(),
                "volumes":roots.map(|m|m.keys().collect::<Vec<_>>()).unwrap_or_default(),
                "site":policy.site||self.hosting.owner.is_some_and(|k|super::folder::hex(&k)==id),
                "ftpVolumes":options,"port":policy.port,"limit":policy.limit,"ftpWrite":policy.ftp_write,
                "running":self.ftp.is_some(),"managed":managed,
                "ftp":if managed{self.ftp.as_ref().map(ftp::Server::report)}else{None}
            }),
        )
    }
    pub fn identity(&self) -> String {
        format!(
            "{} · {}",
            if cfg!(target_os = "android") {
                "Android"
            } else {
                "Ubuntu"
            },
            &super::folder::hex(&sha2::Sha256::digest(self.keys.secret))[..8]
        )
    }
    pub fn receive_management(&mut self, mut c: Channel) -> Result<()> {
        let id = super::folder::hex(&c.peer);
        if !self.keys.peers.iter().any(|p| p.key == c.peer) {
            return Err(DENIED);
        }
        c.send(READY)?;
        let q: Value = serde_json::from_slice(&c.data()?).map_err(|_| FAILED)?;
        let result = self
            .management(&id, q)
            .unwrap_or_else(|error| json!({"error":error}));
        c.send_data(&serde_json::to_vec(&result).map_err(|_| FAILED)?)
    }
}
use sha2::Digest;
pub fn libraries(home: &Path) -> Vec<Volume> {
    let mut list = vec![];
    for name in [
        "Documents",
        "Pictures",
        "Videos",
        "Music",
        "Desktop",
        "Downloads",
    ] {
        let path = home.join(name);
        if path.is_dir() && path.canonicalize().ok().as_ref() == Some(&path) {
            list.push(Volume {
                label: name.into(),
                path,
                media: "library".into(),
                removable: false,
            })
        }
    }
    list
}

#[cfg(target_os = "linux")]
pub fn desktop_volumes(home: &Path) -> Vec<Volume> {
    let mut volumes = libraries(home);
    let mounts = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    for line in mounts.lines() {
        let Some((mount, device)) = line.split_once(" - ") else {
            continue;
        };
        let Some(source) = device.split_ascii_whitespace().nth(1) else {
            continue;
        };
        if !source.starts_with("/dev/") {
            continue;
        }
        let Some(raw) = mount.split_ascii_whitespace().nth(4) else {
            continue;
        };
        let path = PathBuf::from(raw.replace("\\040", " ").replace("\\134", "\\"));
        let data_drive = ["/run/media", "/media", "/mnt"].iter().any(|base| {
            path.strip_prefix(base)
                .is_ok_and(|relative| relative.components().next().is_some())
        });
        if !data_drive
            || home.starts_with(&path)
            || path.canonicalize().ok().as_ref() != Some(&path)
        {
            continue;
        }
        let Some(name) = path.file_name().and_then(|v| v.to_str()) else {
            continue;
        };
        if name.starts_with('.') || name.chars().any(char::is_control) {
            continue;
        }
        let label = format!("Drive · {name}");
        if volumes.iter().any(|v| v.label == label) {
            continue;
        }
        volumes.push(Volume {
            label,
            path,
            media: format!(
                "drive:{}",
                super::folder::hex(&sha2::Sha256::digest(source.as_bytes()))
            ),
            removable: false,
        });
    }
    volumes
}
