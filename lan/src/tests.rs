use super::*;
use std::fs;
use std::thread;

fn subnet(n: u8) -> Net {
    Net {
        ip: Ipv4Addr::new(127, 0, 0, n),
        mask: Ipv4Addr::new(255, 0, 0, 0),
    }
}

fn exchange(client: &mut Agent, host: &mut Agent, action: &str) -> Result<()> {
    let address = host.net.unwrap().ip.to_string();
    thread::scope(|s| {
        let request = s.spawn(|| client.apply(action, &address));
        while !request.is_finished() {
            let _ = host.apply("tick", "");
            thread::sleep(Duration::from_millis(5));
        }
        request.join().unwrap()
    })
}

#[test]
fn subnet_and_role_boundaries() {
    let net = Net {
        ip: Ipv4Addr::new(192, 168, 10, 1),
        mask: Ipv4Addr::new(255, 255, 255, 0),
    };
    assert!(net.permits(Ipv4Addr::new(192, 168, 10, 2)));
    for ip in [
        "192.168.10.1",
        "192.168.10.255",
        "192.168.10.0",
        "192.168.11.2",
        "8.8.8.8",
    ] {
        assert!(!net.permits(ip.parse().unwrap()));
    }
    assert!(Role::Controller.initiates() && !Role::Controller.listens());
    assert!(!Role::Host.initiates() && Role::Host.listens());
    assert!(Role::Hybrid.initiates() && Role::Hybrid.listens());
}

