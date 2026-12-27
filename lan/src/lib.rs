//! Foreground-only LAN pairing. The UI serializes commands on a worker and
//! polls tick while visible. Dropping the agent closes all network sockets.
mod access;
#[cfg(target_os = "android")]
mod android;
mod channel;
mod files;
pub mod folder;
mod ftp;
mod hosting;
mod network;
pub mod planner;
mod store;
#[cfg(test)]
mod tests;

use channel::Channel;
use network::{interfaces, Net};
use serde_json::{json, Value};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, UdpSocket};
use std::path::Path;
use std::time::{Duration, Instant};
use store::{Keys, Peer, Store};

type Result<T> = std::result::Result<T, &'static str>;
const PORT: u16 = 42561;
const TTL: Duration = Duration::from_secs(120);
const FAILED: &str = "Connection failed. Check the address and the other device.";
const OFF: &str = "Enable the appropriate LAN role first.";
const FTP_RUNNING: u8 = 10;
const ASK_FTP: u8 = 8;
const PAIR: u8 = 1;
const RECONNECT: u8 = 2;
const READY: u8 = 3;
const APPROVED: u8 = 4;

#[derive(PartialEq, Clone, Copy)]
enum Role {
    Off,
    Controller,
    Host,
    Hybrid,
}
impl Role {
    fn listens(self) -> bool {
        matches!(self, Self::Host | Self::Hybrid)
    }
    fn initiates(self) -> bool {
        matches!(self, Self::Controller | Self::Hybrid)
    }
    fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Host => "Host",
            Self::Controller => "Controller",
            Self::Hybrid => "Hybrid",
        }
    }
}

struct Pending {
    channel: Channel,
    ip: Ipv4Addr,
    deadline: Instant,
    confirmed: bool,
    remote: bool,
}

pub struct Agent {
    access: access::Access,
    ftp: Option<ftp::Server>,
    ftp_root: Option<folder::Folder>,
    ftp_request: Option<(String, Instant)>,
    share: Option<files::Share>,
    sessions: std::collections::HashMap<String, std::sync::Arc<files::Session>>,
    folders: std::collections::HashMap<String, std::sync::Arc<folder::Folder>>,
    hosting: hosting::Hosting,
    store: Store,
    keys: Keys,
    net: Option<Net>,
    role: Role,
    listener: Option<TcpListener>,
    responder: Option<UdpSocket>,
    search: Option<(UdpSocket, Instant)>,
    nearby: Vec<Ipv4Addr>,
    invite: Option<Instant>,
    pending: Option<Pending>,
    notice: &'static str,
}

impl Agent {
    pub fn open(path: &Path) -> Result<Self> {
        let (store, keys) = Store::load(path)?;
        Ok(Self {
            access: Default::default(),
            ftp: None,
            ftp_root: None,
            ftp_request: None,
            share: None,
            sessions: Default::default(),
            folders: Default::default(),
            hosting: Default::default(),
            store,
            keys,
            net: None,
            role: Role::Off,
            listener: None,
            responder: None,
            search: None,
            nearby: vec![],
            invite: None,
            pending: None,
            notice: "LAN access is off.",
        })
    }

    fn stop(&mut self) {
        self.access.reset();
        self.ftp = None;
        self.ftp_root = None;
        self.ftp_request = None;
        self.share = None;
        for (_, session) in self.sessions.drain() {
            session.close();
        }
        for (_, folder) in self.folders.drain() {
            folder.revoke();
        }
        self.hosting = Default::default();
        self.listener = None;
        self.responder = None;
        self.search = None;
        self.nearby.clear();
        self.pending = None;
        self.invite = None;
        self.net = None;
        self.role = Role::Off;
        self.notice = "LAN access is off.";
    }

    fn automatic_network(&mut self) -> Option<Net> {
        if self.net.is_some() || !self.keys.grants.values().any(|policy| policy.auto) {
            return None;
        }
        for net in interfaces() {
            #[cfg(target_os = "linux")]
            {
                self.access.profile = network::connection_profile(net);
            }
            if self.access.profile.is_none() {
                continue;
            }
            let scope = self.network_scope(net);
            if self.keys.grants.iter().any(|(id, p)| {
                p.auto && p.network == scope && self.keys.peers.iter().any(|peer| peer.id() == *id)
            }) {
                return Some(net);
            }
        }
        None
    }
    fn disable_automatic(&mut self) -> Result<()> {
        if !self.keys.grants.values().any(|p| p.auto) {
            return Ok(());
        }
        for p in self.keys.grants.values_mut() {
            p.auto = false;
        }
        for p in self.access.active.values_mut() {
            p.auto = false;
        }
        self.store.save(&self.keys)
    }

