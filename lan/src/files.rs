//! File sessions are independent of pairing and website grants.
use super::{folder::Folder, Agent, Channel, Result, FAILED, OFF, READY};
use serde_json::{json, Value};
use std::{
    net::{Shutdown, TcpStream},
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

pub const FILES: u8 = 7;
const DENIED: &str = "No file access. Check for v1.0 or later and ask the host to share a folder.";
const INTERRUPTED: &str = "Connection interrupted. Check the share and retry.";
pub struct Share {
    owner: [u8; 32],
    pub label: String,
    folder: Arc<Folder>,
    serial: Arc<Mutex<()>>,
    socket: Option<TcpStream>,
}
impl Share {
    pub fn id(&self) -> String {
        super::folder::hex(&self.owner)
    }
}
impl Drop for Share {
    fn drop(&mut self) {
        self.folder.revoke();
        if let Some(s) = self.socket.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}
type Reply = (Value, Vec<u8>);

fn send(c: &mut Channel, v: &Value) -> Result<()> {
    let data = serde_json::to_vec(v).map_err(|_| FAILED)?;
    if data.len() > 4_000_000 {
        return Err("Listing too large.");
    }
    for chunk in data.chunks(58000) {
        c.send_data(chunk)?;
    }
    c.send_data(&[])
}
fn receive(c: &mut Channel) -> Result<Value> {
    let mut data = Vec::new();
    loop {
        let chunk = c.data_timeout(Duration::from_secs(60))?;
        if chunk.is_empty() {
            break;
        }
        data.extend(chunk);
        if data.len() > 4_000_000 {
            return Err(FAILED);
        }
    }
    serde_json::from_slice(&data).map_err(|_| FAILED)
}
enum SharedRoots {
    Folder(Arc<Folder>),
    Volumes(super::access::Roots),
}
impl SharedRoots {
    fn run(&self, mut q: Value, bytes: &[u8]) -> Result<Reply> {
        let Self::Volumes(roots) = self else {
            if let Self::Folder(folder) = self {
                return folder.run(&q, bytes);
            }
            return Err(DENIED);
        };
        let path = q["path"].as_str().ok_or(DENIED)?;
        if path.is_empty() && q["op"] == "list" {
            let items: Vec<_> = roots
                .keys()
                .map(|name| json!({"name":name,"folder":true,"size":0,"volume":true}))
                .collect();
            return Ok((
                json!({"items":items,"catalog":true,"write":false,"delete":false}),
                vec![],
            ));
        }
        let (name, relative) = path.split_once('/').unwrap_or((path, ""));
        let folder = roots.get(name).ok_or(DENIED)?;
        q["path"] = json!(relative);
        folder.run(&q, bytes)
    }
}
fn serve(mut channel: Channel, folder: SharedRoots, serial: Arc<Mutex<()>>) -> Result<()> {
    channel.send(READY)?;
    loop {
        let q: Value = serde_json::from_slice(&channel.data_timeout(Duration::from_secs(30))?)
            .map_err(|_| FAILED)?;
        let bytes = if q["op"] == "append" {
            channel.data()?
        } else {
            vec![]
        };
        let reading = q["op"] == "read";
        let result = {
            let _guard = serial.lock().map_err(|_| FAILED)?;
            folder.run(q, &bytes)
        };
        match result {
            Ok((v, b)) => {
                send(&mut channel, &v)?;
                if reading {
                    channel.send_data(&b)?;
                }
            }
            Err(e) => send(&mut channel, &json!({"error":e}))?,
        }
    }
}

pub struct Client {
    channel: Channel,
}
impl Client {
    pub fn start(mut channel: Channel, _peer: String) -> Result<Self> {
        channel.send(FILES)?;
        if channel.receive().ok() != Some(READY) {
            return Err(DENIED);
        }
        Ok(Self { channel })
    }
    pub fn call(&mut self, q: &Value, bytes: &[u8]) -> Result<Reply> {
        let c = &mut self.channel;
        c.send_data(&serde_json::to_vec(q).map_err(|_| FAILED)?)?;
        if q["op"] == "append" {
            c.send_data(bytes)?;
        }
        let result = receive(c)?;
        let b = if q["op"] == "read" && result.get("error").is_none() {
            c.data()?
        } else {
            vec![]
        };
        Ok((result, b))
    }
}

impl Agent {
    pub fn share(&mut self, base: &Path, arg: &str) -> Result<()> {
        if !self.role.listens() || self.pending.is_some() {
            return Err(OFF);
        }
        let cfg: Value = serde_json::from_str(arg).map_err(|_| DENIED)?;
        let owner = self
            .keys
            .peers
            .iter()
            .find(|p| cfg["id"] == p.id())
            .ok_or(DENIED)?
            .key;
        let (path, label) = if cfg.get("path").is_some() && !cfg!(target_os = "android") {
            (
                Path::new(cfg["path"].as_str().ok_or(DENIED)?).to_owned(),
                "Selected folder",
            )
        } else {
            let label = cfg["label"]
                .as_str()
                .filter(|s| matches!(*s, "Inbox" | "Projects"))
                .ok_or(DENIED)?;
            let path = base.join("Shared").join(label);
            std::fs::create_dir_all(&path).map_err(|_| DENIED)?;
            (path, label)
        };
        let quota = cfg["quota"]
            .as_u64()
            .filter(|n| *n > 0 && *n <= 1_000_000)
            .ok_or(DENIED)?;
        let folder = Folder::new(
            &path,
            cfg["write"] == true,
            cfg["write"] == true && cfg["delete"] == true,
            quota * 1_000_000,
        )?;
        self.share = Some(Share {
            owner,
            label: label.into(),
            folder: Arc::new(folder),
            serial: Arc::new(Mutex::new(())),
            socket: None,
        });
        self.notice = "Folder shared while Devices is open.";
        Ok(())
    }
    pub fn accept_files(&mut self, c: Channel) -> Result<()> {
        let id = super::folder::hex(&c.peer);
        let (folder, serial, old) = if let Some(roots) = self.access.roots.get(&id) {
            if roots.is_empty() {
                return Err(DENIED);
            }
            (
                SharedRoots::Volumes(roots.clone()),
                self.access.serial.clone(),
                self.access.sockets.insert(id, c.socket()?),
            )
        } else {
            let share = self
                .share
                .as_mut()
                .filter(|s| s.owner == c.peer)
                .ok_or(DENIED)?;
            (
                SharedRoots::Folder(share.folder.clone()),
                share.serial.clone(),
                share.socket.replace(c.socket()?),
            )
        };
        if let Some(old) = old {
            let _ = old.shutdown(Shutdown::Both);
        }
        thread::Builder::new()
            .name("file-session".into())
            .spawn(move || {
                let _ = serve(c, folder, serial);
            })
            .map_err(|_| FAILED)?;
        Ok(())
    }
    // Publish revocable handles after a device state change. Explorer calls
    // never wait behind discovery, pairing or a blocked website request.
    pub fn directory(&mut self) -> Directory {
        let mut directory = Directory::default();
        if let Some(net) = self.net.filter(|_| self.role.initiates()) {
            for peer in &self.keys.peers {
                let id = peer.id();
                let session = self.sessions.entry(id.clone()).or_default().clone();
                directory.hosts.insert(
                    id,
                    Remote {
                        session,
                        net,
                        key: peer.key,
                        address: peer.address,
                        secret: self.keys.secret,
                    },
                );
            }
            directory.folders.clone_from(&self.folders);
        }
        directory
    }
    #[cfg(test)]
    pub fn prepare(&mut self, arg: &str) -> Result<Operation> {
        self.directory().prepare(arg)
    }
}

#[derive(Default)]
pub struct Directory {
    hosts: std::collections::HashMap<String, Remote>,
    folders: std::collections::HashMap<String, Arc<Folder>>,
}
impl Directory {
    pub fn prepare(&self, arg: &str) -> Result<Operation> {
        let cmd: Value = serde_json::from_str(arg).map_err(|_| FAILED)?;
        let id = cmd["peer"]
            .as_str()
            .filter(|id| self.hosts.contains_key(*id))
            .ok_or(OFF)?;
        let other = cmd["partner"].as_str().unwrap_or("");
        let endpoint = |peer: &str| -> Result<Endpoint> {
            if peer.is_empty() {
                return Ok(Endpoint::Local(self.folders.get(id).cloned()));
            }
            Ok(Endpoint::Remote(Box::new(
                self.hosts.get(peer).ok_or(DENIED)?.clone(),
            )))
        };
        let (a, b) = if cmd["remote"] == true {
            (id, other)
        } else {
            (other, id)
        };
        if a == b {
            return Err(DENIED);
        }
        Ok(Operation {
            source: endpoint(a)?,
            dest: endpoint(b)?,
            request: cmd["request"].clone(),
        })
    }
}

use std::sync::atomic::{AtomicBool, Ordering};
#[derive(Default)]
pub struct Session {
    client: Mutex<Option<Client>>,
    socket: Mutex<Option<TcpStream>>,
    closed: AtomicBool,
}
impl Session {
    pub fn close(&self) {
        self.closed.store(true, Ordering::Release);
        if let Ok(mut s) = self.socket.lock() {
            if let Some(stream) = s.take() {
                let _ = stream.shutdown(Shutdown::Both);
            }
        }
    }
}
#[derive(Clone)]
struct Remote {
    net: super::Net,
    key: [u8; 32],
    secret: [u8; 32],
    address: std::net::Ipv4Addr,
    session: Arc<Session>,
}
enum Endpoint {
    Local(Option<Arc<Folder>>),
    Remote(Box<Remote>),
}
impl Endpoint {
    fn call(&self, q: &Value, b: &[u8]) -> Result<Reply> {
        let Self::Remote(r) = self else {
            if let Self::Local(Some(folder)) = self {
                return folder.run(q, b);
            }
            return Err("Choose a local folder first.");
        };
        let mut slot = r.session.client.lock().map_err(|_| FAILED)?;
        if r.session.closed.load(Ordering::Acquire) {
            return Err(DENIED);
        }
        let mut client = match slot
            .take()
            .filter(|c| matches!(c.channel.ready(), Ok(false)))
        {
            Some(c) => c,
            None => {
                let stream = r.net.connect(r.address)?;
                {
                    let mut socket = r.session.socket.lock().map_err(|_| FAILED)?;
                    if r.session.closed.load(Ordering::Acquire) {
                        return Err(DENIED);
                    }
                    *socket = Some(stream.try_clone().map_err(|_| FAILED)?);
                }
                let channel = Channel::open(stream, &r.secret, true)?;
                if channel.peer != r.key {
                    return Err(DENIED);
                }
                Client::start(channel, String::new())?
            }
        };
        let result = client.call(q, b).map_err(|_| INTERRUPTED)?;
        *slot = Some(client);
        Ok(result)
    }
}
pub struct Operation {
    source: Endpoint,
    dest: Endpoint,
    request: Value,
}
impl Operation {
    pub fn run(self) -> Result<Value> {
        let q = self.request;
        if q["op"] != "pump" {
            return Ok(self.source.call(&q, &[])?.0);
        }
        let mut read = q["source"].clone();
        let mut append = q["dest"].clone();
        if !read.is_object() || !append.is_object() {
            return Err(FAILED);
        }
        read["op"] = json!("read");
        append["op"] = json!("append");
        let (v, bytes) = self.source.call(&read, &[])?;
        if v.get("error").is_some() {
            return Ok(v);
        }
        if bytes.is_empty() && read["offset"] != 0 {
            return Err("Source truncated.");
        }
        // Release the source session before acquiring a destination session.
        Ok(self.dest.call(&append, &bytes)?.0)
    }
}
