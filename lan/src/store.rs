use super::{channel, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::net::Ipv4Addr;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

const STORAGE: &str =
    "Private device storage unavailable. Close any other Latilume window and retry.";

#[derive(Deserialize, Serialize, Clone)]
pub struct Peer {
    pub key: [u8; 32],
    pub address: Ipv4Addr,
}
impl Peer {
    pub fn id(&self) -> String {
        self.key.iter().map(|b| format!("{b:02x}")).collect()
    }
}

#[derive(Deserialize, Serialize)]
pub struct Keys {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub grants: std::collections::BTreeMap<String, super::access::Policy>,
    pub secret: [u8; 32],
    pub peers: Vec<Peer>,
}

pub struct Store {
    dir: PathBuf,
    lock: File,
}

impl Drop for Store {
    fn drop(&mut self) {
        // A concurrently spawned child can briefly inherit the open file
        // description before exec closes it. Release ownership at shutdown.
        let _ = self.lock.unlock();
    }
}

impl Store {
    pub fn load(path: &Path) -> Result<(Self, Keys)> {
        let dir = path.join("pairing");
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)
            .map_err(|_| STORAGE)?;
        let lock = File::open(&dir).map_err(|_| STORAGE)?;
        if lock.metadata().map_err(|_| STORAGE)?.permissions().mode() & 0o077 != 0 {
            return Err(STORAGE);
        }
        lock.try_lock().map_err(|_| STORAGE)?;
        let store = Self { dir, lock };
        let keys = match fs::read(store.dir.join("devices.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| STORAGE)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let keys = Keys {
                    grants: Default::default(),
                    secret: channel::identity()?,
                    peers: Vec::new(),
                };
                store.save(&keys)?;
                keys
            }
            _ => return Err(STORAGE),
        };
        Ok((store, keys))
    }

    pub fn save(&self, keys: &Keys) -> Result<()> {
        let tmp = self.dir.join("devices.tmp");
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp)
            .map_err(|_| STORAGE)?;
        let bytes = serde_json::to_vec(keys).map_err(|_| STORAGE)?;
        file.write_all(&bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| STORAGE)?;
        fs::rename(tmp, self.dir.join("devices.json")).map_err(|_| STORAGE)
    }

    pub fn update(&self, keys: &mut Keys, peers: Vec<Peer>) -> Result<()> {
        let old = std::mem::replace(&mut keys.peers, peers);
        if let Err(e) = self.save(keys) {
            keys.peers = old;
            return Err(e);
        }
        Ok(())
    }
}