    fn start(&mut self, role: Role, net: Net) -> Result<()> {
        self.start_lan(role, net, false)
    }

    fn start_lan(&mut self, role: Role, net: Net, automatic: bool) -> Result<()> {
        self.stop();
        self.access.session = folder::hex(&channel::identity()?);
        #[cfg(target_os = "linux")]
        {
            self.access.profile = network::connection_profile(net);
        }
        self.notice = "LAN enabled. No resources are shared.";
        if role.listens() {
            let tcp = TcpListener::bind((net.ip, PORT))
                .map_err(|_| "Cannot listen here. Check the network or port 42561.")?;
            tcp.set_nonblocking(true).map_err(|_| FAILED)?;
            self.listener = Some(tcp);
            let bind = if cfg!(test) {
                net.ip
            } else {
                Ipv4Addr::UNSPECIFIED
            };
            self.responder = UdpSocket::bind((bind, PORT))
                .ok()
                .filter(|s| s.set_nonblocking(true).is_ok());
            if self.responder.is_none() {
                self.notice = "Discovery unavailable. Use the manual address.";
            }
        }
        self.net = Some(net);
        self.role = role;
        if role.listens() && (automatic || !cfg!(target_os = "android")) {
            if let Err(error) = self.restore_grants(automatic) {
                self.stop();
                return Err(error);
            }
            if automatic && self.access.active.is_empty() {
                self.stop();
                return Err(OFF);
            }
        }
        Ok(())
    }

    fn probe(&mut self, target: Ipv4Addr) -> Result<()> {
        let net = self.net.ok_or(OFF)?;
        self.nearby.clear();
        let socket = UdpSocket::bind((net.ip, 0)).map_err(|_| FAILED)?;
        socket
            .set_broadcast(true)
            .and_then(|_| socket.set_nonblocking(true))
            .and_then(|_| socket.send_to(network::QUERY, (target, PORT)))
            .map_err(|_| "Discovery unavailable. Enter an address manually.")?;
        self.search = Some((socket, Instant::now() + Duration::from_secs(4)));
        self.notice = "Looking for nearby hosts…";
        Ok(())
    }

    fn remember(&mut self, key: [u8; 32], address: Ipv4Addr) -> Result<()> {
        let mut peers = self.keys.peers.clone();
        peers.retain(|p| p.key != key);
        let peer = Peer { key, address };
        if let Some(s) = self.sessions.remove(&peer.id()) {
            s.close();
        }
        peers.push(peer);
        self.store.update(&mut self.keys, peers)?;
        self.notice = "Peer verified. Existing grants are unchanged.";
        Ok(())
    }

    fn begin(&mut self, channel: Channel, ip: Ipv4Addr, deadline: Instant) {
        self.invite = None;
        self.pending = Some(Pending {
            channel,
            ip,
            deadline,
            confirmed: false,
            remote: false,
        });
        self.notice = "Check the codes on both devices.";
    }

    fn dial(&mut self, address: &str, pair: bool) -> Result<()> {
        let net = self.net.ok_or(OFF)?;
        let ip = address
            .trim()
            .parse()
            .map_err(|_| "Enter a private IPv4 address.")?;
        let mut channel = Channel::open(net.connect(ip)?, &self.keys.secret, true)?;
        if !pair && !self.keys.peers.iter().any(|p| p.key == channel.peer) {
            return Err("Untrusted device. Check the address or pair again.");
        }
        channel.send(if pair { PAIR } else { RECONNECT })?;
        if channel.receive()? != READY {
            return Err(FAILED);
        }
        if pair {
            self.begin(channel, ip, Instant::now() + TTL);
            Ok(())
        } else {
            self.remember(channel.peer, ip)
        }
    }

    fn listen(&mut self, net: Net) -> Result<()> {
        let Some(listener) = &self.listener else {
            return Ok(());
        };
        let (socket, ip) = match listener.accept() {
            Ok((stream, SocketAddr::V4(addr))) if net.permits(*addr.ip()) => (stream, *addr.ip()),
            _ => return Ok(()),
        };
        self.respond(socket, ip)
    }

