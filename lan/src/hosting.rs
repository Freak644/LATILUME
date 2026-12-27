//! A single, memory-only HTML page. Never resolve browser paths on disk.
use super::{Agent, Channel, Net, Result, FAILED, OFF, PORT, READY};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

pub const SITE: u8 = 6;
const DENIED: &str = "Hosting not granted. Check the selected phone and its notification.";
#[derive(Deserialize, Serialize)]
pub struct Request {
    pub operation: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub html: String,
}

struct Server {
    port: u16,
    page: Arc<String>,
    quit: Arc<AtomicBool>,
    hits: Arc<AtomicUsize>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Release);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn serve(mut stream: TcpStream, page: &str) -> std::io::Result<bool> {
    // Bound slow readers and idle clients. Only accept a single GET.
    let end = Instant::now() + Duration::from_millis(750);
    let mut headers = [0u8; 8192];
    let mut used = 0;
    while !headers[..used].windows(4).any(|w| w == b"\r\n\r\n") {
        let Some(left) = end.checked_duration_since(Instant::now()) else {
            return Ok(false);
        };
        stream.set_read_timeout(Some(left))?;
        let n = stream.read(&mut headers[used..])?;
        if n == 0 {
            return Ok(false);
        }
        used += n;
    }
    stream.set_write_timeout(Some(Duration::from_millis(400)))?;
    let request = std::str::from_utf8(&headers[..used])
        .unwrap_or("")
        .lines()
        .next()
        .unwrap_or("");
    let ok = matches!(
        request,
        "GET / HTTP/1.1" | "GET / HTTP/1.0" | "GET /index.html HTTP/1.1"
    );
    let (status, body) = if ok {
        ("200 OK", page)
    } else {
        ("404 Not Found", "Not found")
    };
    write!(stream,"HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; img-src data:; sandbox; frame-ancestors 'none'; form-action 'none'; base-uri 'none'\r\n\r\n{body}",body.len())?;
    Ok(ok)
}

impl Server {
    fn start(net: Net, port: u16, html: String) -> Result<Self> {
        if port < 1024 || port == PORT || html.trim().is_empty() || html.len() > 48000 {
            return Err("Use a nonempty HTML page up to 48000 bytes and a free port from 1024 to 65535 except 42561.");
        }
        let listener = TcpListener::bind((net.ip, port))
            .map_err(|_| "Port unavailable. Choose another port and retry.")?;
        listener.set_nonblocking(true).map_err(|_| FAILED)?;
        let page = Arc::new(html);
        let quit = Arc::new(AtomicBool::new(false));
        let hits = Arc::new(AtomicUsize::new(0));
        let (stop, body, count) = (quit.clone(), page.clone(), hits.clone());
        let worker = thread::Builder::new()
            .name("static-site".into())
            .spawn(move || {
                while !stop.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((client, SocketAddr::V4(from))) if net.permits(*from.ip()) => {
                            if serve(client, &body).unwrap_or(false) {
                                count.fetch_add(1, Ordering::Relaxed);
                            }
                        }
                        Ok(_) => (),
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(60))
                        }
                        Err(_) => break,
                    }
                }
            })
            .map_err(|_| "Cannot start site worker.")?;
        Ok(Self {
            port,
            page,
            quit,
            hits,
            worker: Some(worker),
        })
    }
}

#[derive(Default)]
pub struct Hosting {
    pub owner: Option<[u8; 32]>,
    site: Option<Server>,
    events: Vec<&'static str>,
}

impl Hosting {
    fn event(&mut self, msg: &'static str) {
        if self.events.last() != Some(&msg) {
            self.events.push(msg);
        }
        if self.events.len() > 8 {
            self.events.remove(0);
        }
    }

    pub fn report(&self, ip: Ipv4Addr) -> Value {
        let mut view = json!({"logs":self.events,"health":"Ready","url":null,"hits":0});
        if let Some(site) = &self.site {
            view["health"] = json!(if site.worker.as_ref().is_some_and(|w| !w.is_finished()) {
                "Running"
            } else {
                "Failed"
            });
            view["url"] = json!(format!("http://{}:{}/", ip, site.port));
            view["hits"] = json!(site.hits.load(Ordering::Relaxed));
            view["bytes"] = json!(site.page.len());
        }
        view
    }

