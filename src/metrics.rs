//! Parsed read-only Linux server sample, mirroring the Android Vesper metrics model.
//! Negative measurements indicate unavailable data and render as an em dash.
use anyhow::{Result, ensure};
use std::collections::HashMap;

#[derive(Clone, Default, PartialEq)]
pub struct Metrics {
    pub os: String,
    pub arch: String,
    pub kernel: String,
    pub model: String,
    pub vendor: String,
    pub cache: String,
    pub tasks: String,
    pub logical: i64,
    pub cores: i64,
    pub uptime_seconds: i64,
    pub mhz: f64,
    pub cpu: f64,
    pub io_wait: f64,
    pub steal: f64,
    pub load: [f64; 3],
    pub memory_total: f64,
    pub memory_available: f64,
    pub memory_used: f64,
    pub swap_total: f64,
    pub swap_used: f64,
    pub disk_total: f64,
    pub disk_used: f64,
    pub disk_available: f64,
    pub received: f64,
    pub sent: f64,
    pub receive_rate: f64,
    pub send_rate: f64,
}

fn number(text: &str) -> f64 {
    // Same strict decimal shape as Android: no signs, exponents or infinities.
    let valid = !text.is_empty()
        && text.len() <= 30
        && text
            .split_once('.')
            .map(|(a, b)| {
                !a.is_empty()
                    && a.len() <= 20
                    && !b.is_empty()
                    && b.len() <= 9
                    && a.bytes().all(|c| c.is_ascii_digit())
                    && b.bytes().all(|c| c.is_ascii_digit())
            })
            .unwrap_or_else(|| text.len() <= 20 && text.bytes().all(|c| c.is_ascii_digit()));
    if valid {
        text.parse().unwrap_or(-1.0)
    } else {
        -1.0
    }
}

fn cpu_sample(before: &str, after: &str) -> [f64; 3] {
    let a: Vec<&str> = before.split_whitespace().collect();
    let b: Vec<&str> = after.split_whitespace().collect();
    if a.len() < 4 || a.len() != b.len() {
        return [-1.0; 3];
    }
    // Linux includes guest and guest_nice in user/nice; only sum the first eight counters.
    let mut delta = [0.0; 8];
    let mut sum = 0.0;
    for i in 0..a.len().min(8) {
        let (first, last) = (number(a[i]), number(b[i]));
        if first < 0.0 || last < first {
            return [-1.0; 3];
        }
        delta[i] = last - first;
        sum += delta[i];
    }
    if sum == 0.0 {
        return [-1.0; 3];
    }
    let busy = delta[0] + delta[1] + delta[2] + delta[5] + delta[6];
    [
        100.0 * busy / sum,
        if a.len() > 4 {
            100.0 * delta[4] / sum
        } else {
            -1.0
        },
        if a.len() > 7 {
            100.0 * delta[7] / sum
        } else {
            -1.0
        },
    ]
}

impl Metrics {
    /// Parse only tagged fields. A truncated probe must never replace a valid reading.
    pub fn parse(output: &str) -> Result<Metrics> {
        ensure!(output.len() <= 32768, "Oversized metrics");
        let mut f: HashMap<&str, &str> = HashMap::new();
        for line in output.lines().map(|l| l.trim_end_matches('\r')) {
            let Some(split) = line.find('=') else {
                continue;
            };
            if split == 0 || split > 24 || line.len() > 256 {
                continue;
            }
            let content = line[split + 1..].trim();
            if content.chars().any(|c| c.is_control()) {
                continue;
            }
            f.insert(&line[..split], content);
        }
        ensure!(f.get("vesper_end") == Some(&"1"), "Incomplete metrics");
        let value = |k: &str| f.get(k).copied().unwrap_or("");
        let metric = |k: &str| number(value(k));
        let kib = |k: &str| {
            let n = metric(k);
            if n < 0.0 { -1.0 } else { n * 1024.0 }
        };
        let used = |total: f64, free: f64| {
            if total >= free && free >= 0.0 {
                total - free
            } else {
                -1.0
            }
        };
        let rate = |a: f64, b: f64, seconds: f64| {
            if seconds > 0.0 && b >= a && a >= 0.0 {
                (b - a) / seconds
            } else {
                -1.0
            }
        };
        let pretty = if value("PRETTY_NAME").is_empty() {
            format!("{} {}", value("NAME"), value("VERSION_ID"))
                .trim()
                .to_string()
        } else {
            value("PRETTY_NAME").to_string()
        };
        let cpu = cpu_sample(value("first"), value("last"));
        let load: Vec<&str> = value("load").split_whitespace().collect();
        let memory_total = kib("MemTotal");
        let mut available = kib("MemAvailable");
        if available < 0.0 && kib("MemFree") >= 0.0 && kib("Buffers") >= 0.0 && kib("Cached") >= 0.0
        {
            available = kib("MemFree") + kib("Buffers") + kib("Cached");
        }
        if available > memory_total {
            available = -1.0;
        }
        let (begin, end) = (metric("first_time"), metric("last_time"));
        let seconds = if begin < 0.0 || end < 0.0 {
            -1.0
        } else {
            end - begin
        };
        let tasks = value("tasks");
        let m = Metrics {
            os: if pretty.is_empty() {
                value("os").into()
            } else {
                pretty
            },
            arch: value("arch").into(),
            kernel: value("kernel").into(),
            model: if value("model").is_empty() {
                value("hardware").into()
            } else {
                value("model").into()
            },
            vendor: value("vendor").into(),
            cache: value("cache").into(),
            tasks: if tasks.split_once('/').is_some_and(|(a, b)| {
                !a.is_empty()
                    && !b.is_empty()
                    && a.bytes().all(|c| c.is_ascii_digit())
                    && b.bytes().all(|c| c.is_ascii_digit())
            }) {
                tasks.into()
            } else {
                String::new()
            },
            logical: {
                let online = metric("online");
                (if online > 0.0 {
                    online
                } else {
                    metric("threads")
                }) as i64
            },
            cores: metric("cores") as i64,
            uptime_seconds: (if end >= 0.0 { end } else { begin }) as i64,
            mhz: metric("mhz"),
            cpu: cpu[0],
            io_wait: cpu[1],
            steal: cpu[2],
            load: if load.len() == 3 {
                [number(load[0]), number(load[1]), number(load[2])]
            } else {
                [-1.0; 3]
            },
            memory_total,
            memory_available: available,
            memory_used: used(memory_total, available),
            swap_total: kib("SwapTotal"),
            swap_used: used(kib("SwapTotal"), kib("SwapFree")),
            disk_total: kib("diskTotal"),
            disk_used: kib("diskUsed"),
            disk_available: kib("diskAvailable"),
            received: metric("last_rx"),
            sent: metric("last_tx"),
            receive_rate: rate(metric("first_rx"), metric("last_rx"), seconds),
            send_rate: rate(metric("first_tx"), metric("last_tx"), seconds),
        };
        ensure!(
            !(m.os.is_empty()
                && m.kernel.is_empty()
                && m.memory_total <= 0.0
                && m.cpu < 0.0
                && m.disk_total <= 0.0),
            "No metrics available"
        );
        Ok(m)
    }
}