    fn respond(&mut self, socket: std::net::TcpStream, ip: Ipv4Addr) -> Result<()> {
        let mut channel = Channel::open(socket, &self.keys.secret, false)?;
        match channel.receive()? {
            ASK_FTP if self.keys.peers.iter().any(|p| p.key == channel.peer) => {
                if self.ftp.is_some() {
                    channel.send(FTP_RUNNING)?;
                } else {
                    self.ftp_request = Some((folder::hex(&channel.peer), Instant::now() + TTL));
                    channel.send(READY)?;
                }
            }
            access::MANAGE => return self.receive_management(channel),
            files::FILES => return self.accept_files(channel),
            hosting::SITE => return self.receive_site(channel),
            PAIR => {
                self.invite
                    .take()
                    .filter(|t| *t > Instant::now())
                    .ok_or("Pairing is closed.")?;
                channel.send(READY)?;
                self.begin(channel, ip, Instant::now() + TTL);
            }
            RECONNECT if self.keys.peers.iter().any(|p| p.key == channel.peer) => {
                channel.send(READY)?;
                self.remember(channel.peer, ip)?;
            }
            _ => return Err("Untrusted connection rejected."),
        }
        Ok(())
    }

    fn progress(&mut self, code: Option<&str>) -> Result<()> {
        let mut p = self.pending.take().ok_or("No pending request.")?;
        if Instant::now() >= p.deadline {
            return Err("Pairing expired. Start again.");
        }
        if let Some(input) = code {
            if p.confirmed || input != p.channel.expected {
                return Err("Wrong code. Pairing cancelled.");
            }
            p.channel.send(APPROVED)?;
            p.confirmed = true;
        }
        if p.channel.ready()? {
            if p.remote || p.channel.receive()? != APPROVED {
                return Err(FAILED);
            }
            p.remote = true;
        }
        if Instant::now() >= p.deadline {
            return Err("Pairing expired. Start again.");
        }
        if p.confirmed && p.remote {
            self.remember(p.channel.peer, p.ip)
        } else {
            self.pending = Some(p);
            Ok(())
        }
    }

    fn tick(&mut self) -> Result<()> {
        let Some(net) = self.net else {
            return Ok(());
        };
        if let Some(socket) = &self.responder {
            network::datagrams(net, socket, true, &mut self.nearby);
        }
        if let Some((socket, end)) = &self.search {
            network::datagrams(net, socket, false, &mut self.nearby);
            if Instant::now() >= *end {
                self.search = None;
                if self.notice == "Looking for nearby hosts…" {
                    self.notice = if self.nearby.is_empty() {
                        "No hosts found. Try a manual address."
                    } else {
                        "Choose a host to connect."
                    };
                }
            }
        }
        if self
            .ftp_request
            .as_ref()
            .is_some_and(|(_, t)| Instant::now() >= *t)
        {
            self.ftp_request = None;
        }
        if self.invite.is_some_and(|t| Instant::now() >= t) {
            self.invite = None;
            self.notice = "Pairing expired. Start again.";
        }
        if self.pending.is_some() {
            self.progress(None)
        } else {
            self.listen(net)
        }
    }

