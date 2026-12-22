//! Noise XX with a short authentication string checked out of band.
//! Bounded records for trust decisions and explicitly granted hosting.
use super::{Result, FAILED};
use snow::{Builder, TransportState};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

fn builder<'a>() -> Builder<'a> {
    Builder::new("Noise_XX_25519_ChaChaPoly_BLAKE2s".parse().unwrap())
}

pub fn identity() -> Result<[u8; 32]> {
    builder()
        .generate_keypair()
        .map_err(|_| FAILED)?
        .private
        .try_into()
        .map_err(|_| FAILED)
}

pub struct Channel {
    stream: TcpStream,
    transport: TransportState,
    pub peer: [u8; 32],
    pub display: String,
    pub expected: String,
}

// A slow peer must not keep Stop queued indefinitely by trickling one byte
// before each socket timeout. Bound the whole frame, including its header.
fn read_until(stream: &mut TcpStream, mut buf: &mut [u8], end: Instant) -> Result<()> {
    while !buf.is_empty() {
        let remaining = end.checked_duration_since(Instant::now()).ok_or(FAILED)?;
        stream
            .set_read_timeout(Some(remaining))
            .map_err(|_| FAILED)?;
        let n = stream.read(buf).map_err(|_| FAILED)?;
        if n == 0 {
            return Err(FAILED);
        }
        buf = &mut buf[n..];
    }
    Ok(())
}

fn frame(stream: &mut TcpStream, buf: &mut [u8], end: Instant) -> Result<usize> {
    let mut size = [0; 2];
    read_until(stream, &mut size, end)?;
    let n = u16::from_be_bytes(size) as usize;
    read_until(stream, buf.get_mut(..n).ok_or(FAILED)?, end)?;
    Ok(n)
}

fn write(stream: &mut TcpStream, msg: &[u8]) -> Result<()> {
    stream
        .write_all(&(msg.len() as u16).to_be_bytes())
        .map_err(|_| FAILED)?;
    stream.write_all(msg).map_err(|_| FAILED)
}

impl Channel {
    pub fn open(mut stream: TcpStream, secret: &[u8], initiator: bool) -> Result<Self> {
        let end = Instant::now() + Duration::from_secs(4);
        let timeout = Some(Duration::from_secs(2));
        stream.set_write_timeout(timeout).map_err(|_| FAILED)?;
        stream.set_nodelay(true).map_err(|_| FAILED)?;
        let setup = builder()
            .prologue(b"Latilume LAN v1")
            .map_err(|_| FAILED)?
            .local_private_key(secret)
            .map_err(|_| FAILED)?;
        let mut state = if initiator {
            setup.build_initiator()
        } else {
            setup.build_responder()
        }
        .map_err(|_| FAILED)?;
        let mut buf = [0; 256];
        for sending in [initiator, !initiator, initiator] {
            if sending {
                let n = state.write_message(&[], &mut buf).map_err(|_| FAILED)?;
                write(&mut stream, &buf[..n])?;
            } else {
                let n = frame(&mut stream, &mut buf, end)?;
                if state
                    .read_message(&buf[..n], &mut [0; 256])
                    .map_err(|_| FAILED)?
                    != 0
                {
                    return Err(FAILED);
                }
            }
        }
        let peer = state
            .get_remote_static()
            .ok_or(FAILED)?
            .try_into()
            .map_err(|_| FAILED)?;
        let hash = state.get_handshake_hash();
        let digits = |offset| {
            let value = u32::from_be_bytes(hash[offset..offset + 4].try_into().unwrap());
            format!("{:06}", value % 1_000_000)
        };
        let (display, expected) = if initiator {
            (digits(0), digits(4))
        } else {
            (digits(4), digits(0))
        };
        Ok(Self {
            stream,
            peer,
            display,
            expected,
            transport: state.into_transport_mode().map_err(|_| FAILED)?,
        })
    }

    pub fn send(&mut self, message: u8) -> Result<()> {
        let mut buf = [0; 64];
        let n = self
            .transport
            .write_message(&[message], &mut buf)
            .map_err(|_| FAILED)?;
        write(&mut self.stream, &buf[..n])
    }

    pub fn receive(&mut self) -> Result<u8> {
        let mut buf = [0; 64];
        let n = frame(
            &mut self.stream,
            &mut buf,
            Instant::now() + Duration::from_secs(2),
        )?;
        let mut msg = [0; 64];
        match self.transport.read_message(&buf[..n], &mut msg) {
            Ok(1) => Ok(msg[0]),
            _ => Err(FAILED),
        }
    }

    pub fn ready(&self) -> Result<bool> {
        self.stream.set_nonblocking(true).map_err(|_| FAILED)?;
        let peek = self.stream.peek(&mut [0]);
        self.stream.set_nonblocking(false).map_err(|_| FAILED)?;
        match peek {
            Ok(0) => Err("Peer disconnected."),
            Ok(_) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(false),
            _ => Err(FAILED),
        }
    }
}

// One authenticated Noise record per bounded hosting request or reply.
impl Channel {
    pub fn send_data(&mut self, data: &[u8]) -> Result<()> {
        if data.len() > 60_000 {
            return Err("Page too large.");
        }
        let mut buf = vec![0; data.len() + 16];
        let n = self
            .transport
            .write_message(data, &mut buf)
            .map_err(|_| FAILED)?;
        write(&mut self.stream, &buf[..n])
    }

    pub fn socket(&self) -> Result<TcpStream> {
        self.stream.try_clone().map_err(|_| FAILED)
    }
    pub fn data(&mut self) -> Result<Vec<u8>> {
        self.data_timeout(Duration::from_secs(3))
    }
    pub fn data_timeout(&mut self, timeout: Duration) -> Result<Vec<u8>> {
        let mut buf = vec![0; 60016];
        let n = frame(&mut self.stream, &mut buf, Instant::now() + timeout)?;
        let mut out = vec![0; n];
        let size = self
            .transport
            .read_message(&buf[..n], &mut out)
            .map_err(|_| FAILED)?;
        out.truncate(size);
        Ok(out)
    }
}
