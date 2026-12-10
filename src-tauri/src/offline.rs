//! 离线下载：整本书的正文存进 data/offline/<书 id>/，和正文缓存目录分开放，
//! 启动清理（chapters::prune）只扫 cache/chapters 那一层，删不到这里。
//!
//! 目录结构：meta.json（下载状态）、catalog.json（详情 + 目录，断网时顶替网页接口）、chapters/<章节 id>.json。

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::appapi::AppApi;
use crate::chapters::{self, ChapterData};
use crate::util::{data_dir, str_of, truthy, R};
use crate::webapi;

/// 一次取几章：服务端耗时随章数涨（实测 10 章偶尔超过 30 秒超时），
/// 阅读页的请求也要排在这一批后面，批次小一点两边都稳
const BATCH: usize = 5;
/// 接口连续出错几次就停下，标成出错让用户自己点继续
const MAX_ERRORS: u32 = 3;

const RUN: u8 = 0;
const PAUSE: u8 = 1;
const DELETE: u8 = 2;

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Meta {
    pub book_id: String,
    pub title: String,
    pub author: String,
    pub cover: String,
    /// downloading / paused / done / error
    pub state: String,
    pub total: usize,
    pub done: usize,
    /// 这一轮取不到正文的章数（多半是没买的付费章）
    pub failed: usize,
    pub error: String,
    pub updated_at: i64,
}

/// 正在跑的下载：书 id → 控制标记（继续 / 暂停 / 删除）
static RUNNING: Mutex<Option<HashMap<String, Arc<AtomicU8>>>> = Mutex::new(None);
/// 写盘和删目录互斥：删掉之后后台任务不能再把目录写回来
static FS: Mutex<()> = Mutex::new(());

fn running<T>(f: impl FnOnce(&mut HashMap<String, Arc<AtomicU8>>) -> T) -> T {
    f(RUNNING.lock().unwrap().get_or_insert_with(HashMap::new))
}

/// 任务收尾时摘掉自己；已被「删除后重新下载」换成新任务的不能误摘
fn untrack(book_id: &str, flag: &Arc<AtomicU8>) {
    running(|r| {
        if r.get(book_id).is_some_and(|x| Arc::ptr_eq(x, flag)) {
            r.remove(book_id);
        }
    });
}

fn root() -> PathBuf {
    data_dir().join("offline")
}

fn book_dir(book_id: &str) -> PathBuf {
    root().join(book_id)
}

fn chapter_file(book_id: &str, item_id: &str) -> PathBuf {
    book_dir(book_id).join("chapters").join(format!("{item_id}.json"))
}

fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

/// 书 id 拼进路径，只认数字，防止 ../ 之类跑出目录
fn valid_id(id: &str) -> R<()> {
    if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) { Ok(()) } else { Err(format!("书籍 id 不合法：{id}")) }
}

/// 写一个文件；这本书已被删除就不写
fn write_file(flag: &AtomicU8, path: PathBuf, text: &str) {
    let _g = FS.lock().unwrap();
    if flag.load(Ordering::SeqCst) == DELETE {
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&path, text) {
        crate::applog!("离线文件写盘失败 {}: {e}", path.display());
    }
}

fn read_json<T: for<'de> Deserialize<'de>>(path: PathBuf) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

fn load_meta(book_id: &str) -> Option<Meta> {
    read_json(book_dir(book_id).join("meta.json"))
}

fn save_meta(flag: &AtomicU8, m: &mut Meta) {
    m.updated_at = now_ms();
    if let Ok(text) = serde_json::to_string(m) {
        write_file(flag, book_dir(&m.book_id).join("meta.json"), &text);
    }
}

/// 给前端的状态：上次没下完就退出了的、点了暂停还在收尾的，都显示成暂停
fn view(m: &Meta) -> Value {
    let flag = running(|r| r.get(&m.book_id).map(|f| f.load(Ordering::SeqCst)));
    let state = if m.state == "downloading" && flag != Some(RUN) { "paused" } else { m.state.as_str() };
    let percent = if m.total == 0 { 0 } else { (m.done * 100 / m.total).min(100) };
    let mut v = serde_json::to_value(m).unwrap_or(Value::Null);
    v["state"] = json!(state);
    v["percent"] = json!(percent);
    v
}

