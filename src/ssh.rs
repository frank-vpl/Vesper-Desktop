//! Verified transport and per-session IO worker. Never replay input across reconnects.
use crate::domain::{Credential, Host, Pin, Preferences};
use async_channel::Sender;
use base64::{
    Engine,
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
};
use ssh2::{HashType, Session};
use std::{
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use zeroize::Zeroizing;
pub type Stop = Arc<AtomicBool>;
pub fn stopped(stop: &Stop) -> bool {
    stop.load(Ordering::Acquire)
}
pub fn cancel(stop: &Stop) {
    stop.store(true, Ordering::Release)
}
#[derive(Clone)]
pub struct Login {
    pub host: Host,
    pub cred: Credential,
    pub pin: Option<Pin>,
}
pub enum Fault {
    Trust(Pin),
    Changed,
    Auth,
    Network,
    Protocol,
}
impl Fault {
    pub fn text(&self) -> &'static str {
        match self {
            Self::Trust(_) => "trust_required",
            Self::Changed => "host_changed",
            Self::Auth => "auth_failed",
            Self::Network => "network_failed",
            Self::Protocol => "protocol_failed",
        }
    }
}
fn check_pin(saved: Option<&Pin>, actual: Pin) -> Result<(), Fault> {
    match saved {
        None => Err(Fault::Trust(actual)),
        Some(p) if p.endpoint == actual.endpoint && p.key == actual.key => Ok(()),
        _ => Err(Fault::Changed),
    }
}
impl Login {
    pub fn connect(&self) -> Result<Session, Fault> {
        let h = &self.host;
        if !h.valid() {
            return Err(Fault::Protocol);
        }
        let sock = (h.address.as_str(), h.port)
            .to_socket_addrs()
            .map_err(|_| Fault::Network)?
            .take(6)
            .find_map(|s| TcpStream::connect_timeout(&s, Duration::from_secs(8)).ok())
            .ok_or(Fault::Network)?;
        let _ = sock.set_nodelay(true);
        let mut s = Session::new().map_err(|_| Fault::Protocol)?;
        s.set_timeout(15000);
        s.set_tcp_stream(sock);
        s.handshake().map_err(|_| Fault::Network)?;
        let key = s.host_key().ok_or(Fault::Protocol)?.0;
        let hash = s.host_key_hash(HashType::Sha256).ok_or(Fault::Protocol)?;
        check_pin(
            self.pin.as_ref(),
            Pin {
                endpoint: h.endpoint(),
                key: STANDARD.encode(key),
                fingerprint: format!("SHA256:{}", STANDARD_NO_PAD.encode(hash)),
            },
        )?;
        let c = &self.cred;
        match c.kind.as_str() {
            "PASSWORD" => s.userauth_password(&h.user, &c.secret),
            "PRIVATE_KEY" => s.userauth_pubkey_memory(
                &h.user,
                None,
                &c.secret,
                (!c.passphrase.is_empty()).then_some(c.passphrase.as_str()),
            ),
            "AGENT" => s.userauth_agent(&h.user),
            _ => return Err(Fault::Auth),
        }
        .map_err(|_| Fault::Auth)?;
        if !s.authenticated() {
            return Err(Fault::Auth);
        }
        Ok(s)
    }
    pub fn auxiliary(&self) -> anyhow::Result<Session> {
        self.connect().map_err(|f| anyhow::anyhow!(f.text()))
    }
}
pub enum Input {
    Data(Zeroizing<Vec<u8>>),
    Resize(u32, u32),
}
pub enum Update {
    Connected,
    Output(Vec<u8>),
    Reconnecting(u32),
    Error(Fault),
    Exited,
}
pub struct Shell {
    pub tx: mpsc::SyncSender<Input>,
    pub stop: Stop,
}
impl Drop for Shell {
    fn drop(&mut self) {
        cancel(&self.stop);
    }
}
pub fn shell(login: Login, prefs: Preferences) -> (Shell, async_channel::Receiver<Update>) {
    let (tx, rx) = mpsc::sync_channel(1024);
    let (events, out) = async_channel::bounded(64);
    let stop = Stop::default();
    let flag = stop.clone();
    thread::spawn(move || {
        let mut tries = 0;
        while !stopped(&flag) {
            let start = Instant::now();
            match run(&login, &prefs, &events, &rx, &flag) {
                Ok(()) => {
                    let _ = events.send_blocking(Update::Exited);
                    break;
                }
                Err(Fault::Network) if prefs.reconnect && tries < 5 && !stopped(&flag) => {
                    if start.elapsed() > Duration::from_secs(60) {
                        tries = 0;
                    }
                    tries += 1;
                    if events.send_blocking(Update::Reconnecting(tries)).is_err() {
                        break;
                    }
                    for _ in 0..(10 << (tries - 1)) {
                        if stopped(&flag) {
                            return;
                        }
                        thread::sleep(Duration::from_millis(100));
                    }
                    while rx.try_recv().is_ok() {}
                }
                Err(e) => {
                    let _ = events.send_blocking(Update::Error(e));
                    break;
                }
            }
        }
    });
    (Shell { tx, stop }, out)
}
fn run(
    login: &Login,
    p: &Preferences,
    events: &Sender<Update>,
    rx: &mpsc::Receiver<Input>,
    stop: &Stop,
) -> Result<(), Fault> {
    let s = login.connect()?;
    if stopped(stop) {
        return Ok(());
    }
    let mut ch = s.channel_session().map_err(|_| Fault::Protocol)?;
    ch.request_pty("xterm-256color", None, Some((100, 32, 0, 0)))
        .map_err(|_| Fault::Protocol)?;
    ch.shell().map_err(|_| Fault::Protocol)?;
    if p.keep_alive {
        s.set_keepalive(true, 25);
    }
    s.set_blocking(false);
    events
        .send_blocking(Update::Connected)
        .map_err(|_| Fault::Network)?;
    let mut last = Instant::now();
    let mut pending = None;
    let mut offset = 0;
    let mut buf = [0; 32768];
    while !stopped(stop) {
        if p.keep_alive && last.elapsed() > Duration::from_secs(25) {
            s.keepalive_send().map_err(|_| Fault::Network)?;
            last = Instant::now();
        }
        let mut active = false;
        for _ in 0..64 {
            if pending.is_none() {
                pending = rx.try_recv().ok();
            }
            match pending.as_ref() {
                Some(Input::Data(bytes)) => match ch.write(&bytes[offset..]) {
                    Ok(0) => return Err(Fault::Network),
                    Ok(n) => {
                        offset += n;
                        if offset < bytes.len() {
                            break;
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                    Err(_) => return Err(Fault::Network),
                },
                Some(Input::Resize(w, h)) => {
                    if let Err(e) = ch.request_pty_size(*w, *h, None, None)
                        && e.code() == ssh2::ErrorCode::Session(-37)
                    {
                        break;
                    }
                }
                None => break,
            }
            active = true;
            pending = None;
            offset = 0;
        }
        match ch.read(&mut buf) {
            Ok(0) if ch.eof() => return Ok(()),
            Ok(0) => {}
            Ok(n) => {
                events
                    .send_blocking(Update::Output(buf[..n].to_vec()))
                    .map_err(|_| Fault::Network)?;
                active = true;
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {}
            Err(_) => return Err(Fault::Network),
        }
        if !active {
            let delay = Duration::from_millis(if p.low_power { 28 } else { 8 });
            if pending.is_none() {
                pending = rx.recv_timeout(delay).ok();
            } else {
                thread::sleep(delay)
            }
        }
    }
    Ok(())
}
/// Same fixed probe as Android, wrapped in `sh -c '...'` exactly like the
/// Android client. Line endings are normalized first: a Windows checkout
/// with autocrlf would otherwise embed CRLF in the script, the remote shell
/// would run commands with a trailing carriage return, and the final
/// `vesper_end=1` marker would never match.
pub fn metrics_command() -> String {
    let script = include_str!("../assets/server_metrics.sh").replace("\r\n", "\n");
    format!("sh -c '{}'", script.replace('\'', "'\\''"))
}
pub fn metrics(s: &Session) -> anyhow::Result<String> {
    let mut ch = s
        .channel_session()
        .map_err(|e| anyhow::anyhow!("metrics channel: {e}"))?;
    ch.exec(&metrics_command())
        .map_err(|e| anyhow::anyhow!("metrics exec: {e}"))?;
    let mut data = String::new();
    Read::take(&mut ch, 65536)
        .read_to_string(&mut data)
        .map_err(|e| anyhow::anyhow!("metrics read: {e}"))?;
    let _ = ch.wait_eof();
    let _ = ch.wait_close();
    if !data
        .lines()
        .any(|l| l.trim_end_matches('\r') == "vesper_end=1")
    {
        let mut err = String::new();
        let _ = ch.stderr().take(512).read_to_string(&mut err);
        let detail = err.lines().next().unwrap_or("").trim();
        anyhow::bail!(
            "metrics incomplete (exit {}): {}",
            ch.exit_status()
                .map(|c| c.to_string())
                .unwrap_or_else(|_| "?".into()),
            if detail.is_empty() {
                "no output from server"
            } else {
                detail
            }
        );
    }
    Ok(data)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metrics_command_is_posix_sh_without_crlf() {
        let cmd = metrics_command();
        assert!(cmd.starts_with("sh -c '"));
        assert!(cmd.ends_with('\''));
        assert!(!cmd.contains('\r'));
        assert!(cmd.contains("vesper_end=1"));
    }
    #[test]
    fn pins_are_mandatory() {
        let p = Pin {
            endpoint: "x:22".into(),
            key: "abc".into(),
            fingerprint: "a".into(),
        };
        assert!(matches!(check_pin(None, p.clone()), Err(Fault::Trust(_))));
        assert!(check_pin(Some(&p), p.clone()).is_ok());
        assert!(matches!(
            check_pin(
                Some(&p),
                Pin {
                    key: "def".into(),
                    ..p.clone()
                }
            ),
            Err(Fault::Changed)
        ));
    }
}
