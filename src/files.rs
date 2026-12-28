use crate::ssh::{Stop, stopped};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use ssh2::{OpenFlags, OpenType, RenameFlags, Sftp};
use std::{
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Instant,
};
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub path: String,
    pub dir: bool,
    pub regular: bool,
    pub size: u64,
    pub modified: u64,
}
#[derive(Clone, Default, Serialize)]
pub struct Listing {
    pub path: String,
    pub items: Vec<Item>,
}
pub enum Op {
    List,
    Create(String),
    Delete(Item),
    Move(Item, String),
    Copy(Item, String),
    Upload(Vec<PathBuf>),
    Download(Item, PathBuf),
}
#[derive(Clone, Default, Serialize)]
pub struct Progress {
    pub name: String,
    pub done: u64,
    pub size: u64,
    pub speed: u64,
    pub queued: usize,
}
pub fn child(dir: &str, name: &str) -> Result<String> {
    ensure!(
        !name.trim().is_empty()
            && !matches!(name, "." | "..")
            && !name.contains(['/', '\\'])
            && !name.chars().any(char::is_control)
    );
    Ok(format!("{}/{}", dir.trim_end_matches('/'), name))
}
fn check(s: &str) -> Result<()> {
    ensure!(
        s.starts_with('/')
            && s.len() <= 4096
            && !s.contains('\\')
            && !s.chars().any(char::is_control)
    );
    for part in s[1..].split('/') {
        ensure!(!matches!(part, "" | "." | ".."));
    }
    Ok(())
}
fn list(fs: &Sftp, path: &str) -> Result<Listing> {
    let path = fs
        .realpath(Path::new(path))?
        .into_os_string()
        .into_string()
        .map_err(|_| anyhow::anyhow!("path"))?;
    let mut items = Vec::new();
    let mut dir = fs.opendir(Path::new(&path))?;
    loop {
        let (name, s) = match dir.readdir() {
            Ok(e) => e,
            Err(e) if e.code() == ssh2::ErrorCode::Session(-16) => break,
            Err(e) => return Err(e.into()),
        };
        let Some(name) = name.to_str() else { continue };
        let Ok(full) = child(&path, name) else {
            continue;
        };
        ensure!(items.len() < 50_000);
        items.push(Item {
            name: name.into(),
            path: full,
            dir: s.is_dir(),
            regular: s.is_file(),
            size: s.size.unwrap_or(0),
            modified: s.mtime.unwrap_or(0),
        });
    }
    items.sort_by_cached_key(|i| (!i.dir, i.name.to_lowercase()));
    Ok(Listing { path, items })
}
struct Transfer<'a> {
    stop: &'a Stop,
    report: &'a dyn Fn(Progress),
    queued: usize,
}
impl Transfer<'_> {
    fn pump(&self, mut src: impl Read, mut dst: impl Write, size: u64, name: &str) -> Result<()> {
        let mut buf = [0; 65536];
        let mut done = 0;
        let start = Instant::now();
        let mut last = start;
        loop {
            ensure!(!stopped(self.stop));
            let n = src.read(&mut buf)?;
            if n == 0 {
                break;
            }
            dst.write_all(&buf[..n])?;
            done += n as u64;
            if last.elapsed().as_millis() > 120 || done >= size {
                (self.report)(Progress {
                    name: name.into(),
                    done,
                    size,
                    speed: (done as f64 / start.elapsed().as_secs_f64().max(0.001)) as u64,
                    queued: self.queued,
                });
                last = Instant::now();
            }
        }
        ensure!(done == size && !stopped(self.stop));
        dst.flush()?;
        Ok(())
    }
    fn send(&self, fs: &Sftp, src: impl Read, size: u64, path: &str) -> Result<()> {
        check(path)?;
        ensure!(!stopped(self.stop));
        let dest = Path::new(path);
        let mut file = fs.open_mode(
            dest,
            OpenFlags::WRITE | OpenFlags::CREATE | OpenFlags::EXCLUSIVE,
            0o600,
            OpenType::File,
        )?;
        let result = self
            .pump(src, &mut file, size, path)
            .and_then(|_| Ok(file.close()?));
        if result.is_err() {
            drop(file);
            let _ = fs.unlink(dest);
        }
        result
    }
}
pub fn perform(
    fs: &Sftp,
    dir: &str,
    op: Op,
    stop: &Stop,
    report: impl Fn(Progress),
) -> Result<Listing> {
    let mut t = Transfer {
        stop,
        report: &report,
        queued: 0,
    };
    ensure!(!stopped(stop));
    match op {
        Op::List => {}
        Op::Create(name) => fs.mkdir(Path::new(&child(dir, &name)?), 0o700)?,
        Op::Delete(i) => {
            check(&i.path)?;
            if i.dir {
                fs.rmdir(Path::new(&i.path))?
            } else {
                fs.unlink(Path::new(&i.path))?
            }
        }
        Op::Move(i, dest) => {
            check(&i.path)?;
            check(&dest)?;
            fs.rename(
                Path::new(&i.path),
                Path::new(&dest),
                Some(RenameFlags::empty()),
            )?;
        }
        Op::Copy(i, dest) => {
            ensure!(i.regular);
            let src = fs.open(Path::new(&i.path))?;
            t.send(fs, src, i.size, &dest)?;
        }
        Op::Upload(paths) => {
            for (n, path) in paths.iter().enumerate() {
                let name = path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .ok_or_else(|| anyhow::anyhow!("name"))?;
                let src = std::fs::File::open(path)?;
                let meta = src.metadata()?;
                ensure!(meta.is_file());
                t.queued = paths.len() - n - 1;
                t.send(fs, src, meta.len(), &child(dir, name)?)?;
            }
        }
        Op::Download(i, path) => {
            ensure!(i.regular);
            let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
            let src = fs.open(Path::new(&i.path))?;
            t.pump(src, tmp.as_file_mut(), i.size, &i.name)?;
            tmp.as_file().sync_all()?;
            tmp.persist(path)?;
        }
    }
    list(fs, dir)
}
pub fn history(fs: &Sftp) -> Vec<String> {
    let mut result = Vec::new();
    for path in [
        ".bash_history",
        ".zsh_history",
        ".local/share/fish/fish_history",
    ] {
        let Ok(mut f) = fs.open(Path::new(path)) else {
            continue;
        };
        let size = f.stat().ok().and_then(|s| s.size).unwrap_or(0);
        if size > 65536 && f.seek(SeekFrom::Start(size - 65536)).is_err() {
            continue;
        }
        let mut s = String::new();
        if f.take(65536).read_to_string(&mut s).is_err() {
            continue;
        }
        for raw in s.lines().skip(usize::from(size > 65536)) {
            let cmd = if path.ends_with("fish_history") {
                let Some(c) = raw.strip_prefix("- cmd: ") else {
                    continue;
                };
                c
            } else if raw.starts_with(": ") {
                raw.split_once(';').map(|x| x.1).unwrap_or("")
            } else {
                raw
            };
            let lower = cmd.to_lowercase();
            if !(3..=256).contains(&cmd.len())
                || cmd.chars().any(char::is_control)
                || cmd.starts_with([' ', '#', '-'])
                || cmd.ends_with('\\')
                || cmd.split_whitespace().any(|w| w.len() > 35)
                || [
                    "pass", "secret", "token", "key", "auth", "bearer", "=", " -p", "://", "login",
                ]
                .iter()
                .any(|s| lower.contains(s))
            {
                continue;
            }
            result.push(cmd.to_owned());
        }
    }
    result.reverse();
    result.truncate(400);
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_names() {
        for s in ["../bad", "..", "", r"x\y", "x/y", "\0"] {
            assert!(child("/tmp", s).is_err());
        }
        assert_eq!(child("/", "a b").unwrap(), "/a b");
        assert!(check("/path/../no").is_err());
    }
}
