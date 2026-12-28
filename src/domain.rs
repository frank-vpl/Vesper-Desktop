use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashSet},
    sync::LazyLock,
};
use zeroize::ZeroizeOnDrop;
pub fn id() -> String {
    uuid::Uuid::new_v4().to_string()
}
pub fn now() -> i64 {
    std::time::UNIX_EPOCH
        .elapsed()
        .unwrap_or_default()
        .as_millis() as i64
}
type Catalog = BTreeMap<String, Vec<String>>;
pub static SYSTEMS: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/systems.json")).unwrap());
pub static THEMES: LazyLock<Catalog> =
    LazyLock::new(|| serde_json::from_str(include_str!("../assets/themes.json")).unwrap());

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Host {
    pub id: String,
    pub name: String,
    pub address: String,
    pub user: String,
    pub port: u16,
    pub group: String,
    pub os: String,
    pub favorite: bool,
    pub credential_id: Option<String>,
    pub notes: String,
    pub last_used: i64,
}
impl Default for Host {
    fn default() -> Self {
        Self {
            id: id(),
            name: String::new(),
            address: String::new(),
            user: "root".into(),
            port: 22,
            group: String::new(),
            os: "LINUX".into(),
            favorite: false,
            credential_id: None,
            notes: String::new(),
            last_used: 0,
        }
    }
}
pub fn valid_address(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && !s.starts_with('-')
        && (s.parse::<std::net::Ipv6Addr>().is_ok()
            || s.chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_')))
}
pub fn mask(s: &str) -> String {
    let tail = s.rsplit_once(['.', ':']).map(|p| p.1).unwrap_or("");
    if tail.is_empty() {
        "*****".into()
    } else {
        format!("*****.{tail}")
    }
}
impl Host {
    pub fn valid(&self) -> bool {
        valid_address(&self.address)
            && !self.id.is_empty()
            && !self.name.trim().is_empty()
            && self.port != 0
            && SYSTEMS.contains_key(&self.os)
            && !self.user.is_empty()
            && !self
                .user
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "/@:;|&\x60".contains(c))
    }
    pub fn endpoint(&self) -> String {
        format!("{}:{}", self.address.to_lowercase(), self.port)
    }
    pub fn label(&self, hide: bool) -> String {
        if hide && self.name.eq_ignore_ascii_case(&self.address) {
            mask(&self.address)
        } else {
            self.name.clone()
        }
    }
    pub fn summary(&self, hide: bool) -> String {
        let a = if hide {
            mask(&self.address)
        } else if self.address.contains(':') {
            format!("[{}]", self.address)
        } else {
            self.address.clone()
        };
        format!("{}@{}:{}", self.user, a, self.port)
    }
    pub fn parse(raw: &str) -> Result<Self> {
        let words: Vec<_> = raw.split_whitespace().collect();
        let parts = if words.first().is_some_and(|s| s.eq_ignore_ascii_case("ssh")) {
            &words[1..]
        } else {
            &words[..]
        };
        let (s, p) = match parts {
            [s] => (*s, None),
            [s, "-p", p] | ["-p", p, s] => (*s, Some(p.parse::<u16>()?)),
            _ => bail!("endpoint"),
        };
        let s = s
            .strip_prefix("ssh://")
            .map(|a| a.strip_suffix('/').unwrap_or(a))
            .unwrap_or(s);
        let (user, a) = s.split_once('@').unwrap_or(("root", s));
        let (a, suffix) = if let Some(s) = a.strip_prefix('[') {
            let (v, p) = s.split_once(']').ok_or_else(|| anyhow::anyhow!("IPv6"))?;
            ensure!(v.parse::<std::net::Ipv6Addr>().is_ok());
            (v, p)
        } else if a.matches(':').count() == 1 {
            a.split_at(a.find(':').unwrap())
        } else {
            (a, "")
        };
        let port = if suffix.is_empty() {
            p.unwrap_or(22)
        } else {
            ensure!(p.is_none() && suffix.starts_with(':'));
            suffix[1..].parse()?
        };
        let h = Self {
            name: a.into(),
            address: a.into(),
            port,
            user: user.into(),
            ..Default::default()
        };
        ensure!(h.valid());
        Ok(h)
    }
}
#[derive(Clone, Default, Serialize, Deserialize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
pub struct Credential {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub secret: String,
    #[serde(default)]
    pub passphrase: String,
    #[serde(default)]
    pub public_key: String,
}
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Snippet {
    pub id: String,
    pub name: String,
    pub command: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    pub endpoint: String,
    pub key: String,
    pub fingerprint: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub time: i64,
    pub host: String,
    pub kind: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Preferences {
    pub appearance: String,
    pub language: String,
    pub reconnect: bool,
    pub keep_alive: bool,
    pub low_power: bool,
    pub secure_screen: bool,
    pub font_size: u8,
    pub palette: String,
    pub hide_ip: bool,
    pub autocomplete: bool,
    pub vault_password: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            appearance: "DARK".into(),
            language: "en".into(),
            reconnect: true,
            keep_alive: true,
            low_power: false,
            secure_screen: true,
            font_size: 14,
            palette: "VESPER_DARK".into(),
            hide_ip: true,
            autocomplete: true,
            vault_password: true,
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Vault {
    pub version: u8,
    pub hosts: Vec<Host>,
    pub credentials: Vec<Credential>,
    pub snippets: Vec<Snippet>,
    pub groups: Vec<String>,
    pub pins: Vec<Pin>,
    pub events: Vec<Event>,
    pub preferences: Preferences,
}
impl Default for Vault {
    fn default() -> Self {
        Self {
            version: 1,
            hosts: vec![],
            credentials: vec![],
            snippets: [
                ("System uptime", "uptime"),
                ("Disk usage", "df -h"),
                ("Memory usage", "free -h"),
                ("OS information", "cat /etc/os-release"),
            ]
            .into_iter()
            .map(|(n, c)| Snippet {
                id: id(),
                name: n.into(),
                command: c.into(),
            })
            .collect(),
            groups: vec![],
            pins: vec![],
            events: vec![],
            preferences: Preferences::default(),
        }
    }
}
impl Vault {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.version == 1
                && self.hosts.len() <= 5000
                && self.credentials.len() <= 2000
                && self.snippets.len() <= 2000
                && self.groups.len() <= 5000
                && self.pins.len() <= 10000
                && self.events.len() <= 250
        );
        let mut ids = HashSet::new();
        for c in &self.credentials {
            ensure!(
                !c.id.trim().is_empty()
                    && ids.insert(&c.id)
                    && !c.name.trim().is_empty()
                    && !c.secret.is_empty()
                    && matches!(c.kind.as_str(), "PASSWORD" | "PRIVATE_KEY")
            );
        }
        let mut hosts = HashSet::new();
        for h in &self.hosts {
            ensure!(
                h.valid()
                    && hosts.insert(&h.id)
                    && h.credential_id.as_ref().is_none_or(|id| ids.contains(id))
            );
        }
        let mut snippets = HashSet::new();
        for s in &self.snippets {
            ensure!(
                !s.id.trim().is_empty()
                    && snippets.insert(&s.id)
                    && !s.name.trim().is_empty()
                    && !s.command.trim().is_empty()
            );
        }
        let mut pins = HashSet::new();
        for p in &self.pins {
            ensure!(pins.insert(&p.endpoint) && !p.key.is_empty());
        }
        let p = &self.preferences;
        ensure!(
            matches!(p.appearance.as_str(), "DARK" | "LIGHT" | "SYSTEM")
                && (10..=22).contains(&p.font_size)
                && THEMES.contains_key(&p.palette)
        );
        Ok(())
    }
    pub fn record(&mut self, h: &Host, kind: &str) {
        if self.events.len() >= 250 {
            self.events.remove(0);
        }
        self.events.push(Event {
            host: h.id.clone(),
            kind: kind.into(),
            time: now(),
        });
        if kind == "connected_event"
            && let Some(h) = self.hosts.iter_mut().find(|x| x.id == h.id)
        {
            h.last_used = now();
        }
    }
    pub fn upsert(&mut self, h: Host) {
        if !h.group.is_empty() && !self.groups.contains(&h.group) {
            self.groups.push(h.group.clone());
        }
        if let Some(x) = self.hosts.iter_mut().find(|x| x.id == h.id) {
            *x = h;
        } else {
            self.hosts.push(h);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_connect() {
        for (s, a, p) in [
            ("ssh user@box -p 2222", "box", 2222),
            ("ssh://a@[::1]:2200/", "::1", 2200),
            ("user@server", "server", 22),
            ("host:222", "host", 222),
        ] {
            let h = Host::parse(s).unwrap();
            assert_eq!(h.address, a);
            assert_eq!(h.port, p);
        }
        for s in [
            "ssh u@bad | sh",
            "u@a;id",
            "ssh://u:p@box",
            "a@x:0",
            "a@box:65536",
            "u@/bad",
            "a@b@c",
            "-oProxyCommand=test",
            "ssh://demo/home",
        ] {
            assert!(Host::parse(s).is_err(), "{s}")
        }
    }
    #[test]
    fn privacy() {
        let h = Host::parse("root@192.0.2.89").unwrap();
        assert_eq!(h.label(true), "*****.89");
        assert_eq!(h.address, "192.0.2.89");
    }
    #[test]
    fn catalogs() {
        assert_eq!(THEMES.len(), 43);
        assert_eq!(SYSTEMS.len(), 24);
    }
    #[test]
    fn dangling() {
        let mut v = Vault::default();
        let mut h = Host::parse("root@localhost").unwrap();
        h.credential_id = Some("unknown".into());
        v.hosts.push(h);
        assert!(v.validate().is_err());
    }
}
