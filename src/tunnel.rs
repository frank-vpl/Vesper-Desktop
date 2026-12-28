use crate::ssh::{Login, Stop, cancel, stopped};
use anyhow::{Result, ensure};
use std::{
    io::{ErrorKind::WouldBlock, Read, Write},
    net::{Shutdown, TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::Duration,
};

pub struct Tunnel {
    pub port: u16,
    pub target: String,
    stop: Stop,
}
impl Drop for Tunnel {
    fn drop(&mut self) {
        cancel(&self.stop);
    }
}
pub fn open(login: Login, port: u16, host: String, remote: u16) -> Result<Tunnel> {
    ensure!(crate::domain::valid_address(&host) && remote != 0);
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    listener.set_nonblocking(true)?;
    let tunnel = Tunnel {
        port: listener.local_addr()?.port(),
        target: format!("{host}:{remote}"),
        stop: Stop::default(),
    };
    let stop = tunnel.stop.clone();
    thread::spawn(move || {
        let active = Arc::new(());
        while !stopped(&stop) {
            match listener.accept() {
                Ok((socket, _)) if Arc::strong_count(&active) <= 16 => {
                    let (guard, login, host, stop) =
                        (active.clone(), login.clone(), host.clone(), stop.clone());
                    thread::spawn(move || {
                        let _ = relay(socket, login, &host, remote, &stop);
                        drop(guard);
                    });
                }
                Ok(_) => {}
                Err(e) if e.kind() == WouldBlock => thread::sleep(Duration::from_millis(32)),
                Err(_) => break,
            }
        }
    });
    Ok(tunnel)
}
#[derive(Default)]
struct Pipe {
    bytes: Vec<u8>,
    offset: usize,
    eof: bool,
}
impl Pipe {
    fn pump(&mut self, src: &mut impl Read, dst: &mut impl Write) -> Result<bool> {
        if self.eof {
            return Ok(false);
        }
        if self.offset == self.bytes.len() {
            self.bytes.resize(32768, 0);
            match src.read(&mut self.bytes) {
                Ok(0) => {
                    self.eof = true;
                    return Ok(false);
                }
                Ok(n) => {
                    self.bytes.truncate(n);
                    self.offset = 0;
                }
                Err(e) if e.kind() == WouldBlock => {
                    self.bytes.clear();
                    self.offset = 0;
                    return Ok(false);
                }
                Err(e) => return Err(e.into()),
            }
        }
        match dst.write(&self.bytes[self.offset..]) {
            Ok(n) => {
                ensure!(n > 0);
                self.offset += n;
                Ok(true)
            }
            Err(e) if e.kind() == WouldBlock => Ok(false),
            Err(e) => Err(e.into()),
        }
    }
}
fn relay(mut socket: TcpStream, login: Login, host: &str, port: u16, stop: &Stop) -> Result<()> {
    let session = login.auxiliary()?;
    if stopped(stop) {
        return Ok(());
    }
    let mut ch = session.channel_direct_tcpip(host, port, None)?;
    socket.set_nonblocking(true)?;
    socket.set_nodelay(true)?;
    session.set_blocking(false);
    let (mut up, mut down) = (Pipe::default(), Pipe::default());
    let (mut sent, mut closed) = (false, false);
    while !stopped(stop) {
        let a = up.pump(&mut socket, &mut ch)?;
        if up.eof && !sent {
            match ch.send_eof() {
                Ok(()) => sent = true,
                Err(e) if e.code() == ssh2::ErrorCode::Session(-37) => {}
                Err(e) => return Err(e.into()),
            }
        }
        let b = down.pump(&mut ch, &mut socket)?;
        if down.eof && !closed {
            let _ = socket.shutdown(Shutdown::Write);
            closed = true;
        }
        if sent && closed {
            break;
        }
        if !a && !b {
            thread::sleep(Duration::from_millis(4));
        }
    }
    Ok(())
}
