//! Foreground-only LAN pairing. The UI serializes commands on a worker and
//! polls tick while visible. Dropping the agent closes all network sockets.
#[cfg(target_os = "android")]
mod android;
mod channel;
mod files;
pub mod folder;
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
    share: Option<files::Share>,
    client: Option<files::Client>,
    local_folder: Option<std::sync::Arc<folder::Folder>>,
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
            share: None,
            client: None,
            local_folder: None,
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
        self.share = None;
        self.client = None;
        self.local_folder = None;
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

    fn start(&mut self, role: Role, net: Net) -> Result<()> {
        self.stop();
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
        peers.push(Peer { key, address });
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
            "view" => Ok(()),
            "tick" => self.tick(),
            "close_files" => {
                self.local_folder = None;
                self.client = None;
                Ok(())
            }
            "unshare" => {
                self.share = None;
                self.notice = "File sharing stopped.";
                Ok(())
            }
            "leave" if self.hosting.owner.is_some() => {
                self.share = None;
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
                Ok(())
            }
            "cancel" => {
                self.invite = None;
                self.pending = None;
                self.notice = "Pairing cancelled.";
                Ok(())
            }
            "revoke" => {
                let mut peers = self.keys.peers.clone();
                peers.retain(|p| p.id() != arg);
                if peers.len() == self.keys.peers.len() {
                    return Err("Unknown peer.");
                }
                self.pending = None;
                self.invite = None;
                if self
                    .keys
                    .peers
                    .iter()
                    .any(|p| p.id() == arg && self.hosting.owner == Some(p.key))
                {
                    self.stop();
                }
                self.client = None;
                self.share = None;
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
        if self.net.is_some_and(|active| {
            !nets
                .iter()
                .any(|n| n.ip == active.ip && n.mask == active.mask)
        }) {
            self.stop();
            self.notice = "Network changed. Choose a network again.";
        }
        if action == "files" {
            return self.files(arg).unwrap_or_else(|e| json!({"error":e}));
        }
        if action == "choose" {
            self.local_folder = None;
            return match folder::Folder::new(Path::new(arg), true, true, 0) {
                Ok(folder) => {
                    self.local_folder = Some(std::sync::Arc::new(folder));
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
            .map(|p| json!({"id":p.id(),"address":p.address}))
            .collect();
        let hosting = self
            .hosting
            .owner
            .and_then(|_| self.net.map(|net| self.hosting.report(net.ip)));
        json!({"shared":self.share.as_ref().map(|s|&s.label),"hosting":hosting,"role":self.role.label(),"local":self.net.map(|n|n.ip),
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
    let mut slot = AGENT
        .lock()
        .map_err(|_| "Restart Latilume to reset LAN access.")?;
    if slot.is_none() {
        *slot = Some(Agent::open(path)?);
    }
    let agent = slot.as_mut().unwrap();
    if action == "share" {
        if let Err(e) = agent.share(path, arg) {
            agent.notice = e;
        }
        return Ok(agent.run("view", ""));
    }
    Ok(agent.run(action, arg))
}
