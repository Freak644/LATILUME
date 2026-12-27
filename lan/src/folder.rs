//! All paths are relative to a pinned directory descriptor. Neither network
//! peers nor renderer requests can choose absolute paths or follow links.
use super::Result;
use rustix::fs::{self, Dir, Mode, OFlags, RenameFlags};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom, Write},
    os::unix::fs::MetadataExt,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

const BAD: &str = "Invalid or inaccessible path. Links and special files are excluded.";
const IO: &str = "Storage operation failed. Check available space and access.";
const DENY: &str = "This grant does not permit that operation.";
const TRASH: &str = ".latilume-trash-";
const PART: &str = ".latilume-part-";
const MISMATCH: &str = "Content changed. Original retained. Refresh and retry.";
pub const BLOCK: usize = 49152;

pub struct Folder {
    root: File,
    revoked: AtomicBool,
    pub id: String,
    write: bool,
    delete: bool,
    quota: u64,
    location: std::path::PathBuf,
    excluded: Vec<String>,
}

fn valid(name: &str) -> Result<()> {
    let lower = name.to_lowercase();
    if name.starts_with('.')
        || matches!(
            lower.as_str(),
            "android"
                | "appdata"
                | "library"
                | "node_modules"
                | "secrets"
                | "credentials"
                | "passwords"
                | "system volume information"
                | "lost+found"
                | "system"
                | "private"
                | "windows"
                | "program files"
                | "id_rsa"
                | "id_ed25519"
                | "id_ecdsa"
                | "keyrings"
                | "firefox"
                | "chrome"
                | "chromium"
                | "login data"
                | "cookies"
                | "devices.json"
        )
        || [
            ".pem",
            ".key",
            ".p12",
            ".jks",
            ".keystore",
            ".kdbx",
            ".pfx",
            ".env",
            ".gpg",
            ".ovpn",
        ]
        .iter()
        .any(|ext| lower.ends_with(ext))
    {
        return Err(BAD);
    }
    if name.is_empty()
        || name == "."
        || name == ".."
        || name.starts_with(".latilume-")
        || name.contains(['/', '\\'])
        || name.chars().any(char::is_control)
    {
        return Err(BAD);
    }
    Ok(())
}

fn open(parent: &File, name: &str, flags: OFlags) -> Result<File> {
    let file = File::from(
        fs::openat(
            parent,
            name,
            flags | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
            Mode::RUSR | Mode::WUSR,
        )
        .map_err(|_| BAD)?,
    );
    let meta = file.metadata().map_err(|_| BAD)?;
    if meta.dev() != parent.metadata().map_err(|_| BAD)?.dev() {
        return Err(BAD);
    }
    if !(meta.is_dir() || (meta.is_file() && meta.nlink() == 1)) {
        return Err(BAD);
    }
    Ok(file)
}

fn names(dir: &File) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in Dir::read_from(dir).map_err(|_| BAD)? {
        let e = entry.map_err(|_| BAD)?;
        let name = e.file_name().to_str().map_err(|_| BAD)?;
        if name != "." && name != ".." {
            names.push(name.to_owned());
        }
        if names.len() > 10000 {
            return Err("Folder too large. Select a smaller folder.");
        }
    }
    names.sort();
    Ok(names)
}