    fn apply(&mut self, action: &str, arg: &str) -> Result<()> {
        match action {
            "ftp_folder" if self.role.listens() && !cfg!(target_os = "android") => {
                let cfg: Value = serde_json::from_str(arg).map_err(|_| FAILED)?;
                self.ftp_root = Some(folder::Folder::new(
                    Path::new(cfg["path"].as_str().ok_or(FAILED)?),
                    false,
                    false,
                    0,
                )?);
                self.notice = "FTP folder selected.";
                Ok(())
            }
            "ftp_start" if self.role.listens() && self.ftp.is_none() && self.pending.is_none() => {
                let cfg: Value = serde_json::from_str(arg).map_err(|_| FAILED)?;
                if let Some(volume) = cfg["volume"].as_str() {
                    self.ftp_root = Some(self.volume_folder(volume)?);
                }
                let mut folder = self
                    .ftp_root
                    .as_ref()
                    .ok_or("Select an FTP folder first.")?
                    .grant(cfg["write"] == true)?;
                if let Some(requester) = cfg["requester"].as_str() {
                    if !self
                        .ftp_request
                        .as_ref()
                        .is_some_and(|(id, expires)| id == requester && *expires > Instant::now())
                    {
                        return Err("FTP request expired or changed. Review the current request.");
                    }
                    if let Some(policy) = self.access.active.get(requester) {
                        if !policy.ftp.is_empty() || policy.future_ftp {
                            let id = cfg["volume"]
                                .as_str()
                                .ok_or("Choose an approved FTP volume.")?;
                            let removable =
                                self.access.volumes.get(id).is_some_and(|v| v.removable);
                            if !(policy.ftp.contains(&id.to_owned())
                                || policy.future_ftp && removable)
                                || cfg["write"] == true && !policy.ftp_write
                            {
                                return Err("FTP export exceeds this controller's approved scope.");
                            }
                        }
                        folder.restrict(cfg["write"] == true, &policy.excluded);
                    }
                }
                self.ftp = Some(ftp::Server::start(self.net.ok_or(OFF)?, folder, &cfg)?);
                self.access.ftp_owner = self
                    .ftp_request
                    .take()
                    .filter(|(id, expiry)| {
                        *expiry > Instant::now() && cfg["requester"].as_str() == Some(id.as_str())
                    })
                    .map(|(id, _)| id);
                self.notice = "Unencrypted FTP enabled.";
                Ok(())
            }
            "ftp_deny" => {
                self.ftp_request = None;
                Ok(())
            }
            "ftp_stop" => {
                self.access.ftp_owner = None;
                if self.ftp.take().is_some() {
                    self.notice = "FTP stopped.";
                }
                Ok(())
            }
            "ftp_disconnect" => {
                self.ftp
                    .as_ref()
                    .ok_or(OFF)?
                    .disconnect(arg.parse().map_err(|_| FAILED)?);
                Ok(())
            }
            "auto_access" => {
                let net = self.automatic_network().ok_or(OFF)?;
                self.start_lan(Role::Host, net, true)
            }
            "resume_access" => self.restore_grants(false),
            "pause_access" => {
                if self.access.site_owner.take().is_some() {
                    self.hosting = Default::default();
                }

                let ids: Vec<_> = self.access.active.keys().cloned().collect();
                for id in ids {
                    self.access.clear(&id);
                }
                self.notice = "File access paused.";
                self.disable_automatic()
            }
            "end_hosting" => {
                self.access.site_owner = None;
                self.hosting = Default::default();
                Ok(())
            }
            "approve_access" => self.approve(serde_json::from_str(arg).map_err(|_| FAILED)?),
            "revoke_access" => {
                if self.access.ftp_owner.as_deref() == Some(arg) {
                    self.ftp = None;
                    self.access.ftp_owner = None;
                }
                if self.access.site_owner.as_deref() == Some(arg) {
                    self.access.site_owner = None;
                    self.hosting = Default::default();
                }

                self.access.clear(arg);
                self.keys.grants.remove(arg);
                self.store.save(&self.keys)?;
                self.notice = "File access revoked.";
                Ok(())
            }
            "view" => Ok(()),
            "tick" => self.tick(),
            "close_files" => {
                if let Some(folder) = self.folders.remove(arg) {
                    folder.revoke();
                }
                Ok(())
            }
            "unshare" => {
                self.share = None;
                self.notice = "File sharing stopped.";
                Ok(())
            }
            "leave" if matches!(self.role, Role::Controller) => {
                self.pending = None;
                self.invite = None;
                Ok(())
            }
            "leave"
                if self.hosting.owner.is_some()
                    || self.ftp.is_some()
                    || !self.access.active.is_empty() =>
            {
                self.share = None;
                self.pending = None;
                self.invite = None;
                Ok(())
            }
            "leave" => {
                self.stop();
                Ok(())
            }
            "grant" => self.grant(arg),
            "invite" if self.hosting.owner.is_some() => Err("End hosting before pairing."),
            "stop" => {
                self.stop();
                self.disable_automatic()
            }
            "cancel" => {
                self.invite = None;
                self.pending = None;
                self.notice = "Pairing cancelled.";
                Ok(())
            }
            "revoke" => {
                if self.ftp_request.as_ref().is_some_and(|(id, _)| id == arg) {
                    self.ftp_request = None;
                }
                let mut peers = self.keys.peers.clone();
                peers.retain(|p| p.id() != arg);
                if peers.len() == self.keys.peers.len() {
                    return Err("Unknown peer.");
                }
                self.pending = None;
                self.invite = None;
                if let Some(session) = self.sessions.remove(arg) {
                    session.close();
                }
                if let Some(folder) = self.folders.remove(arg) {
                    folder.revoke();
                }
                if self.share.as_ref().is_some_and(|s| s.id() == arg) {
                    self.share = None;
                }
                self.revoke_access(arg)?;
                self.store.update(&mut self.keys, peers)?;
                self.notice = "Device trust revoked.";
                Ok(())
            }
            "confirm" => self.progress(Some(arg)),
            _ if self.pending.is_some() => Err("Finish or cancel this pairing first."),
            "Controller" | "Host" | "Hybrid" => {
                let role = match action {
                    "Controller" => Role::Controller,
                    "Host" => Role::Host,
                    _ => Role::Hybrid,
                };
                let net = interfaces()
                    .into_iter()
                    .find(|n| n.ip.to_string() == arg)
                    .ok_or("Select an available private network.")?;
                self.start(role, net)
            }
            "invite" if self.role.listens() => {
                self.invite = Some(Instant::now() + TTL);
                self.notice = "Ready for one pairing request.";
                Ok(())
            }
            "scan" if self.role.initiates() => self.probe(self.net.ok_or(OFF)?.broadcast()),
            "pair" | "reconnect" if self.role.initiates() => self.dial(arg, action == "pair"),
            _ => Err(OFF),
        }
    }

