//! Passive-only, authenticated, LAN-bound FTP. Control and data use plaintext.
//! No command text, paths or credentials go into status or diagnostic records.
use super::{folder::Folder, Net, Result, PORT};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, VecDeque},
    io::{BufRead, BufReader, Read, Seek, SeekFrom, Write},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
const BAD: &str = "Unavailable or not permitted.";
const CONFIG:&str="Confirm plaintext LAN access. Use a non-anonymous username, 12+ character password, port 1024–65535 and 1–16 clients.";
const TIMEOUT: Duration = Duration::from_secs(30);

struct Client {
    control: TcpStream,
    data: Mutex<Option<TcpStream>>,
    closed: AtomicBool,
    bytes: AtomicU64,
    activity: Mutex<&'static str>,
}
impl Client {
    fn stop(&self) {
        self.closed.store(true, Ordering::Release);
        let _ = self.control.shutdown(Shutdown::Both);
        if let Some(d) = self.data.lock().unwrap().take() {
            let _ = d.shutdown(Shutdown::Both);
        }
    }
    fn active(&self) -> bool {
        !self.closed.load(Ordering::Acquire)
    }
    fn progress(&self, activity: &'static str, n: u64) {
        *self.activity.lock().unwrap() = activity;
        self.bytes.store(n, Ordering::Relaxed);
    }
}
struct State {
    net: Net,
    port: u16,
    limit: usize,
    write: bool,
    login: [u8; 32],
    folder: Folder,
    stopped: AtomicBool,
    clients: Mutex<BTreeMap<u64, Arc<Client>>>,
    events: Mutex<VecDeque<&'static str>>,
}
impl State {
    fn log(&self, e: &'static str) {
        let mut events = self.events.lock().unwrap();
        if events.len() == 12 {
            events.pop_front();
        }
        events.push_back(e);
    }
}
pub struct Server {
    state: Arc<State>,
    listener: Option<thread::JoinHandle<()>>,
}
impl Drop for Server {
    fn drop(&mut self) {
        self.state.stopped.store(true, Ordering::Release);
        self.state.folder.revoke();
        if let Some(worker) = self.listener.take() {
            let _ = worker.join();
        }
        for client in self.state.clients.lock().unwrap().values() {
            client.stop()
        }
    }
}
fn login(user: &str, pass: &str) -> [u8; 32] {
    Sha256::digest(format!("{user}\0{pass}").as_bytes()).into()
}
impl Server {
    pub fn start(net: Net, folder: Folder, q: &Value) -> Result<Self> {
        let user = q["user"].as_str().ok_or(CONFIG)?;
        let pass = q["password"].as_str().ok_or(CONFIG)?;
        let port = q["port"]
            .as_u64()
            .filter(|p| (1024..=65535).contains(p))
            .ok_or(CONFIG)? as u16;
        let limit = q["limit"]
            .as_u64()
            .filter(|n| (1..=16).contains(n))
            .ok_or(CONFIG)? as usize;
        if user.is_empty()
            || user.len() > 64
            || !user
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
            || matches!(user.to_ascii_lowercase().as_str(), "anonymous" | "ftp")
            || !(12..=128).contains(&pass.len())
            || pass.chars().any(char::is_control)
            || q["trusted"] != true
            || port == PORT
            || q["ip"] != net.ip.to_string()
            || net.mask.is_unspecified()
        {
            return Err(CONFIG);
        }
        let socket = socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None)
            .map_err(|_| BAD)?;
        socket.set_reuse_address(true).map_err(|_| BAD)?;
        socket
            .bind(&SocketAddr::from((net.ip, port)).into())
            .map_err(|_| "Port unavailable. Choose another port.")?;
        socket.listen(16).map_err(|_| BAD)?;
        let listener = TcpListener::from(socket);
        listener.set_nonblocking(true).map_err(|_| BAD)?;
        let state = Arc::new(State {
            net,
            port,
            limit,
            write: q["write"] == true,
            login: login(user, pass),
            folder,
            stopped: AtomicBool::new(false),
            clients: Default::default(),
            events: Default::default(),
        });
        state.log("FTP started");
        let shared = state.clone();
        let worker = thread::Builder::new()
            .name("ftp-listener".into())
            .spawn(move || accept(listener, shared))
            .map_err(|_| BAD)?;
        Ok(Self {
            state,
            listener: Some(worker),
        })
    }
    pub fn disconnect(&self, id: u64) {
        if let Some(c) = self.state.clients.lock().unwrap().get(&id) {
            c.stop()
        }
    }
    pub fn report(&self) -> Value {
        let s = &self.state;
        let clients:Vec<_>=s.clients.lock().unwrap().iter().map(|(id,c)|json!({"id":id,"activity":*c.activity.lock().unwrap(),"bytes":c.bytes.load(Ordering::Relaxed)})).collect();
        json!({"address":format!("ftp://{}:{}",s.net.ip,s.port),"clients":clients,"limit":s.limit,"write":s.write,"logs":*s.events.lock().unwrap()})
    }
}
fn accept(listener: TcpListener, state: Arc<State>) {
    let mut id = 0;
    while !state.stopped.load(Ordering::Acquire) {
        let (mut stream, ip) = match listener.accept() {
            Ok((stream, SocketAddr::V4(from))) if state.net.permits(*from.ip()) => {
                (stream, *from.ip())
            }
            _ => {
                thread::sleep(Duration::from_millis(30));
                continue;
            }
        };
        if stream
            .set_write_timeout(Some(Duration::from_secs(2)))
            .is_err()
            || stream
                .set_read_timeout(Some(Duration::from_secs(120)))
                .is_err()
        {
            continue;
        }
        if state.clients.lock().unwrap().len() >= state.limit {
            let _ = stream.set_nonblocking(true);
            let _ = stream.write_all(b"421 Connection limit\r\n");
            state.log("Connection limit reached");
            continue;
        }
        let Ok(control) = stream.try_clone() else {
            continue;
        };
        let client = Arc::new(Client {
            control,
            data: Default::default(),
            closed: AtomicBool::new(false),
            bytes: AtomicU64::new(0),
            activity: Mutex::new("Login"),
        });
        id += 1;
        state.clients.lock().unwrap().insert(id, client.clone());
        let s = state.clone();
        if thread::Builder::new()
            .name("ftp-client".into())
            .spawn(move || {
                let _ = session(&s, &client, &mut stream, ip);
                client.stop();
                s.clients.lock().unwrap().remove(&id);
                s.log("Client disconnected");
            })
            .is_err()
        {
            state.clients.lock().unwrap().remove(&id);
            state.log("Worker unavailable");
        }
    }
}