pub(super) fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}
fn hash(file: &mut File) -> Result<String> {
    let mut h = Sha256::new();
    let mut buf = vec![0; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|_| IO)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

fn usage(dir: &File, depth: u8) -> Result<u64> {
    if depth > 48 {
        return Err(BAD);
    }
    let mut total = 0u64;
    for name in names(dir)? {
        let item = open(dir, &name, OFlags::RDONLY)?;
        let meta = item.metadata().map_err(|_| BAD)?;
        let n = if meta.is_dir() {
            usage(&item, depth + 1)?
        } else {
            meta.len()
        };
        total = total.checked_add(n).ok_or(IO)?;
    }
    Ok(total)
}

impl Folder {
    fn stamp(&self, file: &mut File, depth: u8) -> Result<String> {
        if depth > 48 {
            return Err(BAD);
        }
        if !file.metadata().map_err(|_| BAD)?.is_dir() {
            return hash(file);
        }
        let mut h = Sha256::new();
        h.update(b"directory");
        for name in names(file)? {
            self.allowed(&name)?;
            let mut child = open(file, &name, OFlags::RDONLY)?;
            h.update((name.len() as u64).to_le_bytes());
            h.update(name.as_bytes());
            h.update(self.stamp(&mut child, depth + 1)?.as_bytes());
        }
        Ok(format!("dir-{}", hex(&h.finalize())))
    }

    fn check_tree(&self, dir: &File, depth: u8) -> Result<()> {
        if depth > 48 {
            return Err(BAD);
        }
        if dir.metadata().map_err(|_| BAD)?.is_dir() {
            for name in names(dir)? {
                self.allowed(&name)?;
                let child = open(dir, &name, OFlags::RDONLY)?;
                self.check_tree(&child, depth + 1)?;
            }
        }
        Ok(())
    }

    pub fn new(path: &Path, write: bool, delete: bool, quota: u64) -> Result<Self> {
        let root = File::from(
            fs::open(
                path,
                OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::RDONLY | OFlags::CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| BAD)?,
        );
        let m = root.metadata().map_err(|_| BAD)?;
        let id = hex(&Sha256::digest(format!("{}-{}", m.dev(), m.ino())));
        Ok(Self {
            root,
            location: path.to_owned(),
            excluded: vec![],
            revoked: AtomicBool::new(false),
            id,
            write,
            delete,
            quota,
        })
    }

    pub fn restrict(&mut self, delete: bool, excluded: &[String]) {
        self.delete = delete;
        self.excluded = excluded.iter().map(|v| v.to_lowercase()).collect();
    }
    fn allowed(&self, name: &str) -> Result<()> {
        valid(name)?;
        if self.excluded.contains(&name.to_lowercase()) {
            return Err(DENY);
        }
        Ok(())
    }
    pub(crate) fn grant(&self, write: bool) -> Result<Self> {
        self.active()?;
        Ok(Self {
            location: self.location.clone(),
            excluded: self.excluded.clone(),
            root: self.root.try_clone().map_err(|_| IO)?,
            id: self.id.clone(),
            write,
            delete: write,
            quota: 0,
            revoked: AtomicBool::new(false),
        })
    }
    fn directory(&self, path: &str) -> Result<File> {
        let mut d = self.root.try_clone().map_err(|_| IO)?;
        if path.is_empty() {
            return Ok(d);
        }
        if path.len() > 4096 {
            return Err(BAD);
        }
        for part in path.split('/') {
            self.allowed(part)?;
            d = open(&d, part, OFlags::DIRECTORY | OFlags::RDONLY)?;
        }
        Ok(d)
    }

    #[allow(clippy::unnecessary_cast)]
    fn free(&self) -> Result<(u64, u64)> {
        let s = fs::fstatvfs(&self.root).map_err(|_| IO)?;
        Ok((
            s.f_blocks as u64 * s.f_frsize as u64,
            s.f_bavail as u64 * s.f_frsize as u64,
        ))
    }

    pub fn revoke(&self) {
        self.revoked.store(true, Ordering::Release);
    }

    fn active(&self) -> Result<()> {
        let a = self.root.metadata().map_err(|_| BAD)?;
        let b = std::fs::symlink_metadata(&self.location).map_err(|_| BAD)?;
        if a.dev() != b.dev() || a.ino() != b.ino() {
            return Err(BAD);
        }
        if self.revoked.load(Ordering::Acquire) {
            Err(DENY)
        } else {
            Ok(())
        }
    }

    pub fn run(&self, q: &Value, bytes: &[u8]) -> Result<(Value, Vec<u8>)> {
        self.active()?;
        let op = q["op"].as_str().ok_or(BAD)?;
        let path = q["path"].as_str().ok_or(BAD)?;
        if (op != "list" || q.get("root").is_some()) && q["root"] != self.id {
            return Err("Folder changed. Select the original share.");
        }
        if op == "list" {
            let dir = self.directory(path)?;
            let mut items = vec![];
            let offset = q["offset"].as_u64().unwrap_or(0) as usize;
            let limit = q["limit"].as_u64().unwrap_or(10000).clamp(1, 10000) as usize;
            let entries = names(&dir)?;
            let next = (offset.saturating_add(limit) < entries.len()).then(|| offset + limit);
            for raw in entries.into_iter().skip(offset).take(limit) {
                if raw.starts_with(PART) {
                    continue;
                }
                let name = raw.strip_prefix(TRASH).unwrap_or(&raw);
                if self.allowed(name).is_err() {
                    continue;
                }
                let Ok(f) = open(&dir, &raw, OFlags::RDONLY) else {
                    continue;
                };
                let m = f.metadata().map_err(|_| IO)?;
                items.push(json!({"name":name,"folder":m.is_dir(),"size":m.len(),"trash":raw.starts_with(TRASH)}));
            }
            let (total, free) = self.free()?;
            return Ok((
                json!({"items":items,"next":next,"total":total,"free":free,"used":total-free,
                "root":self.id,"quota":self.quota,"write":self.write,"delete":self.delete}),
                vec![],
            ));
        }
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        self.allowed(name)?;
        let dir = self.directory(parent)?;
        let get = || open(&dir, name, OFlags::RDONLY);
        let rename = |from: &str, to: &str| {
            self.active()?;
            fs::renameat_with(&dir, from, &dir, to, RenameFlags::NOREPLACE)
                .map_err(|_| "Cannot rename. Destination may already exist.")
        };
        let trash = format!("{TRASH}{name}");
        let digest = q["hash"].as_str().unwrap_or("");
        let part = format!("{PART}{}", hex(&Sha256::digest(format!("{name}:{digest}"))));
        let mut out = json!({});
        let mut data = vec![];
        match op {
            "thumbnail" => {
                let mut file = get()?;
                let metadata = file.metadata().map_err(|_| BAD)?;
                if name.to_ascii_lowercase().ends_with(".png")
                    && metadata.is_file()
                    && metadata.len() <= 24576
                {
                    let mut image = Vec::new();
                    std::io::Read::by_ref(&mut file)
                        .take(24577)
                        .read_to_end(&mut image)
                        .map_err(|_| IO)?;
                    if image.len() <= 24576
                        && image.len() >= 33
                        && image.starts_with(b"\x89PNG\r\n\x1a\n")
                        && &image[12..16] == b"IHDR"
                        && (1..=256).contains(&u32::from_be_bytes(
                            image[16..20].try_into().map_err(|_| BAD)?,
                        ))
                        && (1..=256).contains(&u32::from_be_bytes(
                            image[20..24].try_into().map_err(|_| BAD)?,
                        ))
                        && !image.windows(4).any(|part| part == b"acTL")
                    {
                        out = json!({"png":image});
                    }
                }
            }
            "hash" => out = json!({"hash":self.stamp(&mut get()?,0)?}),
            "read" => {
                let mut f = get()?;
                f.seek(SeekFrom::Start(q["offset"].as_u64().ok_or(BAD)?))
                    .map_err(|_| IO)?;
                f.take(BLOCK as u64)
                    .read_to_end(&mut data)
                    .map_err(|_| IO)?;
            }
            "trash" if self.delete => {
                let mut item = get()?;
                self.check_tree(&item, 0)?;
                if !digest.is_empty() && self.stamp(&mut item, 0)? != digest {
                    return Err(MISMATCH);
                }
                rename(name, &trash)?;
                // A local editor could swap a path during the first hash.
                // Never permanently remove it. Restore on a changed stamp.
                if !digest.is_empty() {
                    let moved = open(&dir, &trash, OFlags::RDONLY)
                        .and_then(|mut file| self.stamp(&mut file, 0));
                    if moved.as_deref() != Ok(digest) {
                        rename(&trash, name)?;
                        return Err(MISMATCH);
                    }
                }
                dir.sync_all().map_err(|_| IO)?;
            }
            "restore" if self.write => {
                open(&dir, &trash, OFlags::RDONLY)?;
                rename(&trash, name)?;
            }
            "mkdir" if self.write => fs::mkdirat(&dir, name, Mode::RWXU)
                .map_err(|_| "Cannot create directory. Check name and permissions.")?,
            "rename" if self.write => {
                let to = q["to"].as_str().ok_or(BAD)?;
                self.allowed(to)?;
                self.check_tree(&get()?, 0)?;
                rename(name, to)?;
            }
            "offset" if self.write => {
                let offset = match open(&dir, &part, OFlags::RDONLY) {
                    Ok(f) => f.metadata().map_err(|_| IO)?.len(),
                    Err(_) => 0,
                };
                out = json!({"offset":offset});
            }
            "discard" if self.write => {
                if let Err(e) = fs::unlinkat(&dir, part.as_str(), fs::AtFlags::empty()) {
                    if e != rustix::io::Errno::NOENT {
                        return Err(IO);
                    }
                }
            }
            "append" if self.write => {
                let len = bytes.len() as u64;
                if bytes.len() > BLOCK || self.free()?.1 < len {
                    return Err(IO);
                }
                if self.quota != 0 && usage(&self.root, 0)?.saturating_add(len) > self.quota {
                    return Err("Share quota exceeded.");
                }
                self.active()?;
                let mut f = open(
                    &dir,
                    &part,
                    OFlags::CREATE | OFlags::WRONLY | OFlags::APPEND,
                )?;
                if q["offset"].as_u64() != Some(f.metadata().map_err(|_| IO)?.len()) {
                    return Err(MISMATCH);
                }
                f.write_all(bytes).map_err(|_| IO)?;
                out = json!({"written":len});
            }
            "commit" if self.write => {
                let mut f = open(&dir, &part, OFlags::RDONLY)?;
                if hash(&mut f)? != digest {
                    return Err(MISMATCH);
                }
                f.sync_all().map_err(|_| IO)?;
                self.active()?;
                if q["replace"] == true && self.delete {
                    if q["previous"] != self.stamp(&mut get()?, 0)? {
                        return Err("Destination changed. Cancel and start again.");
                    }
                    self.active()?;
                    fs::renameat(&dir, part.as_str(), &dir, name).map_err(|_| IO)?;
                } else {
                    rename(&part, name)?;
                }
                dir.sync_all().map_err(|_| IO)?;
            }
            _ => return Err(DENY),
        }
        Ok((out, data))
    }
}

// FTP is a separate capability. It never gets the native trash or staging namespace.
impl Folder {
    fn leaf<'a>(&self, path: &'a str) -> Result<(File, &'a str)> {
        self.active()?;
        let (parent, name) = path.rsplit_once('/').unwrap_or(("", path));
        self.allowed(name)?;
        Ok((self.directory(parent)?, name))
    }
    pub(crate) fn ftp_directory(&self, path: &str) -> Result<()> {
        self.active()?;
        self.directory(path).map(|_| ())
    }
    // Stream listings so concurrent clients do not each hold a directory tree.
    pub(crate) fn ftp_entries(
        &self,
        path: &str,
        mut send: impl FnMut(&str, bool, u64) -> Result<()>,
    ) -> Result<()> {
        let dir = self.directory(path)?;
        for entry in Dir::read_from(&dir).map_err(|_| BAD)? {
            self.active()?;
            let entry = entry.map_err(|_| BAD)?;
            let Ok(name) = entry.file_name().to_str() else {
                continue;
            };
            if self.allowed(name).is_err() {
                continue;
            }
            let Ok(item) = open(&dir, name, OFlags::RDONLY) else {
                continue;
            };
            let meta = item.metadata().map_err(|_| IO)?;
            send(name, meta.is_dir(), meta.len())?;
        }
        Ok(())
    }
    pub(crate) fn ftp_read(&self, path: &str) -> Result<File> {
        let (dir, name) = self.leaf(path)?;
        let f = open(&dir, name, OFlags::RDONLY)?;
        if !f.metadata().map_err(|_| IO)?.is_file() {
            return Err(BAD);
        }
        Ok(f)
    }
    pub(crate) fn ftp_change(&self, path: &str, op: &str, to: &str) -> Result<()> {
        if !self.write {
            return Err(DENY);
        }
        let (dir, name) = self.leaf(path)?;
        let item = open(&dir, name, OFlags::RDONLY)?;
        if op == "RNTO" {
            self.check_tree(&item, 0)?;
            let (other, target) = self.leaf(to)?;
            fs::renameat_with(&dir, name, &other, target, RenameFlags::NOREPLACE)
                .map_err(|_| IO)?;
        } else {
            let directory = op == "RMD";
            if item.metadata().map_err(|_| IO)?.is_dir() != directory {
                return Err(BAD);
            }
            fs::unlinkat(
                &dir,
                name,
                if directory {
                    fs::AtFlags::REMOVEDIR
                } else {
                    fs::AtFlags::empty()
                },
            )
            .map_err(|_| IO)?;
        }
        Ok(())
    }
    // Resume a staged upload, or copy the previous prefix when a client
    // closed its data stream cleanly and subsequently requests REST.
    pub(crate) fn ftp_part(&self, path: &str) -> Result<u64> {
        let (dir, name) = self.leaf(path)?;
        let part = format!(".latilume-ftp-{}", hex(&Sha256::digest(name.as_bytes())));
        let f = open(&dir, &part, OFlags::RDONLY).or_else(|_| self.ftp_read(path))?;
        f.metadata().map(|m| m.len()).map_err(|_| IO)
    }
    pub(crate) fn ftp_upload(
        &self,
        path: &str,
        offset: u64,
        mut receive: impl FnMut(&mut File) -> Result<()>,
    ) -> Result<()> {
        if !self.write {
            return Err(DENY);
        }
        let (dir, name) = self.leaf(path)?;
        let part = format!(".latilume-ftp-{}", hex(&Sha256::digest(name.as_bytes())));
        let mut f = open(&dir, &part, OFlags::CREATE | OFlags::WRONLY)?;
        fs::flock(&f, fs::FlockOperation::NonBlockingLockExclusive).map_err(|_| IO)?;
        if offset > f.metadata().map_err(|_| IO)?.len() {
            let old = self.ftp_read(path)?;
            if old.metadata().map_err(|_| IO)?.len() < offset {
                return Err(IO);
            }
            if std::io::copy(&mut old.take(offset), &mut f).map_err(|_| IO)? != offset {
                return Err(IO);
            }
        }
        f.set_len(offset).map_err(|_| IO)?;
        f.seek(SeekFrom::Start(offset)).map_err(|_| IO)?;
        receive(&mut f)?;
        f.sync_all().map_err(|_| IO)?;
        self.active()?;
        fs::renameat(&dir, part.as_str(), &dir, name).map_err(|_| IO)?;
        dir.sync_all().map_err(|_| IO)
    }
}