    pub fn run(&mut self, action: &str, arg: &str) -> Value {
        let nets = interfaces();
        #[cfg(target_os = "linux")]
        if let Some(active) = self.net {
            if network::connection_profile(active) != self.access.profile {
                self.stop();
                self.notice = "Network profile changed. Review LAN access on this network.";
            }
        }
        if self.net.is_some_and(|active| {
            !nets
                .iter()
                .any(|n| n.ip == active.ip && n.mask == active.mask)
        }) {
            self.stop();
            self.notice = "Network changed. Choose a network again.";
        }
        if action == "access_choices" {
            return json!({"volumes": self.access.choices(), "network": self.net.map(|net|self.network_scope(net))});
        }
        if action == "choose" {
            let opts: Value = serde_json::from_str(arg).unwrap_or_default();
            let id = opts["peer"].as_str().unwrap_or("");
            if !self.role.initiates() || !self.keys.peers.iter().any(|p| p.id() == id) {
                return json!({"error":OFF});
            }
            return match folder::Folder::new(
                Path::new(opts["path"].as_str().unwrap_or("")),
                true,
                true,
                0,
            ) {
                Ok(folder) => {
                    if let Some(old) = self
                        .folders
                        .insert(id.to_owned(), std::sync::Arc::new(folder))
                    {
                        old.revoke();
                    }
                    json!({"ok":true})
                }
                Err(e) => json!({"error":e}),
            };
        }
        if action == "site" {
            return self
                .site_command(arg)
                .unwrap_or_else(|e| json!({"error":e}));
        }
        if let Err(e) = self.apply(action, arg) {
            self.notice = e;
        }
        let seconds = |t: Instant| t.saturating_duration_since(Instant::now()).as_secs() + 1;
        let pending = self.pending.as_ref().map(|p| {
            json!({
                "code": p.channel.display, "confirmed": p.confirmed,
                "seconds": seconds(p.deadline), "address": p.ip
            })
        });
        let trusted: Vec<_> = self
            .keys
            .peers
            .iter()
            .map(|p| json!({"id":p.id(),"address":p.address,"policy":self.access.active.get(&p.id())}))
            .collect();
        let hosting = self
            .hosting
            .owner
            .and_then(|_| self.net.map(|net| self.hosting.report(net.ip)));
        json!({"canRemember":self.access.profile.is_some(),"fileGrants":self.access.active.len(),"remembered":self.keys.grants.len(),"volumes":self.access.choices(),"scope":self.net.map(|net|self.network_scope(net)),"ftp":self.ftp.as_ref().map(ftp::Server::report),"ftpFolder":self.ftp_root.is_some(),"ftpRequest":self.ftp_request.as_ref().map(|(id,_)|id),"shared":self.share.as_ref().map(|s|&s.label),"hosting":hosting,"role":self.role.label(),"local":self.net.map(|n|n.ip),
              "interfaces":nets.iter().map(|n|n.ip).collect::<Vec<_>>(),
              "notice":self.notice,"nearby":self.nearby,"trusted":trusted,
              "invite":self.invite.map(seconds),"pending":pending})
    }
}

