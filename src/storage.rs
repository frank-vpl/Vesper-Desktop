//! Atomic encrypted device vault and interoperable Android ZIP archives.
use crate::domain::{Credential, Vault, id};
use anyhow::{Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use openssl::{
    hash::MessageDigest,
    pkcs5::pbkdf2_hmac,
    rand::rand_bytes,
    rsa::Rsa,
    symm::{Cipher, decrypt_aead, encrypt_aead},
};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;
use zeroize::Zeroizing;
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const DEVICE: &[u8] = b"VESPER-DESKTOP-1";
const BACKUP: &[u8] = b"VESPER-BACKUP-1";
const ENTRY: &str = "vesper-v1.enc";
const MAX: usize = 16 * 1024 * 1024;
type Key = Zeroizing<[u8; 32]>;
fn derive(pass: &str, salt: &[u8], portable: bool) -> Result<Key> {
    let mut key = Zeroizing::new([0; 32]);
    // Android v1 specifies a fixed work factor and digest.
    let digest = if portable {
        MessageDigest::sha1()
    } else {
        MessageDigest::sha256()
    };
    pbkdf2_hmac(pass.as_bytes(), salt, 1_300_000, digest, &mut key[..])?;
    Ok(key)
}
fn header(magic: &[u8]) -> Result<Vec<u8>> {
    let mut salt = [0; 16];
    rand_bytes(&mut salt)?;
    Ok([magic, &salt].concat())
}
fn encode(v: &Vault, h: &[u8], key: &Key) -> Result<Vec<u8>> {
    v.validate()?;
    let json = Zeroizing::new(serde_json::to_vec(v)?);
    ensure!(json.len() <= MAX);
    let mut iv = [0; 12];
    let mut tag = [0; 16];
    rand_bytes(&mut iv)?;
    let body = encrypt_aead(
        Cipher::aes_256_gcm(),
        &key[..],
        Some(&iv),
        h,
        &json,
        &mut tag,
    )?;
    Ok([h, &iv, &body, &tag].concat())
}
fn decode_key(data: &[u8], magic: &[u8], k: &Key) -> Result<Vault> {
    let n = magic.len() + 16;
    ensure!(data.starts_with(magic) && data.len() > n + 28 && data.len() <= MAX + n + 28);
    let end = data.len() - 16;
    let json = Zeroizing::new(decrypt_aead(
        Cipher::aes_256_gcm(),
        &k[..],
        Some(&data[n..n + 12]),
        &data[..n],
        &data[n + 12..end],
        &data[end..],
    )?);
    let mut v: Vault = serde_json::from_slice(&json)?;
    if magic == BACKUP {
        v.events.clear();
        v.pins.clear();
    }
    v.validate()?;
    Ok(v)
}
fn decode(data: &[u8], magic: &[u8], pass: &str) -> Result<(Vault, Key)> {
    let n = magic.len() + 16;
    ensure!(data.starts_with(magic) && data.len() > n + 28 && data.len() <= MAX + n + 28);
    let k = derive(pass, &data[magic.len()..n], magic == BACKUP)?;
    Ok((decode_key(data, magic, &k)?, k))
}
/// Sidecar holding the random device key while the vault password is disabled.
fn key_file(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.key", file.display()))
}
pub fn password_required(file: &Path) -> bool {
    !key_file(file).exists()
}
fn read_bounded(r: impl Read) -> Result<Vec<u8>> {
    let mut data = Vec::new();
    r.take(MAX as u64 + 1025).read_to_end(&mut data)?;
    ensure!(data.len() <= MAX + 1024);
    Ok(data)
}
pub fn location() -> Result<PathBuf> {
    Ok(directories::ProjectDirs::from("io", "Vesper", "Vesper VPS")
        .ok_or_else(|| anyhow::anyhow!("No local data folder"))?
        .data_local_dir()
        .join("vault.v1"))
}
pub struct Store {
    file: PathBuf,
    key: Key,
    header: Vec<u8>,
    _lock: File,
}
impl Store {
    pub fn open(file: PathBuf, password: &str, create: bool) -> Result<(Store, Vault)> {
        let dir = file.parent().unwrap();
        std::fs::create_dir_all(dir)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(file.with_extension("lock"))?;
        fs2::FileExt::try_lock_exclusive(&lock)?;
        let (v, key, h) = if create {
            ensure!(!file.try_exists()? && password.chars().count() >= 12);
            let h = header(DEVICE)?;
            (
                Vault::default(),
                derive(password, &h[DEVICE.len()..], false)?,
                h,
            )
        } else {
            let data = read_bounded(File::open(&file)?)?;
            let (v, key) = decode(&data, DEVICE, password)?;
            (v, key, data[..DEVICE.len() + 16].to_vec())
        };
        let store = Store {
            file,
            key,
            header: h,
            _lock: lock,
        };
        if create {
            store.write(&v, true)?;
        }
        Ok((store, v))
    }
    fn write(&self, v: &Vault, create: bool) -> Result<()> {
        self.write_with(v, &self.header, &self.key, create)
    }
    fn write_with(&self, v: &Vault, header: &[u8], key: &Key, create: bool) -> Result<()> {
        let mut tmp = NamedTempFile::new_in(self.file.parent().unwrap())?;
        tmp.write_all(&encode(v, header, key)?)?;
        tmp.as_file().sync_all()?;
        if create {
            tmp.persist_noclobber(&self.file)?;
        } else {
            tmp.persist(&self.file)?;
        }
        Ok(())
    }
    pub fn save(&self, v: &Vault) -> Result<()> {
        self.write(v, false)
    }
    pub fn path(&self) -> &Path {
        &self.file
    }
    /// Open without a passphrase using the device key stored beside the vault.
    /// Only possible after the user disables the vault password in Settings.
    pub fn open_auto(file: PathBuf) -> Result<(Store, Vault)> {
        let dir = file.parent().unwrap();
        std::fs::create_dir_all(dir)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(file.with_extension("lock"))?;
        fs2::FileExt::try_lock_exclusive(&lock)?;
        let raw = Zeroizing::new(std::fs::read(key_file(&file))?);
        let decoded = Zeroizing::new(STANDARD.decode(raw.trim_ascii())?);
        ensure!(decoded.len() == 32);
        let mut key = Zeroizing::new([0; 32]);
        key.copy_from_slice(&decoded);
        let data = read_bounded(File::open(&file)?)?;
        // The key file is the authority: a crash between rekeying and saving
        // the preference must not strand a vault that the device key opens.
        // The UI reconciles preferences.vault_password after auto-open.
        let v = decode_key(&data, DEVICE, &key)?;
        Ok((
            Store {
                header: data[..DEVICE.len() + 16].to_vec(),
                file,
                key,
                _lock: lock,
            },
            v,
        ))
    }
    /// Switch between passphrase protection and the device key, re-encrypting
    /// the vault in place. `None` disables the entry password (default on).
    pub fn rekey(&mut self, v: &Vault, password: Option<&str>) -> Result<()> {
        let header = header(DEVICE)?;
        match password {
            Some(pass) => {
                ensure!(pass.chars().count() >= 12);
                let key = derive(pass, &header[DEVICE.len()..], false)?;
                self.write_with(v, &header, &key, false)?;
                let _ = std::fs::remove_file(key_file(&self.file));
                self.header = header;
                self.key = key;
            }
            None => {
                let mut key = Zeroizing::new([0; 32]);
                rand_bytes(&mut key[..])?;
                // Key file first: if anything fails afterwards, the old
                // passphrase still opens the vault from the unlock form.
                let path = key_file(&self.file);
                let mut tmp = NamedTempFile::new_in(self.file.parent().unwrap())?;
                tmp.write_all(STANDARD.encode(&key[..]).as_bytes())?;
                tmp.as_file().sync_all()?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(tmp.path(), std::fs::Permissions::from_mode(0o600))?;
                }
                tmp.persist(&path)?;
                self.write_with(v, &header, &key, false)?;
                self.header = header;
                self.key = key;
            }
        }
        Ok(())
    }
}
/// Verify the current passphrase against the vault file without opening a
/// second Store (the running app already holds the file lock).
pub fn verify_password(file: &Path, password: &str) -> Result<()> {
    let data = read_bounded(File::open(file)?)?;
    decode(&data, DEVICE, password)?;
    Ok(())
}
pub fn export(file: &Path, mut v: Vault, password: &str) -> Result<()> {
    ensure!(password.chars().count() >= 12);
    v.events.clear();
    v.pins.clear();
    let h = header(BACKUP)?;
    let key = derive(password, &h[BACKUP.len()..], true)?;
    let mut tmp = NamedTempFile::new_in(file.parent().unwrap())?;
    let mut writer = ZipWriter::new(tmp.as_file_mut());
    writer.start_file(
        ENTRY,
        SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
    )?;
    writer.write_all(&encode(&v, &h, &key)?)?;
    writer.finish()?.sync_all()?;
    tmp.persist(file)?;
    Ok(())
}
pub fn import(file: &Path, password: &str) -> Result<Vault> {
    let f = File::open(file)?;
    ensure!(f.metadata()?.len() <= MAX as u64 + 65536);
    let mut z = ZipArchive::new(f)?;
    ensure!(z.len() == 1);
    let entry = z.by_index(0)?;
    ensure!(entry.name() == ENTRY && entry.size() <= MAX as u64 + 1024);
    Ok(decode(&read_bounded(entry)?, BACKUP, password)?.0)
}
pub fn generate(name: String) -> Result<Credential> {
    let rsa = Rsa::generate(3072)?;
    let mut wire = Vec::new();
    fn field(out: &mut Vec<u8>, b: &[u8]) {
        out.extend_from_slice(&(b.len() as u32).to_be_bytes());
        out.extend_from_slice(b);
    }
    field(&mut wire, b"ssh-rsa");
    for number in [rsa.e(), rsa.n()] {
        let mut bytes = number.to_vec();
        if bytes[0] & 128 != 0 {
            bytes.insert(0, 0);
        }
        field(&mut wire, &bytes);
    }
    Ok(Credential {
        id: id(),
        name,
        kind: "PRIVATE_KEY".into(),
        secret: String::from_utf8(rsa.private_key_to_pem()?)?,
        public_key: format!("ssh-rsa {} vesper-vps", STANDARD.encode(wire)),
        passphrase: String::new(),
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    const PASS: &str = "test vault pass phrase";
    #[test]
    fn device_roundtrip() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let f = tmp.path().join("v");
        let (store, mut v) = Store::open(f.clone(), PASS, true)?;
        v.groups.push("test group".into());
        store.save(&v)?;
        assert!(Store::open(f.clone(), PASS, false).is_err());
        drop(store);
        assert!(!std::fs::read(&f)?.windows(10).any(|s| s == b"test group"));
        assert_eq!(Store::open(f.clone(), PASS, false)?.1.groups, v.groups);
        let mut data = std::fs::read(&f)?;
        data[50] ^= 64;
        std::fs::write(&f, &data)?;
        assert!(Store::open(f.clone(), PASS, false).is_err());
        assert_eq!(std::fs::read(&f)?, data);
        Ok(())
    }
    #[test]
    fn android_roundtrip() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let f = tmp.path().join("export.zip");
        let mut v = Vault::default();
        v.groups.push("تهران".into());
        v.pins.push(crate::domain::Pin {
            endpoint: "x:22".into(),
            key: "abc".into(),
            fingerprint: "def".into(),
        });
        export(&f, v, PASS)?;
        let v = import(&f, PASS)?;
        assert!(v.pins.is_empty());
        assert_eq!(v.groups, ["تهران"]);
        assert!(import(&f, "incorrect password").is_err());
        Ok(())
    }
    #[test]
    fn vault_password_toggle() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let f = tmp.path().join("v");
        let (mut store, mut v) = Store::open(f.clone(), PASS, true)?;
        assert!(password_required(&f));
        v.preferences.vault_password = false;
        store.rekey(&v, None)?;
        assert!(!password_required(&f));
        store.save(&v)?;
        drop(store);
        let (mut store, v) = Store::open_auto(f.clone())?;
        assert!(!v.preferences.vault_password);
        let mut v = v;
        v.preferences.vault_password = true;
        store.rekey(&v, Some("a brand new passphrase"))?;
        assert!(password_required(&f));
        drop(store);
        assert!(Store::open_auto(f.clone()).is_err());
        assert!(Store::open(f.clone(), PASS, false).is_err());
        assert!(Store::open(f, "a brand new passphrase", false).is_ok());
        Ok(())
    }
    #[test]
    fn verify_and_auto_open_recovery() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let f = tmp.path().join("v");
        let (mut store, v) = Store::open(f.clone(), PASS, true)?;
        assert!(verify_password(&f, PASS).is_ok());
        assert!(verify_password(&f, "wrong passphrase here").is_err());
        // Disable, then simulate a crash before the preference was saved:
        // the file still says vault_password=true but the device key opens it.
        store.rekey(&v, None)?;
        drop(store);
        let (store, v) = Store::open_auto(f.clone())?;
        assert!(v.preferences.vault_password);
        drop(store);
        Ok(())
    }
    #[test]
    fn bounded() {
        assert!(read_bounded(std::io::repeat(0)).is_err());
        assert!(decode(b"junk", DEVICE, PASS).is_err());
    }
}
