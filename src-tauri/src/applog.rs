//! 运行日志：打包后的 App 没有终端，stderr 无处可看，同时写一份到 <数据根目录>/logs/app.log，
//! 用户反馈问题时从「关于」里打开日志文件夹发过来。超过 1MB 轮转成 app.old.log，只留一份旧的。

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use regex::Regex;

const MAX_SIZE: u64 = 1024 * 1024;

pub fn dir() -> PathBuf {
    crate::util::data_dir()
        .parent()
        .map(|p| p.join("logs"))
        .unwrap_or_else(|| PathBuf::from("logs"))
}

/// 网址的查询串里有设备 id、install id、签名参数，reqwest 的报错会把整个网址带出来，写盘前去掉
fn redact(msg: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"(https?://[^\s?#)"']+)\?[^\s)"']*"#).unwrap());
    re.replace_all(msg, "$1?…").into_owned()
}

pub fn write(msg: &str) {
    static LOCK: Mutex<()> = Mutex::new(());
    let line = format!(
        "{} {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f"),
        redact(msg)
    );
    eprint!("{line}");

    let _g = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let dir = dir();
    let path = dir.join("app.log");
    if std::fs::metadata(&path)
        .map(|m| m.len() > MAX_SIZE)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&path, dir.join("app.old.log"));
    }
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = f.write_all(line.as_bytes());
    }
}

/// 用法同 eprintln!：同时写 stderr 和日志文件
#[macro_export]
macro_rules! applog {
    ($($t:tt)*) => { $crate::applog::write(&format!($($t)*)) };
}

#[cfg(test)]
mod tests {
    use super::redact;

    #[test]
    fn redact_strips_query() {
        let s = "error sending request for url (https://api5-normal-sinfonlineb.fqnovel.com/reader/batch_full/v?item_ids=1&device_id=123&iid=456)";
        assert_eq!(redact(s), "error sending request for url (https://api5-normal-sinfonlineb.fqnovel.com/reader/batch_full/v?…)");
        assert_eq!(redact("章节接口返回 HTTP 403"), "章节接口返回 HTTP 403");
    }
}