#[test]
fn three_devices_and_recovery() {
    let root = std::env::temp_dir().join(format!("latilume-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let open = |name: &str| Agent::open(&root.join(name)).unwrap();
    let mut a = open("controller");
    let mut b = open("host");
    let mut c = open("third");
    assert!(a.apply("pair", "127.0.0.2").is_err());
    a.start(Role::Controller, subnet(1)).unwrap();
    b.start(Role::Host, subnet(2)).unwrap();
    c.start(Role::Controller, subnet(3)).unwrap();
    assert!(a.apply("invite", "").is_err());
    assert!(b.apply("scan", "").is_err());
    a.probe(subnet(2).ip).unwrap();
    b.apply("tick", "").unwrap();
    a.apply("tick", "").unwrap();
    assert_eq!(a.nearby, vec![subnet(2).ip]);
    assert!(exchange(&mut c, &mut b, "pair").is_err());
    assert!(b.pending.is_none());
    b.apply("invite", "").unwrap();
    exchange(&mut a, &mut b, "pair").unwrap();
    let expected = &a.pending.as_ref().unwrap().channel.expected;
    let wrong = if expected == "000000" {
        "000001"
    } else {
        "000000"
    };
    assert!(a.apply("confirm", wrong).is_err());
    assert!(b.apply("tick", "").is_err());
    assert!(a.keys.peers.is_empty() && b.keys.peers.is_empty());

    b.apply("invite", "").unwrap();
    b.invite = Some(Instant::now());
    assert!(exchange(&mut a, &mut b, "pair").is_err());
    b.apply("invite", "").unwrap();
    exchange(&mut a, &mut b, "pair").unwrap();
    let code = b.pending.as_ref().unwrap().channel.display.clone();
    a.pending.as_mut().unwrap().deadline = Instant::now();
    assert!(a.apply("confirm", &code).is_err());
    b.apply("cancel", "").unwrap();
    assert!(a.keys.peers.is_empty() && b.keys.peers.is_empty());

    b.apply("invite", "").unwrap();
    exchange(&mut a, &mut b, "pair").unwrap();
    let acode = a.pending.as_ref().unwrap().channel.display.clone();
    let bcode = b.pending.as_ref().unwrap().channel.display.clone();
    a.apply("confirm", &bcode).unwrap();
    b.apply("tick", "").unwrap();
    assert!(b.keys.peers.is_empty());
    b.apply("confirm", &acode).unwrap();
    a.apply("tick", "").unwrap();
    b.apply("tick", "").unwrap();
    assert_eq!(b.keys.peers.len(), 1);
    assert_eq!(a.keys.peers.len(), 1);
    assert!(exchange(&mut c, &mut b, "reconnect").is_err());
    assert!(c.keys.peers.is_empty());
    // Even knowing the host public key cannot enroll a third controller.
    c.keys.peers.push(a.keys.peers[0].clone());
    assert!(exchange(&mut c, &mut b, "reconnect").is_err());
    assert_eq!(b.keys.peers.len(), 1);
    assert!(b.pending.is_none());

    drop(a);
    drop(b);
    let mut a = open("controller");
    let mut b = open("host");
    assert!(a.net.is_none() && b.net.is_none());
    a.start(Role::Hybrid, subnet(1)).unwrap();
    b.start(Role::Host, subnet(4)).unwrap();
    exchange(&mut a, &mut b, "reconnect").unwrap();
    assert_eq!(a.keys.peers[0].address, subnet(4).ip);
    let id = b.keys.peers[0].id();
    b.apply("revoke", &id).unwrap();
    assert!(exchange(&mut a, &mut b, "reconnect").is_err());
    assert!(b.keys.peers.is_empty());
    b.apply("stop", "").unwrap();
    assert!(TcpListener::bind((subnet(4).ip, PORT)).is_ok());
    drop(b);
    assert!(open("host").keys.peers.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn private_storage_survives_failed_writes_and_rejects_corruption() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("latilume-storage-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut agent = Agent::open(&dir).unwrap();
    let view = agent.run("tick", "");
    assert_eq!(view["role"], "Off");
    assert!(view.get("secret").is_none());
    assert!(view["pending"].is_null());
    assert!(agent.apply("confirm", "invalid").is_err());
    assert!(Agent::open(&dir).is_err());
    let file = dir.join("pairing/devices.json");
    assert_eq!(fs::metadata(&file).unwrap().permissions().mode() & 0o077, 0);
    fs::create_dir(dir.join("pairing/devices.tmp")).unwrap();
    assert!(agent.remember([0; 32], subnet(2).ip).is_err());
    assert!(agent.keys.peers.is_empty());
    drop(agent);
    fs::write(&file, b"broken").unwrap();
    assert!(Agent::open(&dir).is_err());
    assert_eq!(fs::read(&file).unwrap(), b"broken");
    fs::remove_dir_all(dir).unwrap();
}

// The Android emulator maps 10.0.2.2 to the runner's loopback. Only the
// hosted UI test runs this fixture. It uses the production responder after
// accepting the emulator's connection on the private loopback endpoint.
#[cfg(feature = "emulator-test")]
#[test]
fn emulator_peer() {
    use std::io::{Read, Write};
    use std::os::unix::net::UnixStream;

    let dir = std::path::PathBuf::from(std::env::var_os("PAIRING_FIXTURE").unwrap());
    let mut host = Agent::open(&dir).unwrap();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, PORT)).unwrap();
    let mut control = UnixStream::connect(dir.join("control")).unwrap();
    let accept = || listener.accept().unwrap().0;
    host.role = Role::Host;
    host.apply("invite", "").unwrap();
    control.write_all(b"ready").unwrap();
    host.respond(accept(), Ipv4Addr::LOCALHOST).unwrap();
    let pending = host.pending.as_ref().unwrap();
    control
        .write_all(pending.channel.display.as_bytes())
        .unwrap();
    let mut code = [0; 6];
    control.read_exact(&mut code).unwrap();
    host.apply("confirm", std::str::from_utf8(&code).unwrap())
        .unwrap();
    while host.pending.is_some() {
        thread::sleep(Duration::from_millis(50));
        host.progress(None).unwrap();
    }
    assert_eq!(host.keys.peers.len(), 1);
    control.write_all(b"saved").unwrap();
    host.respond(accept(), Ipv4Addr::LOCALHOST).unwrap();
    control.write_all(b"again").unwrap();
    // The emulator console forwards these runner-loopback ports to the phone.
    let mut signal = [0; 1];
    control.read_exact(&mut signal).unwrap();
    if signal == *b"L" {
        // The pinned v0.4.0 APK can pair and reconnect with this controller.
        // Its trust database must still load after upgrading and rolling back.
        return;
    }
    assert_eq!(signal, *b"S");
    {
        use sha2::{Digest, Sha256};
        let stream = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, 42562)).unwrap();
        let channel = Channel::open(stream, &host.keys.secret, true).unwrap();
        assert_eq!(channel.peer, host.keys.peers[0].key);
        let mut files = files::Client::start(channel, host.keys.peers[0].id()).unwrap();
        let (listing, _) = files.call(&json!({"op":"list","path":""}), &[]).unwrap();
        assert_eq!(listing["write"], true);
        assert_eq!(listing["delete"], false);
        let bytes = b"Latilume Android storage";
        let hash = folder::hex(&Sha256::digest(bytes));
        let command = |op| json!({"op":op,"root":listing["root"],"path":"verified.txt","hash":hash,"offset":0});
        assert_eq!(
            files.call(&command("append"), bytes).unwrap().0["written"],
            bytes.len()
        );
        assert_eq!(files.call(&command("commit"), &[]).unwrap().0, json!({}));
        assert_eq!(files.call(&command("read"), &[]).unwrap().1, bytes);
        assert!(files
            .call(&command("trash"), &[])
            .unwrap()
            .0
            .get("error")
            .is_some());
    }
    let send = |op| {
        let stream = std::net::TcpStream::connect((Ipv4Addr::LOCALHOST, 42562)).unwrap();
        let channel = Channel::open(stream, &host.keys.secret, true).unwrap();
        host.send_site(channel, &host.keys.peers[0].id(), site_request(op, 18080))
            .unwrap()
    };
    assert_eq!(send("start")["health"], "Running");
    control.write_all(b"alive").unwrap();
    control.read_exact(&mut signal).unwrap();
    assert_eq!(send("status")["hits"], 1);
    assert_eq!(send("stop")["health"], "Ready");
    control.write_all(b"ended").unwrap();
}