pub fn percent(value: f64) -> String {
    if value < 0.0 {
        "—".into()
    } else {
        format!("{value:.1}%")
    }
}
pub fn fraction(used: f64, total: f64) -> f64 {
    if used < 0.0 || total <= 0.0 || used > total {
        -1.0
    } else {
        used * 100.0 / total
    }
}
pub fn bytes(value: f64) -> String {
    if value < 0.0 {
        return "—".into();
    }
    let units = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    let (mut n, mut i) = (value, 0);
    while n >= 1024.0 && i < units.len() - 1 {
        n /= 1024.0;
        i += 1;
    }
    if i == 0 || n >= 100.0 {
        format!("{n:.0} {}", units[i])
    } else {
        format!("{n:.1} {}", units[i])
    }
}
pub fn rate(value: f64) -> String {
    if value < 0.0 {
        "—".into()
    } else {
        format!("{}/s", bytes(value))
    }
}
pub fn capacity(used: f64, total: f64) -> String {
    if total < 0.0 {
        "—".into()
    } else {
        format!("{} / {}", bytes(used), bytes(total))
    }
}
pub fn uptime(seconds: i64, day: &str) -> String {
    if seconds < 0 {
        return "—".into();
    }
    let (days, rest) = (seconds / 86400, seconds % 86400);
    let clock = format!(
        "{:02}:{:02}:{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    );
    if days == 0 {
        clock
    } else {
        format!("{days} {day}  {clock}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &str = "first=100 0 100 800 0 0 0 0\nfirst_time=1000\nfirst_rx=1000\nfirst_tx=2000\n\
PRETTY_NAME=Debian GNU/Linux 13\nID=debian\nos=Linux\nkernel=6.12\narch=x86_64\nonline=4\n\
model=Test CPU\nvendor=TestVendor\nmhz=2400\ncache=8192 KB\nthreads=4\ncores=2\n\
MemTotal=1000000\nMemAvailable=250000\nSwapTotal=100000\nSwapFree=40000\n\
diskTotal=2000000\ndiskUsed=500000\ndiskAvailable=1500000\nload=0.10 0.20 0.30\ntasks=1/200\n\
last=200 0 200 1500 100 0 0 0\nlast_time=1001\nlast_rx=3000\nlast_tx=6000\nvesper_end=1\n";
    #[test]
    fn parses_android_sample() {
        let m = Metrics::parse(SAMPLE).unwrap();
        assert_eq!(m.os, "Debian GNU/Linux 13");
        assert_eq!(m.logical, 4);
        assert_eq!(m.cores, 2);
        assert!((m.cpu - 20.0).abs() < 0.001);
        assert!((m.io_wait - 10.0).abs() < 0.001);
        assert_eq!(m.load, [0.1, 0.2, 0.3]);
        assert_eq!(m.memory_used, 750000.0 * 1024.0);
        assert_eq!(m.receive_rate, 2000.0);
        assert_eq!(m.uptime_seconds, 1001);
    }
    #[test]
    fn rejects_truncated_and_junk() {
        assert!(Metrics::parse("os=Linux\n").is_err());
        assert!(Metrics::parse("vesper_end=1\n").is_err());
        assert_eq!(number("1e5"), -1.0);
        // CRLF output (Windows checkout / remote shell) parses identically.
        assert!(Metrics::parse(&SAMPLE.replace('\n', "\r\n")).is_ok());
        assert_eq!(bytes(1536.0), "1.5 KiB");
        assert_eq!(uptime(90061, "d"), "1 d  01:01:01");
    }
}