fn path(cwd: &str, arg: &str) -> Result<String> {
    let mut parts: Vec<_> = if arg.starts_with('/') || cwd.is_empty() {
        vec![]
    } else {
        cwd.split('/').collect()
    };
    for part in arg.split('/') {
        match part {
            "" | "." => (),
            ".." => {
                parts.pop().ok_or(BAD)?;
            }
            x if x.starts_with(".latilume-")
                || x.contains('\\')
                || x.chars().any(char::is_control) =>
            {
                return Err(BAD)
            }
            x => parts.push(x),
        }
    }
    let p = parts.join("/");
    if p.len() > 4096 {
        return Err(BAD);
    }
    Ok(p)
}
fn data_socket(listener: TcpListener, ip: std::net::Ipv4Addr, c: &Client) -> Result<TcpStream> {
    listener.set_nonblocking(true).map_err(|_| BAD)?;
    let start = Instant::now();
    while c.active() && start.elapsed() < Duration::from_secs(12) {
        if let Ok((d, from)) = listener.accept() {
            if from.ip() != ip {
                continue;
            }
            d.set_read_timeout(Some(TIMEOUT)).map_err(|_| BAD)?;
            d.set_write_timeout(Some(TIMEOUT)).map_err(|_| BAD)?;
            *c.data.lock().unwrap() = Some(d.try_clone().map_err(|_| BAD)?);
            return Ok(d);
        }
        thread::sleep(Duration::from_millis(15))
    }
    Err(BAD)
}
fn copy(mut input: impl Read, mut output: impl Write, c: &Client) -> Result<()> {
    let mut buffer = [0; 32768];
    while c.active() {
        let n = input.read(&mut buffer).map_err(|_| BAD)?;
        if n == 0 && c.active() {
            return Ok(());
        }
        output.write_all(&buffer[..n]).map_err(|_| BAD)?;
        c.bytes.fetch_add(n as u64, Ordering::Relaxed);
    }
    Err(BAD)
}
fn transfer(
    s: &State,
    c: &Client,
    op: &str,
    p: &str,
    offset: u64,
    mut data: TcpStream,
) -> Result<()> {
    match op {
        "STOR" => {
            c.progress("Uploading", offset);
            s.folder
                .ftp_upload(p, offset, |file| copy(&mut data, file, c))
        }
        "RETR" => {
            c.progress("Downloading", offset);
            let mut f = s.folder.ftp_read(p)?;
            if offset > f.metadata().map_err(|_| BAD)?.len() {
                return Err(BAD);
            }
            f.seek(SeekFrom::Start(offset)).map_err(|_| BAD)?;
            copy(f, data, c)
        }
        _ => s.folder.ftp_entries(p, |name, dir, size| {
            let line = match op {
                "NLST" => name.to_string(),
                "MLSD" => format!(
                    "type={};size={size}; {name}",
                    if dir { "dir" } else { "file" }
                ),
                _ => format!(
                    "{} 1 owner group {size} Jan 01  1970 {name}",
                    if dir { "drwx------" } else { "-rw-------" }
                ),
            };
            writeln!(data, "{line}\r").map_err(|_| BAD)
        }),
    }
}
const FEATURES: &str =
    "211-Features\r\n EPSV\r\n UTF8\r\n REST STREAM\r\n SIZE\r\n MLST type*;size*;\r\n211 End";
