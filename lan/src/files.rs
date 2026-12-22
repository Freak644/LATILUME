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
fn serve(mut channel: Channel, folder: Arc<Folder>, serial: Arc<Mutex<()>>) -> Result<()> {
    channel.send(READY)?;
    loop {
        let q: Value = serde_json::from_slice(&channel.data_timeout(Duration::from_secs(30))?)
            .map_err(|_| FAILED)?;
        let bytes = if q["op"] == "append" {
            channel.data()?
        } else {
            vec![]
        };
        let result = {
            let _guard = serial.lock().map_err(|_| FAILED)?;
            folder.run(&q, &bytes)
        };
        match result {
            Ok((v, b)) => {
                send(&mut channel, &v)?;
                if q["op"] == "read" {
                    channel.send_data(&b)?;
                }
            }
            Err(e) => send(&mut channel, &json!({"error":e}))?,
        }
    }
}

pub struct Client {
    peer: String,
    channel: Channel,
}
impl Client {
    pub fn start(mut channel: Channel, peer: String) -> Result<Self> {
        channel.send(FILES)?;
        if channel.receive().ok() != Some(READY) {
            return Err(DENIED);
        }
        Ok(Self { peer, channel })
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
        let label = cfg["label"]
            .as_str()
            .filter(|s| matches!(*s, "Inbox" | "Projects"))
            .ok_or(DENIED)?;
        let path = base.join("Shared").join(label);
        std::fs::create_dir_all(&path).map_err(|_| DENIED)?;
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
        let share = self
            .share
            .as_mut()
            .filter(|s| s.owner == c.peer)
            .ok_or(DENIED)?;
        if let Some(old) = share.socket.replace(c.socket()?) {
            let _ = old.shutdown(Shutdown::Both);
        }
        let folder = share.folder.clone();
        let serial = share.serial.clone();
        thread::Builder::new()
            .name("file-session".into())
            .spawn(move || {
                let _ = serve(c, folder, serial);
            })
            .map_err(|_| FAILED)?;
        Ok(())
    }
    fn remote(&mut self, peer: &str, q: &Value, b: &[u8]) -> Result<Reply> {
        if !self.role.initiates() {
            return Err(OFF);
        }
        let target = self
            .keys
            .peers
            .iter()
            .find(|p| p.id() == peer)
            .ok_or(DENIED)?;
        let mut client = match self
            .client
            .take()
            .filter(|c| c.peer == peer && matches!(c.channel.ready(), Ok(false)))
        {
            Some(c) => c,
            None => {
                let stream = self.net.ok_or(OFF)?.connect(target.address)?;
                let channel = Channel::open(stream, &self.keys.secret, true)?;
                if channel.peer != target.key {
                    return Err(DENIED);
                }
                Client::start(channel, peer.into())?
            }
        };
        let result = client.call(q, b).map_err(|_| INTERRUPTED)?;
        self.client = Some(client);
        Ok(result)
    }
    pub fn files(&mut self, arg: &str) -> Result<Value> {
        let cmd: Value = serde_json::from_str(arg).map_err(|_| FAILED)?;
        let peer = cmd["peer"].as_str().unwrap_or("");
        let q = &cmd["request"];
        let local = self
            .local_folder
            .clone()
            .ok_or("Choose a local folder first.")?;
        let local_op = |q: &Value, b: &[u8]| local.run(q, b);
        if q["op"] == "pump" {
            let mut read = q["source"].clone();
            let mut append = q["dest"].clone();
            read["op"] = json!("read");
            append["op"] = json!("append");
            let (v, bytes) = if cmd["remote"] == true {
                self.remote(peer, &read, &[])?
            } else {
                local_op(&read, &[])?
            };
            if v.get("error").is_some() {
                return Ok(v);
            }
            if bytes.is_empty() && read["offset"] != 0 {
                return Err("Source truncated.");
            }
            let (v, _) = if cmd["remote"] == true {
                local_op(&append, &bytes)?
            } else {
                self.remote(peer, &append, &bytes)?
            };
            return Ok(v);
        }
        if cmd["remote"] == true {
            Ok(self.remote(peer, q, &[])?.0)
        } else {
            Ok(local_op(q, &[])?.0)
        }
    }
}