// ---------------------------------------------------------------- 阅读页用
/// 已下载章节的文件；阅读页只给章节 id，挨个书目录找（离线的书不会很多）
fn find(item_id: &str) -> Option<PathBuf> {
    let name = format!("{item_id}.json");
    std::fs::read_dir(root()).ok()?.flatten().map(|e| e.path().join("chapters").join(&name)).find(|p| p.exists())
}

pub fn has(item_id: &str) -> bool {
    find(item_id).is_some()
}

/// 已下载的章节正文
pub fn read(item_id: &str) -> Option<ChapterData> {
    read_json(find(item_id)?)
}

/// 这本书下载时存下的目录，断网时顶替网页接口
pub fn catalog(book_id: &str) -> Option<Value> {
    let c: Value = read_json(book_dir(book_id).join("catalog.json"))?;
    c["chapters"].as_array().filter(|a| !a.is_empty())?;
    Some(c["chapters"].clone())
}

/// 这本书下载时存下的详情
pub fn detail(book_id: &str) -> Option<Value> {
    let c: Value = read_json(book_dir(book_id).join("catalog.json"))?;
    truthy(&c["detail"]).then(|| c["detail"].clone())
}

// ---------------------------------------------------------------- 命令
pub fn status(book_id: &str) -> Value {
    load_meta(book_id).map(|m| view(&m)).unwrap_or(Value::Null)
}

/// 所有下过的书，最近动过的在前
pub fn list() -> Value {
    let mut metas: Vec<Meta> = std::fs::read_dir(root())
        .map(|rd| rd.flatten().filter_map(|e| read_json(e.path().join("meta.json"))).collect())
        .unwrap_or_default();
    metas.sort_by_key(|m| std::cmp::Reverse(m.updated_at));
    Value::Array(metas.iter().map(view).collect())
}

pub fn pause(book_id: &str) -> Value {
    running(|r| {
        if let Some(f) = r.get(book_id) {
            let _ = f.compare_exchange(RUN, PAUSE, Ordering::SeqCst, Ordering::SeqCst);
        }
    });
    status(book_id)
}

pub fn delete(book_id: &str) -> R<()> {
    valid_id(book_id)?;
    if let Some(f) = running(|r| r.remove(book_id)) {
        f.store(DELETE, Ordering::SeqCst);
    }
    let _g = FS.lock().unwrap();
    match std::fs::remove_dir_all(book_dir(book_id)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("删除离线文件失败：{e}")),
        _ => Ok(()),
    }
}

/// 开始或继续下载：已存下的章节跳过，后台慢慢取，立刻返回当前状态
pub async fn start(api: Arc<AppApi>, book_id: &str) -> R<Value> {
    start_with(api, book_id, usize::MAX).await
}

/// limit 只给联网测试用：只下前几章
async fn start_with(api: Arc<AppApi>, book_id: &str, limit: usize) -> R<Value> {
    valid_id(book_id)?;
    // 先占位：重复点、或暂停后任务还没收尾又点继续，都沿用同一个任务
    let flag = Arc::new(AtomicU8::new(RUN));
    let existing = running(|r| match r.get(book_id) {
        Some(f) => {
            let _ = f.compare_exchange(PAUSE, RUN, Ordering::SeqCst, Ordering::SeqCst);
            true
        }
        None => {
            r.insert(book_id.to_string(), flag.clone());
            false
        }
    });
    if existing {
        return Ok(status(book_id));
    }
    // 目录和详情先联网取最新（连载会更新），取不到就用上次存的
    let (detail, list) = (webapi::get_book_detail(book_id).await, webapi::get_chapters(book_id).await);
    let (detail, list) = match list.as_array().filter(|a| !a.is_empty()) {
        Some(_) => {
            let detail = if truthy(&detail) { detail } else { self::detail(book_id).unwrap_or(Value::Null) };
            (detail, list)
        }
        None => match catalog(book_id) {
            Some(c) => (self::detail(book_id).unwrap_or(Value::Null), c),
            None => {
                untrack(book_id, &flag);
                return Err("取不到目录，检查网络后重试".into());
            }
        },
    };
    let ids: Vec<String> = list.as_array().map(|a| a.iter().map(|c| str_of(&c["id"])).filter(|s| !s.is_empty()).take(limit).collect()).unwrap_or_default();
    write_file(&flag, book_dir(book_id).join("catalog.json"), &json!({ "detail": detail, "chapters": list }).to_string());

    let mut m = load_meta(book_id).unwrap_or_default();
    m.book_id = book_id.to_string();
    for (k, field) in [("title", &mut m.title), ("author", &mut m.author), ("cover", &mut m.cover)] {
        if truthy(&detail[k]) {
            *field = str_of(&detail[k]);
        }
    }
    m.state = "downloading".into();
    m.total = ids.len();
    m.done = ids.iter().filter(|id| chapter_file(book_id, id).exists()).count();
    m.failed = 0;
    m.error.clear();
    save_meta(&flag, &mut m);
    if flag.load(Ordering::SeqCst) == DELETE {
        return Ok(Value::Null);
    }
    let out = view(&m);
    tauri::async_runtime::spawn(run(api, m, ids, flag));
    Ok(out)
}