fn site_request(operation: &str, port: u16) -> hosting::Request {
    hosting::Request {
        operation: operation.into(),
        port,
        html: "<h1>Latilume fixture</h1>".into(),
    }
}

#[test]
fn granted_site_lifecycle() {
    use std::io::{Read, Write};
    let root = std::env::temp_dir().join(format!("latilume-web-{}", std::process::id()));
    let mut controller = Agent::open(&root.join("controller")).unwrap();
    let mut phone = Agent::open(&root.join("phone")).unwrap();
    controller.start(Role::Controller, subnet(5)).unwrap();
    phone.start(Role::Host, subnet(6)).unwrap();
    phone.apply("invite", "").unwrap();
    exchange(&mut controller, &mut phone, "pair").unwrap();
    let own = controller.pending.as_ref().unwrap().channel.display.clone();
    let other = phone.pending.as_ref().unwrap().channel.display.clone();
    controller.apply("confirm", &other).unwrap();
    phone.apply("confirm", &own).unwrap();
    controller.apply("tick", "").unwrap();
    phone.apply("tick", "").unwrap();
    let peer = phone.keys.peers[0].id();
    let id = controller.keys.peers[0].id();
    let ip = subnet(6).ip;
    let occupied = TcpListener::bind((ip, 0)).unwrap();
    let port = occupied.local_addr().unwrap().port();
    let request = |phone: &mut Agent, op: &str, port: u16| {
        thread::scope(|scope| {
            let arg = json!({"address":ip,"id":id,"request":site_request(op,port)}).to_string();
            let client = &controller;
            let result = scope.spawn(move || client.site_command(&arg));
            while !result.is_finished() {
                let _ = phone.apply("tick", "");
                thread::sleep(Duration::from_millis(5));
            }
            result.join().unwrap()
        })
    };
    assert!(request(&mut phone, "start", port).is_err());
    assert!(phone.apply("grant", "unknown").is_err());
    phone.apply("grant", &peer).unwrap();
    assert!(request(&mut phone, "start", port).unwrap()["error"]
        .as_str()
        .unwrap()
        .contains("Port"));
    drop(occupied);
    for _ in 0..2 {
        assert_eq!(
            request(&mut phone, "start", port).unwrap()["health"],
            "Running"
        );
    }
    phone.apply("leave", "").unwrap();
    let fetch = |path: &str| {
        let mut socket = std::net::TcpStream::connect((ip, port)).unwrap();
        write!(socket, "GET {path} HTTP/1.1\r\nHost: fixture\r\n\r\n").unwrap();
        let mut page = String::new();
        socket.read_to_string(&mut page).unwrap();
        page
    };
    assert!(fetch("/").contains("Latilume fixture"));
    assert!(fetch("/../devices.json").contains("404 Not Found"));
    assert_eq!(request(&mut phone, "status", port).unwrap()["hits"], 1);
    assert!(request(&mut phone, "start", 1023).unwrap()["error"].is_string());
    assert_eq!(
        request(&mut phone, "stop", port).unwrap()["health"],
        "Ready"
    );
    assert!(std::net::TcpStream::connect((ip, port)).is_err());
    assert_eq!(
        request(&mut phone, "start", port).unwrap()["health"],
        "Running"
    );
    phone.apply("end_hosting", "").unwrap();
    assert!(std::net::TcpStream::connect((ip, port)).is_err());
    phone
        .approve(json!({"id":peer,"network":access::scope(subnet(6)),"site":true,"remember":true}))
        .unwrap();
    assert_eq!(
        request(&mut phone, "start", port).unwrap()["health"],
        "Running"
    );
    phone.apply("pause_access", "").unwrap();
    assert!(std::net::TcpStream::connect((ip, port)).is_err());
    assert!(request(&mut phone, "status", port).is_err());
    phone.apply("resume_access", "").unwrap();
    assert_eq!(
        request(&mut phone, "start", port).unwrap()["health"],
        "Running"
    );
    phone.apply("revoke", &peer).unwrap();
    assert!(std::net::TcpStream::connect((ip, port)).is_err());
    assert!(phone.hosting.owner.is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn pinned_folder_and_interrupted_move() {
    use folder::Folder;
    let base = std::env::temp_dir().join(format!("latilume-pinned-{}", std::process::id()));
    fs::create_dir_all(base.join("nested")).unwrap();
    fs::write(base.join("nested/file"), b"original").unwrap();
    let f = Folder::new(&base, true, true, 18).unwrap();
    let run = |q: Value, bytes: &[u8]| {
        let mut q = q;
        q["root"] = json!(f.id);
        f.run(&q, bytes).map(|v| v.0)
    };
    for path in [
        "..",
        "nested/../nested",
        "nested//",
        "/",
        "nested/.",
        "a\\b",
    ] {
        assert!(run(json!({"op":"list","path":path}), &[]).is_err());
    }
    std::os::unix::fs::symlink(&base, base.join("link")).unwrap();
    assert!(run(json!({"op":"list","path":"link"}), &[]).is_err());
    fs::remove_file(base.join("link")).unwrap();
    fs::hard_link(base.join("nested/file"), base.join("link")).unwrap();
    assert!(run(json!({"op":"hash","path":"link"}), &[]).is_err());
    fs::remove_file(base.join("link")).unwrap();
    let original = run(json!({"op":"hash","path":"nested"}), &[]).unwrap();
    let op =
        |op: &str| json!({"op":op,"path":"nested/file","hash":"bad","offset":0,"replace":true});
    run(op("append"), b"incomplete").unwrap();
    assert_eq!(run(op("offset"), &[]).unwrap()["offset"], 10);
    assert!(run(op("append"), b"more").unwrap_err().contains("quota"));
    assert!(run(op("commit"), &[]).is_err());
    run(op("discard"), &[]).unwrap();
    assert_eq!(fs::read(base.join("nested/file")).unwrap(), b"original");
    fs::write(base.join("nested/file"), b"modified").unwrap();
    assert!(run(
        json!({"op":"trash","path":"nested","hash":original["hash"]}),
        &[]
    )
    .is_err());
    run(json!({"op":"rename","path":"nested","to":"new"}), &[]).unwrap();
    run(json!({"op":"trash","path":"new"}), &[]).unwrap();
    run(json!({"op":"restore","path":"new"}), &[]).unwrap();
    assert_eq!(fs::read(base.join("new/file")).unwrap(), b"modified");
    let readonly = Folder::new(&base, false, false, 0).unwrap();
    for op in [
        "append", "restore", "trash", "rename", "mkdir", "discard", "commit",
    ] {
        assert!(readonly
            .run(
                &json!({"op":op,"root":readonly.id,"path":"new","to":"fresh"}),
                &[]
            )
            .is_err());
    }
    // Replacement also checks the old destination after an interruption.
    let before = run(json!({"op":"hash","path":"new/file"}), &[]).unwrap();
    let mut swap = json!({"op":"append","path":"new/file","offset":0,"hash":before["hash"]});
    run(swap.clone(), b"modified").unwrap();
    fs::write(base.join("new/file"), b"updated").unwrap();
    swap["op"] = json!("commit");
    swap["replace"] = json!(true);
    swap["previous"] = before["hash"].clone();
    assert!(run(swap.clone(), &[]).is_err());
    assert_eq!(fs::read(base.join("new/file")).unwrap(), b"updated");
    swap["previous"] = run(json!({"op":"hash","path":"new/file"}), &[]).unwrap()["hash"].clone();
    run(swap, &[]).unwrap();
    assert_eq!(fs::read(base.join("new/file")).unwrap(), b"modified");
    f.revoke();
    assert!(run(json!({"op":"list","path":""}), &[]).is_err());
    assert!(run(json!({"op":"mkdir","path":"late"}), &[]).is_err());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn encrypted_upload_resume_download_and_revocation() {
    let root = std::env::temp_dir().join(format!("latilume-files-{}", std::process::id()));
    let local = root.join("local");
    fs::create_dir_all(local.join("dir")).unwrap();
    let mut client = Agent::open(&root.join("controller")).unwrap();
    let mut phone = Agent::open(&root.join("phone")).unwrap();
    client.start(Role::Controller, subnet(7)).unwrap();
    phone.start(Role::Host, subnet(8)).unwrap();
    phone.apply("invite", "").unwrap();
    exchange(&mut client, &mut phone, "pair").unwrap();
    let own = client.pending.as_ref().unwrap().channel.display.clone();
    let other = phone.pending.as_ref().unwrap().channel.display.clone();
    client.apply("confirm", &other).unwrap();
    phone.apply("confirm", &own).unwrap();
    client.apply("tick", "").unwrap();
    phone.apply("tick", "").unwrap();
    let peer = client.keys.peers[0].id();
    let folder = folder::Folder::new(&local, true, true, 0).unwrap();
    let local_id = folder.id.clone();
    client
        .folders
        .insert(peer.clone(), std::sync::Arc::new(folder));
    let cfg = json!({"id":phone.keys.peers[0].id(),"label":"Inbox","write":true,"delete":true,"quota":10});
    let call = |phone: &mut Agent, client: &mut Agent, remote: bool, q: Value| {
        let arg = json!({"peer":peer,"remote":remote,"request":q}).to_string();
        thread::scope(|s| {
            let t = s.spawn(|| client.prepare(&arg).and_then(files::Operation::run));
            while !t.is_finished() {
                let _ = phone.apply("tick", "");
                thread::sleep(Duration::from_millis(1));
            }
            t.join().unwrap()
        })
    };
    let list = json!({"op":"list","path":""});
    assert!(call(&mut phone, &mut client, true, list.clone()).is_err());
    phone.share(&root, &cfg.to_string()).unwrap();
    let remote_id = call(&mut phone, &mut client, true, list.clone()).unwrap()["root"].clone();
    call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"mkdir","root":remote_id,"path":"dir"}),
    )
    .unwrap();
    let data = vec![42u8; 2_000_123];
    fs::write(local.join("dir/file"), &data).unwrap();
    for remote in [false, true] {
        let (src, dst, to) = if remote {
            (remote_id.clone(), json!(local_id), "copy")
        } else {
            (json!(local_id), remote_id.clone(), "dir/file")
        };
        let hash = call(
            &mut phone,
            &mut client,
            remote,
            json!({"op":"hash","root":src,"path":"dir/file"}),
        )
        .unwrap()["hash"]
            .clone();
        let mut n = 0;
        while n < data.len() {
            let r = call(
                &mut phone,
                &mut client,
                remote,
                json!({"op":"pump","source":{"root":src,"path":"dir/file","offset":n},
                "dest":{"root":dst,"hash":hash,"path":to,"offset":n}}),
            )
            .unwrap();
            n += r["written"].as_u64().unwrap() as usize;
            if n == folder::BLOCK {
                client.sessions.remove(&peer).unwrap().close();
                assert_eq!(
                    call(
                        &mut phone,
                        &mut client,
                        !remote,
                        json!({"op":"offset","root":dst,"path":to,"hash":hash})
                    )
                    .unwrap()["offset"],
                    n
                );
            }
        }
        let done = call(
            &mut phone,
            &mut client,
            !remote,
            json!({"op":"commit","root":dst,"path":to,"hash":hash}),
        )
        .unwrap();
        assert!(done.get("error").is_none());
    }
    assert_eq!(fs::read(local.join("copy")).unwrap(), data);
    phone.apply("unshare", "").unwrap();
    assert!(call(&mut phone, &mut client, true, list).is_err());
    fs::create_dir_all(root.join("Documents")).unwrap();
    fs::create_dir_all(root.join("Pictures")).unwrap();
    phone.set_volumes(access::libraries(&root)).unwrap();
    let doc = phone
        .access
        .volumes
        .iter()
        .find(|(_, v)| v.label == "Documents")
        .unwrap()
        .0
        .clone();
    phone
        .approve(json!({"id":cfg["id"],"network":access::scope(subnet(8)),"read":[doc]}))
        .unwrap();
    let catalog = call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"list","path":""}),
    )
    .unwrap();
    assert_eq!(catalog["items"].as_array().unwrap().len(), 1);
    assert_eq!(catalog["items"][0]["name"], "Documents");
    let contents = call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"list","path":"Documents"}),
    )
    .unwrap();
    assert_eq!(contents["write"], false);
    assert!(call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"list","path":"Pictures"})
    )
    .unwrap()
    .get("error")
    .is_some());
    assert!(call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"mkdir","path":"Documents/blocked","root":contents["root"]})
    )
    .unwrap()
    .get("error")
    .is_some());
    phone.revoke_access(cfg["id"].as_str().unwrap()).unwrap();
    assert!(call(
        &mut phone,
        &mut client,
        true,
        json!({"op":"list","path":"Documents"})
    )
    .is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn standard_ftp_clients() {
    use std::os::unix::fs::symlink;
    use std::process::Command;
    let root = std::env::temp_dir().join(format!("latilume-ftp-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    symlink(root.parent().unwrap(), root.join("outside")).unwrap();
    let net = subnet(31);
    let port = TcpListener::bind((net.ip, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let mut q = json!({"user":"fixture","password":folder::hex(&channel::identity().unwrap()),"port":port,"ip":net.ip,"limit":3,"write":true,"trusted":true});
    let start = |q: &Value| {
        ftp::Server::start(
            net,
            folder::Folder::new(&root, q["write"] == true, true, 0).unwrap(),
            q,
        )
    };
    for (field, value) in [
        ("user", json!("anonymous")),
        ("password", json!("short")),
        ("trusted", json!(false)),
        ("limit", json!(0)),
        ("ip", json!("127.0.0.1")),
    ] {
        let mut invalid = q.clone();
        invalid[field] = value;
        assert!(start(&invalid).is_err())
    }
    for mode in ["write", "readonly", "stop", "resume"] {
        q["write"] = json!(mode != "readonly");
        let server = start(&q).unwrap();
        let mut process = Command::new("python3")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/ftp.py"))
            .arg(mode)
            .env("FTP_TEST_CONFIG", q.to_string())
            .spawn()
            .unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        let mut stopped = false;
        let mut disconnected = false;
        let mut server = Some(server);
        loop {
            if let Some(status) = process.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            if Instant::now() > deadline {
                let _ = process.kill();
                panic!("FTP fixture timeout")
            }
            if let Some(s) = &server {
                let report = s.report();
                assert!(!report.to_string().contains(q["password"].as_str().unwrap()));
                assert!(!report.to_string().contains("fixture"));
                for c in report["clients"].as_array().unwrap() {
                    if c["activity"] == "Uploading" && c["bytes"].as_u64().unwrap() > 0 {
                        if mode == "stop" {
                            stopped = true;
                        }
                        if mode == "write" && root.join("disconnect").exists() && !disconnected {
                            s.disconnect(c["id"].as_u64().unwrap());
                            disconnected = true;
                        }
                    }
                }
            }
            if stopped {
                server = None;
            }
            thread::sleep(Duration::from_millis(5))
        }
        if mode == "stop" {
            assert!(stopped);
        }
        if mode == "write" {
            assert!(disconnected);
        }
        drop(server);
        assert!(std::net::TcpStream::connect((net.ip, port)).is_err());
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn eight_encrypted_hosts_isolate_slow_peers_and_relay_moves() {
    let base = std::env::temp_dir().join(format!("latilume-eight-{}", std::process::id()));
    let mut controller = Agent::open(&base.join("controller")).unwrap();
    controller.start(Role::Controller, subnet(9)).unwrap();
    let mut hosts = vec![];
    let mut ids = vec![];
    let mut configs = vec![];
    for n in 10..18 {
        let home = base.join(n.to_string());
        let mut host = Agent::open(&home).unwrap();
        host.start(Role::Host, subnet(n)).unwrap();
        host.apply("invite", "").unwrap();
        exchange(&mut controller, &mut host, "pair").unwrap();
        let a = controller.pending.as_ref().unwrap().channel.display.clone();
        let b = host.pending.as_ref().unwrap().channel.display.clone();
        controller.apply("confirm", &b).unwrap();
        host.apply("confirm", &a).unwrap();
        controller.apply("tick", "").unwrap();
        host.apply("tick", "").unwrap();
        let cfg=json!({"id":host.keys.peers[0].id(),"label":"Inbox","write":n!=17,"delete":true,"quota":n}).to_string();
        host.share(&home, &cfg).unwrap();
        fs::write(home.join("Shared/Inbox/sample"), [n; 1024]).unwrap();
        configs.push(cfg);
        ids.push(controller.keys.peers.last().unwrap().id());
        hosts.push(host);
    }
    if std::env::var_os("LATILUME_MEASURE_FIXTURE").is_some() {
        if let Ok(status) = fs::read_to_string("/proc/self/status") {
            if let Some(reading) = status.lines().find(|line| line.starts_with("VmRSS:")) {
                println!("Eight paired hosts idle {reading}");
            }
        }
    }
    let request = |idx: usize, partner: Option<usize>, request: Value| {
        json!({"peer":ids[idx],"partner":partner.map(|n|&ids[n]),"remote":true,"request":request})
            .to_string()
    };
    let list = |n| request(n, None, json!({"op":"list","path":""}));
    let mut clients = Vec::new();
    for n in 0..8 {
        clients.push(controller.prepare(&list(n)).unwrap());
    }
    let roots = thread::scope(|scope| {
        let calls: Vec<_> = clients
            .into_iter()
            .map(|op| scope.spawn(move || op.run().unwrap()))
            .collect();
        while calls.iter().any(|t| !t.is_finished()) {
            for host in &mut hosts {
                let _ = host.apply("tick", "");
            }
            thread::sleep(Duration::from_millis(2));
        }
        calls
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect::<Vec<_>>()
    });
    assert_eq!(controller.sessions.len(), 8);
    for (i, root) in roots.iter().enumerate() {
        assert_eq!(root["quota"], (10 + i) * 1_000_000);
        assert_eq!(root["write"], i != 7);
        assert_eq!(root["items"][0]["name"], "sample");
    }
    // Disconnect one session and deliberately leave its next handshake
    // unanswered while two other peers perform a complete verified move.
    hosts[0].apply("unshare", "").unwrap();
    controller.sessions.remove(&ids[0]).unwrap().close();
    let stalled = controller.prepare(&list(0)).unwrap();
    let slow = thread::spawn(move || stalled.run());
    let withheld = loop {
        if let Ok((s, _)) = hosts[0].listener.as_ref().unwrap().accept() {
            break s;
        }
        assert!(!slow.is_finished());
        thread::sleep(Duration::from_millis(1));
    };
    let mut call = |n, other, q| {
        controller
            .prepare(&request(n, other, q))
            .unwrap()
            .run()
            .unwrap()
    };
    let a = &roots[1]["root"];
    let b = &roots[2]["root"];
    let hash = call(1, None, json!({"op":"hash","path":"sample","root":a}))["hash"].clone();
    assert_eq!(
        call(
            1,
            Some(2),
            json!({"op":"pump","source":{"path":"sample","root":a,"offset":0},
        "dest":{"path":"received","root":b,"offset":0,"hash":hash}})
        )["written"],
        1024
    );
    assert_eq!(
        call(
            2,
            None,
            json!({"op":"commit","path":"received","root":b,"hash":hash})
        ),
        json!({})
    );
    assert_eq!(
        call(2, None, json!({"op":"hash","path":"received","root":b}))["hash"],
        hash
    );
    assert_eq!(
        call(
            1,
            None,
            json!({"op":"trash","path":"sample","root":a,"hash":hash})
        ),
        json!({})
    );
    assert_eq!(
        call(1, None, json!({"op":"restore","path":"sample","root":a})),
        json!({})
    );
    assert!(call(
        7,
        None,
        json!({"op":"mkdir","path":"denied","root":roots[7]["root"]})
    )
    .get("error")
    .is_some());
    assert!(!slow.is_finished());
    drop(withheld);
    assert!(slow.join().unwrap().is_err());
    hosts[0].share(&base.join("10"), &configs[0]).unwrap();
    let retry = controller.prepare(&list(0)).unwrap();
    let recover = thread::spawn(move || retry.run());
    while !recover.is_finished() {
        let _ = hosts[0].apply("tick", "");
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(recover.join().unwrap().unwrap()["root"], roots[0]["root"]);
    assert_eq!(
        fs::read(base.join("12/Shared/Inbox/received")).unwrap(),
        [11; 1024]
    );
    let secret = controller.keys.secret;
    let ask = thread::spawn(move || {
        let mut channel =
            Channel::open(subnet(9).connect(subnet(10).ip).unwrap(), &secret, true).unwrap();
        channel.send(ASK_FTP).unwrap();
        assert_eq!(channel.receive().unwrap(), READY);
    });
    while !ask.is_finished() {
        let _ = hosts[0].apply("tick", "");
        thread::sleep(Duration::from_millis(2));
    }
    ask.join().unwrap();
    assert!(hosts[0].ftp_request.is_some() && hosts[0].ftp.is_none());
    hosts[0].apply("ftp_deny", "").unwrap();
    assert!(hosts[0].ftp_request.is_none() && hosts[0].ftp.is_none());
    let net = subnet(10);
    let port = TcpListener::bind((net.ip, 0))
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    hosts[0].ftp=Some(ftp::Server::start(net,folder::Folder::new(&base.join("10/Shared/Inbox"),false,false,0).unwrap(),
        &json!({"ip":net.ip,"port":port,"trusted":true,"limit":1,"user":"fixture","password":folder::hex(&channel::identity().unwrap()),"write":false})).unwrap());
    let ask = thread::spawn(move || {
        let mut channel = Channel::open(subnet(9).connect(net.ip).unwrap(), &secret, true).unwrap();
        channel.send(ASK_FTP).unwrap();
        assert_eq!(channel.receive().unwrap(), FTP_RUNNING);
    });
    while !ask.is_finished() {
        let _ = hosts[0].apply("tick", "");
        thread::sleep(Duration::from_millis(2));
    }
    ask.join().unwrap();
    assert!(hosts[0].ftp_request.is_none());
    controller.stop();
    drop(hosts);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn remembered_library_grants_follow_controller_network_and_volume() {
    let base = std::env::temp_dir().join(format!("latilume-grants-{}", std::process::id()));
    fs::create_dir_all(base.join("Documents")).unwrap();
    let state = base.join("state");
    let mut agent = Agent::open(&state).unwrap();
    let peer = store::Peer {
        key: [7; 32],
        address: subnet(52).ip,
    };
    agent.keys.peers.push(peer.clone());
    agent.set_volumes(access::libraries(&base)).unwrap();
    agent.net = Some(subnet(51));
    agent.role = Role::Host;
    let volume = agent.access.volumes.keys().next().unwrap().clone();
    let cfg = json!({"id":peer.id(),"network":access::scope(subnet(51)), "read":[volume],"remember":true});
    let mut wrong = cfg.clone();
    wrong["id"] = json!("unknown");
    assert!(agent.approve(wrong).is_err());
    agent.access.profile = Some("different-network".into());
    assert!(agent.approve(cfg.clone()).is_err());
    agent.access.profile = None;
    agent.approve(cfg).unwrap();
    let original = agent.access.roots[&peer.id()]["Documents"].clone();
    let list = json!({"op":"list","path":""});
    assert_eq!(original.run(&list, &[]).unwrap().0["write"], false);
    agent.stop();
    assert!(original.run(&list, &[]).is_err());
    drop(agent);
    let mut agent = Agent::open(&state).unwrap();
    agent.set_volumes(access::libraries(&base)).unwrap();
    agent.role = Role::Host;
    agent.net = Some(subnet(53));
    agent.restore_grants(false).unwrap();
    assert!(agent.access.roots.is_empty());
    agent.net = Some(subnet(51));
    agent.restore_grants(false).unwrap();
    let current = agent.access.roots[&peer.id()]["Documents"].clone();
    assert!(current.run(&list, &[]).is_ok());
    fs::rename(base.join("Documents"), base.join("old")).unwrap();
    fs::create_dir(base.join("Documents")).unwrap();
    assert!(current.run(&list, &[]).is_err());
    agent.set_volumes(access::libraries(&base)).unwrap();
    assert!(agent.access.roots[&peer.id()].is_empty());
    agent.revoke_access(&peer.id()).unwrap();
    drop(agent);
    assert!(Agent::open(&state).unwrap().keys.grants.is_empty());
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn large_library_pages_and_excluded_descendants() {
    let base = std::env::temp_dir().join(format!("latilume-library-pages-{}", std::process::id()));
    fs::create_dir_all(&base).unwrap();
    for i in 0..10000 {
        fs::File::create(base.join(format!("item-{i:05}"))).unwrap();
    }
    let mut folder = folder::Folder::new(&base, true, true, 0).unwrap();
    folder.restrict(true, &["protected".into()]);
    let mut offset = 0;
    let mut count = 0;
    loop {
        let page = folder
            .run(
                &json!({"op":"list","path":"","offset":offset,"limit":256}),
                &[],
            )
            .unwrap()
            .0;
        let items = page["items"].as_array().unwrap();
        assert!(items.len() <= 256);
        for item in items {
            assert_eq!(item["name"], format!("item-{count:05}"));
            count += 1;
        }
        match page["next"].as_u64() {
            Some(next) => offset = next,
            None => break,
        }
    }
    assert_eq!(count, 10000);
    fs::remove_file(base.join("item-00000")).unwrap();
    fs::create_dir(base.join("dir")).unwrap();
    fs::write(base.join("dir/protected"), "private fixture").unwrap();
    for op in ["hash", "rename", "trash"] {
        let q = json!({"root":folder.id,"op":op,"path":"dir","to":"changed"});
        assert!(folder.run(&q, &[]).is_err());
    }
    assert!(base.join("dir/protected").is_file());
    fs::remove_dir_all(base).unwrap();
}