fn session(
    s: &State,
    c: &Client,
    stream: &mut TcpStream,
    ip: std::net::Ipv4Addr,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut authenticated = false;
    let mut attempts = 0;
    let mut user = String::new();
    let mut cwd = String::new();
    let mut passive = None;
    let mut offset = 0;
    let mut rename = None;
    stream.write_all(b"220 Latilume FTP - unencrypted\r\n")?;
    while c.active() {
        let mut line = String::new();
        if reader.by_ref().take(2049).read_line(&mut line)? == 0
            || line.len() > 2048
            || !line.ends_with('\n')
        {
            break;
        }
        let command = line.trim_end_matches(['\r', '\n']);
        let (op, arg) = command.split_once(' ').unwrap_or((command, ""));
        let op = op.to_ascii_uppercase();
        let reply = match op.as_str() {
            "QUIT" => {
                stream.write_all(b"221 Goodbye\r\n")?;
                break;
            }
            "USER" => {
                authenticated = false;
                user = arg.into();
                rename = None;
                passive = None;
                offset = 0;
                "331 Password required".into()
            }
            "PASS" if !user.is_empty() => {
                authenticated = login(&user, arg) == s.login;
                user.clear();
                if authenticated {
                    c.progress("Idle", 0);
                    s.log("Login accepted");
                    "230 Logged in".into()
                } else {
                    attempts += 1;
                    s.log("Login refused");
                    "530 Login refused".into()
                }
            }
            "FEAT" => FEATURES.into(),
            "SYST" => "215 UNIX Type: L8".into(),
            "NOOP" | "OPTS" => "200 OK".into(),
            _ if !authenticated => "530 Login required".into(),
            "TYPE" if matches!(arg, "I" | "A" | "L 8") => "200 Type set".into(),
            "PWD" | "XPWD" => format!("257 \"/{}\"", cwd.replace('"', "\"\"")),
            "PASV" | "EPSV" => {
                let listener = TcpListener::bind((s.net.ip, 0))?;
                let port = listener.local_addr()?.port();
                passive = Some(listener);
                if op == "EPSV" {
                    format!("229 Entering Extended Passive Mode (|||{port}|)")
                } else {
                    format!(
                        "227 Entering Passive Mode ({},{},{})",
                        s.net.ip.to_string().replace('.', ","),
                        port / 256,
                        port % 256
                    )
                }
            }
            "REST" => match arg.parse::<u64>() {
                Ok(n) => {
                    offset = n;
                    "350 Restart accepted".into()
                }
                Err(_) => "501 Invalid offset".into(),
            },
            _ => {
                let p = path(&cwd, if op == "CDUP" { ".." } else { arg });
                let result: Result<String> = (|| {
                    let p = p?;
                    match op.as_str() {
                        "CWD" | "CDUP" => {
                            s.folder.ftp_directory(&p)?;
                            cwd = p;
                            Ok("250 Directory changed".into())
                        }
                        "SIZE" => Ok(format!("213 {}", s.folder.ftp_part(&p)?)),
                        "MKD" => {
                            s.folder
                                .run(&json!({"op":"mkdir","path":p,"root":s.folder.id}), &[])?;
                            Ok("257 Directory created".into())
                        }
                        "RNFR" if s.write => {
                            rename = Some(p);
                            Ok("350 Destination required".into())
                        }
                        "RNTO" | "RMD" | "DELE" => {
                            let from = if op == "RNTO" {
                                rename.take().ok_or(BAD)?
                            } else {
                                p.clone()
                            };
                            s.folder.ftp_change(&from, &op, &p)?;
                            s.log("Directory entry changed");
                            Ok("250 Done".into())
                        }
                        "STOR" | "RETR" | "LIST" | "NLST" | "MLSD" => {
                            if op == "STOR" && !s.write {
                                return Err(BAD);
                            }
                            let listener = passive.take().ok_or(BAD)?;
                            stream
                                .write_all(b"150 Opening data connection\r\n")
                                .map_err(|_| BAD)?;
                            let data = data_socket(listener, ip, c)?;
                            let start = std::mem::take(&mut offset);
                            let done = transfer(s, c, &op, &p, start, data);
                            c.data.lock().unwrap().take();
                            *c.activity.lock().unwrap() = "Idle";
                            if done.is_err() {
                                s.log("Transfer interrupted");
                                return Err(BAD);
                            }
                            s.log("Transfer completed");
                            Ok("226 Complete".into())
                        }
                        _ => Ok("502 Unsupported command".into()),
                    }
                })();
                result.unwrap_or_else(|_| "550 Unavailable or denied".into())
            }
        };
        writeln!(stream, "{reply}\r")?;
        if attempts >= 3 {
            break;
        }
    }
    Ok(())
}