/// 后台下载循环：每批之间看一眼控制标记
async fn run(api: Arc<AppApi>, mut m: Meta, ids: Vec<String>, flag: Arc<AtomicU8>) {
    let book_id = m.book_id.clone();
    let save = |flag: &AtomicU8, id: &str, data: &ChapterData| {
        if let Ok(text) = serde_json::to_string(data) {
            write_file(flag, chapter_file(&book_id, id), &text);
        }
    };

    // 阅读时缓存过的章节直接搬过来，省得再排队请求
    let mut pending = vec![];
    for id in ids.iter().filter(|id| !chapter_file(&book_id, id).exists()) {
        match chapters::peek_cache(id) {
            Some(data) => {
                save(&flag, id, &data);
                m.done += 1;
            }
            None => pending.push(id.clone()),
        }
    }
    save_meta(&flag, &mut m);

    // 返回 true 表示该停了；停的判断和摘掉任务在同一把锁里，避免和「继续」抢
    let should_stop = |flag: &Arc<AtomicU8>| {
        running(|r| {
            let f = flag.load(Ordering::SeqCst);
            if f != RUN && r.get(&book_id).is_some_and(|x| Arc::ptr_eq(x, flag)) {
                r.remove(&book_id);
            }
            f != RUN
        })
    };

    let mut errors = 0;
    let mut i = 0;
    while i < pending.len() {
        if should_stop(&flag) {
            if flag.load(Ordering::SeqCst) == PAUSE {
                m.state = "paused".into();
                save_meta(&flag, &mut m);
            }
            return;
        }
        let batch = &pending[i..(i + BATCH).min(pending.len())];
        match chapters::fetch_background(&api, batch, &book_id).await {
            Ok(got) => {
                errors = 0;
                for id in batch {
                    match got.get(id) {
                        Some(data) => {
                            save(&flag, id, data);
                            m.done += 1;
                        }
                        None => m.failed += 1,
                    }
                }
                i += batch.len();
                save_meta(&flag, &mut m);
            }
            Err(e) => {
                errors += 1;
                crate::applog!("离线下载 {book_id} 出错（第 {errors} 次）: {e}");
                if errors >= MAX_ERRORS {
                    m.state = "error".into();
                    m.error = e;
                    save_meta(&flag, &mut m);
                    untrack(&book_id, &flag);
                    return;
                }
                tokio::time::sleep(std::time::Duration::from_secs(10)).await;
            }
        }
    }
    m.state = "done".into();
    save_meta(&flag, &mut m);
    untrack(&book_id, &flag);
}

#[cfg(test)]
mod live {
    use super::*;
    use crate::util;
    use std::time::{Duration, Instant};