    fn apply(&mut self, net: Net, req: Request) -> Result<()> {
        match req.operation.as_str() {
            "start" => {
                if let Some(site) = &self.site {
                    if site.port == req.port
                        && *site.page == req.html
                        && site.worker.as_ref().is_some_and(|h| !h.is_finished())
                    {
                        return Ok(());
                    }
                    return Err("Stop the existing site before changing it.");
                }
                self.site = Some(Server::start(net, req.port, req.html)?);
                self.event("Page received and listener started.");
            }
            "stop" => {
                self.site = None;
                self.event("Site stopped. Page cleared.");
            }
            "status" => (),
            _ => return Err("Unknown hosting request."),
        }
        Ok(())
    }
}

impl Agent {
    pub fn grant(&mut self, id: &str) -> Result<()> {
        if !self.role.listens() || self.hosting.owner.is_some() || self.pending.is_some() {
            return Err(DENIED);
        }
        let peer = self
            .keys
            .peers
            .iter()
            .find(|p| p.id() == id)
            .ok_or(DENIED)?;
        self.hosting.owner = Some(peer.key);
        self.invite = None;
        self.hosting.event("Hosting granted for this session.");
        self.notice = "Hosting session enabled.";
        Ok(())
    }

    pub fn receive_site(&mut self, mut channel: Channel) -> Result<()> {
        let net = self.net.ok_or(OFF)?;
        let id = super::folder::hex(&channel.peer);
        let permitted = self
            .access
            .active
            .get(&id)
            .is_some_and(|policy| policy.site && policy.network == self.network_scope(net));
        if self.hosting.owner != Some(channel.peer) {
            if self.hosting.owner.is_some() || !permitted {
                return Err(DENIED);
            }
            self.hosting.owner = Some(channel.peer);
            self.access.site_owner = Some(id);
        }
        channel.send(READY)?;
        let mut req: Request = serde_json::from_slice(&channel.data()?).map_err(|_| FAILED)?;
        if req.operation == "start" {
            req.html = String::from_utf8(channel.data()?).map_err(|_| FAILED)?;
        }
        let error = self.hosting.apply(net, req).err();
        if let Some(msg) = error {
            self.hosting.event(msg);
        }
        let mut report = self.hosting.report(net.ip);
        report["error"] = json!(error);
        channel.send_data(&serde_json::to_vec(&report).map_err(|_| FAILED)?)
    }

    pub fn send_site(&self, mut channel: Channel, id: &str, mut request: Request) -> Result<Value> {
        if !self
            .keys
            .peers
            .iter()
            .any(|p| p.key == channel.peer && p.id() == id)
        {
            return Err("Wrong host. Check the trusted device and address.");
        }
        channel.send(SITE)?;
        if channel.receive().ok() != Some(READY) {
            return Err(DENIED);
        }
        let html = std::mem::take(&mut request.html);
        channel.send_data(&serde_json::to_vec(&request).map_err(|_| FAILED)?)?;
        if request.operation == "start" {
            channel.send_data(html.as_bytes())?;
        }
        serde_json::from_slice(&channel.data()?).map_err(|_| FAILED)
    }

    pub fn site_command(&self, arg: &str) -> Result<Value> {
        #[derive(Deserialize)]
        struct Command {
            id: String,
            address: Ipv4Addr,
            request: Request,
        }
        if !self.role.initiates() {
            return Err(OFF);
        }
        let cmd: Command = serde_json::from_str(arg).map_err(|_| "Check port and IPv4 address.")?;
        let stream = self.net.ok_or(OFF)?.connect(cmd.address)?;
        let channel = Channel::open(stream, &self.keys.secret, true)?;
        self.send_site(channel, &cmd.id, cmd.request)
    }
}
