use super::{Result, FAILED, PORT};
use if_addrs::IfAddr;
use socket2::{Domain, Socket, Type};
use std::net::{Ipv4Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::Duration;

pub const QUERY: &[u8] = b"latilume/1?";
pub const BEACON: &[u8] = b"latilume/1!";

#[derive(Clone, Copy)]
pub struct Net {
    pub ip: Ipv4Addr,
    pub mask: Ipv4Addr,
}

pub fn interfaces() -> Vec<Net> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.addr {
            IfAddr::V4(v) if v.ip.is_private() || v.ip.is_link_local() => Some(Net {
                ip: v.ip,
                mask: v.netmask,
            }),
            _ => None,
        })
        .collect()
}

#[cfg(target_os = "linux")]
pub fn connection_profile(net: Net) -> Option<String> {
    let device = if_addrs::get_if_addrs()
        .ok()?
        .into_iter()
        .find(|i| i.ip() == std::net::IpAddr::V4(net.ip))?;
    let index = std::fs::read_to_string(
        std::path::Path::new("/sys/class/net")
            .join(device.name)
            .join("ifindex"),
    )
    .ok()?;
    let index: u32 = index.trim().parse().ok()?;
    let state = std::fs::read_to_string(format!("/run/NetworkManager/devices/{index}")).ok()?;
    state
        .lines()
        .find_map(|line| line.strip_prefix("connection-uuid="))
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

impl Net {
    pub fn broadcast(self) -> Ipv4Addr {
        (u32::from(self.ip) | !u32::from(self.mask)).into()
    }

    pub fn permits(self, other: Ipv4Addr) -> bool {
        let mask = u32::from(self.mask);
        let base = u32::from(self.ip) & mask;
        let mut private = other.is_private() || other.is_link_local();
        if cfg!(test) && self.ip.is_loopback() {
            private = other.is_loopback();
        }
        private
            && mask != 0
            && other != self.ip
            && other != self.broadcast()
            && u32::from(other) != base
            && u32::from(other) & mask == base
    }

    pub fn connect(self, target: Ipv4Addr) -> Result<TcpStream> {
        if !self.permits(target) {
            return Err("Choose another private address on this network.");
        }
        let socket = Socket::new(Domain::IPV4, Type::STREAM, None).map_err(|_| FAILED)?;
        socket
            .bind(&SocketAddr::from((self.ip, 0)).into())
            .map_err(|_| FAILED)?;
        socket
            .connect_timeout(
                &SocketAddr::from((target, PORT)).into(),
                Duration::from_secs(3),
            )
            .map_err(|_| FAILED)?;
        Ok(socket.into())
    }
}

pub fn datagrams(net: Net, socket: &UdpSocket, reply: bool, found: &mut Vec<Ipv4Addr>) {
    let mut buf = [0; 64];
    for _ in 0..32 {
        let Ok((len, SocketAddr::V4(from))) = socket.recv_from(&mut buf) else {
            break;
        };
        let ip = *from.ip();
        if !net.permits(ip) {
            continue;
        }
        if reply && &buf[..len] == QUERY {
            let _ = socket.send_to(BEACON, from);
        } else if !reply
            && from.port() == PORT
            && &buf[..len] == BEACON
            && found.len() < 32
            && !found.contains(&ip)
        {
            found.push(ip);
        }
    }
}