// Serialize UI calls so polling and an explicit user decision never mutate
// the same pairing session concurrently. No service survives the app process.
pub fn execute(path: &Path, action: &str, arg: &str) -> Result<Value> {
    use std::sync::Mutex;
    static AGENT: Mutex<Option<Agent>> = Mutex::new(None);
    static DIRECTORY: std::sync::LazyLock<Mutex<files::Directory>> =
        std::sync::LazyLock::new(Default::default);
    if action == "files" {
        let operation = DIRECTORY.lock().map_err(|_| FAILED)?.prepare(arg);
        return Ok(operation
            .and_then(files::Operation::run)
            .unwrap_or_else(|e| json!({"error":e})));
    }
    let mut slot = AGENT
        .lock()
        .map_err(|_| "Restart Latilume to reset LAN access.")?;
    if slot.is_none() {
        let mut agent = Agent::open(path)?;
        #[cfg(target_os = "linux")]
        {
            if let Some(home) = std::env::var_os("HOME") {
                agent.set_volumes(access::desktop_volumes(Path::new(&home)))?;
            }
        }
        #[cfg(target_os = "linux")]
        if let Some(net) = agent.automatic_network() {
            if agent.start_lan(Role::Host, net, true).is_err() {
                agent.stop();
                agent.notice = "Automatic access unavailable. Review Permissions.";
            }
        }
        *slot = Some(agent);
    }
    let agent = slot.as_mut().unwrap();
    if action == "auto_available" {
        return Ok(json!({"available":agent.automatic_network().is_some()}));
    }
    if action == "network_profile" && cfg!(target_os = "android") {
        let profile = (!arg.is_empty()).then(|| arg.to_owned());
        if agent.net.is_some() && agent.access.profile != profile {
            agent.stop();
            agent.notice = "Network changed. Review LAN access on this network.";
            *DIRECTORY.lock().map_err(|_| FAILED)? = agent.directory();
        }
        agent.access.profile = profile;
        return Ok(json!({"ok":true}));
    }
    if action == "set_volumes" && cfg!(target_os = "android") {
        agent.set_volumes(serde_json::from_str(arg).map_err(|_| FAILED)?)?;
        return Ok(json!({"ok":true}));
    }
    if action == "manage_host" || action == "ftp_request" {
        let command: Value = if action == "manage_host" {
            serde_json::from_str(arg).map_err(|_| FAILED)?
        } else {
            Value::Null
        };
        let target_id = if action == "manage_host" {
            command["id"].as_str().ok_or(FAILED)?
        } else {
            arg
        };
        let net = agent.net.filter(|_| agent.role.initiates()).ok_or(OFF)?;
        let target = agent
            .keys
            .peers
            .iter()
            .find(|p| p.id() == target_id)
            .ok_or(OFF)?
            .clone();
        let secret = agent.keys.secret;
        drop(slot);
        let result = (|| {
            let mut c = Channel::open(net.connect(target.address)?, &secret, true)?;
            if c.peer != target.key {
                return Err(FAILED);
            }
            if action == "manage_host" {
                c.send(access::MANAGE)?;
                if c.receive()? != READY {
                    return Err(FAILED);
                }
                c.send_data(&serde_json::to_vec(&command["request"]).map_err(|_| FAILED)?)?;
                return serde_json::from_slice(&c.data()?).map_err(|_| FAILED);
            }
            c.send(ASK_FTP)?;
            match c.receive()? {
                FTP_RUNNING => Ok(json!({"ok":true,"running":true})),
                READY => Ok(json!({"ok":true,"running":false})),
                _ => Err(FAILED),
            }
        })();
        return Ok(result.unwrap_or_else(|e| json!({"error":e})));
    }
    if action == "ftp_start" && cfg!(target_os = "android") {
        agent.ftp_root = None;
        let cfg: Value = serde_json::from_str(arg).map_err(|_| FAILED)?;
        agent.ftp_root = Some(if let Some(volume) = cfg["volume"].as_str() {
            agent.volume_folder(volume)?
        } else {
            let label = cfg["label"]
                .as_str()
                .filter(|v| matches!(*v, "Inbox" | "Projects"))
                .ok_or(FAILED)?;
            let root = path.join("Shared").join(label);
            std::fs::create_dir_all(&root).map_err(|_| FAILED)?;
            folder::Folder::new(&root, false, false, 0)?
        });
    }
    if action == "share" || action == "native_share" {
        if let Err(e) = agent.share(path, arg) {
            agent.notice = e;
        }
        return Ok(agent.run("view", ""));
    }
    let result = agent.run(action, arg);
    *DIRECTORY.lock().map_err(|_| FAILED)? = agent.directory();
    Ok(result)
}