    async fn wait_until(book_id: &str, secs: u64, cond: impl Fn(&Value) -> bool) -> Value {
        let t = Instant::now();
        loop {
            let st = status(book_id);
            if cond(&st) {
                return st;
            }
            assert!(t.elapsed() < Duration::from_secs(secs), "等待超时，当前状态：{st}");
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    /// 联网冒烟：cargo test --lib live_离线下载 -- --ignored --nocapture
    #[test]
    #[ignore]
    fn live_离线下载() {
        let dir = std::env::temp_dir().join(format!("fanqie-offline-{}", std::process::id()));
        util::init_root(dir.clone());
        // 沿用已注册的设备，免得测试再去注册
        if let Some(home) = std::env::var_os("HOME") {
            let dev = std::path::Path::new(&home).join("Library/Application Support/com.fanqie.desktop/data/device.json");
            if dev.exists() {
                std::fs::create_dir_all(dir.join("data")).unwrap();
                std::fs::copy(dev, dir.join("data/device.json")).unwrap();
            }
        }
        tauri::async_runtime::block_on(async {
            let api = Arc::new(AppApi::new());
            let r = api.search_books("三体").await.expect("搜索");
            let book_id = str_of(&r["books"][0]["id"]);
            let all = webapi::get_chapters(&book_id).await;
            let all: Vec<String> = all.as_array().unwrap().iter().map(|c| str_of(&c["id"])).collect();
            println!("书 {book_id}《{}》共 {} 章，只下前 40 章", r["books"][0]["title"], all.len());

            let t = Instant::now();
            let st = start_with(api.clone(), &book_id, 40).await.expect("开始下载");
            assert_eq!(st["state"], "downloading");
            assert_eq!(st["total"], 40);
            // 下到第一批后暂停（在途的那批取完才停），再续传
            let st = wait_until(&book_id, 180, |s| s["done"].as_u64().unwrap_or(0) >= 10).await;
            println!("{:?} 已下 {} 章，暂停", t.elapsed(), st["done"]);
            assert_eq!(pause(&book_id)["state"], "paused");
            let st = wait_until(&book_id, 120, |_| running(|r| !r.contains_key(&book_id))).await;
            let paused_done = st["done"].as_u64().unwrap();
            assert_eq!(st["state"], "paused");
            assert_eq!(load_meta(&book_id).unwrap().state, "paused", "暂停要落盘，重启后也是暂停");

            let st = start_with(api.clone(), &book_id, 40).await.expect("续传");
            assert_eq!(st["done"].as_u64().unwrap(), paused_done, "续传应接着已存的章节数");
            // 下载进行中，阅读页取一章没下的：应插队，不用等整本下完
            let t2 = Instant::now();
            let r = chapters::get_chapter(api.clone(), &all[40], false).await;
            println!("下载中阅读请求耗时 {:?}，取到正文：{}", t2.elapsed(), r.is_ok());
            let st = wait_until(&book_id, 240, |s| s["state"] == "done").await;
            println!("{:?} 下完：{st}", t.elapsed());
            let files = std::fs::read_dir(book_dir(&book_id).join("chapters")).unwrap().count() as u64;
            assert_eq!(files, st["done"].as_u64().unwrap());
            assert_eq!(st["done"].as_u64().unwrap() + st["failed"].as_u64().unwrap(), 40);
            assert_eq!(list().as_array().unwrap().len(), 1);
            assert!(catalog(&book_id).is_some() && detail(&book_id).is_some());

            // 断网读取：离线文件直接读，阅读入口命中离线不发请求（6 秒间隔都不用等）
            let ch = read(&all[3]).expect("离线正文");
            assert!(!ch.content.is_empty());
            let t3 = Instant::now();
            let got = chapters::get_chapter(api.clone(), &all[3], false).await.expect("阅读入口");
            assert_eq!(got.content, ch.content);
            assert!(t3.elapsed() < Duration::from_millis(200), "应直接命中离线文件");
            println!("离线读第 4 章 {} 字，耗时 {:?}", ch.content.chars().count(), t3.elapsed());

            // 正文缓存清理不碰离线目录
            chapters::prune();
            assert!(chapter_file(&book_id, &all[3]).exists());

            delete(&book_id).unwrap();
            assert!(!book_dir(&book_id).exists());
            assert_eq!(status(&book_id), Value::Null);
        });
        let _ = std::fs::remove_dir_all(dir);
    }
}
