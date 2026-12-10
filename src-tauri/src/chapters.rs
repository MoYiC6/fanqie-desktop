//! 正文缓存：内存 + 磁盘。App 接口两次请求之间要隔 6 秒，所以没缓存的章节顺带把后面几章一起取回来。

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::watch;

use crate::appapi::{parse_chapter_xhtml, AppApi};
use crate::offline;
use crate::util::{chapter_cache_dir, str_of, R};

/// 一次请求顺带取后面几章（接口单次最多 30 章）
const PREFETCH: usize = 4;
/// 顺带预取的那几章没拿到时给等它的请求的错误，调用方据此单独重取
pub const PREFETCH_MISS: &str = "预取未拿到";
const MEM_SIZE: usize = 50;
/// 磁盘上最多留多少章，超出删最旧的
const DISK_SIZE: usize = 2000;

#[derive(Clone, Serialize, Deserialize)]
pub struct ChapterData {
    pub content: String,
    #[serde(rename = "paraIdx")]
    pub para_idx: Vec<i64>,
    /// 漫画章节按顺序的图片；小说为空，旧缓存里没有这个字段
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<ComicImage>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ComicImage {
    pub url: String,
    pub width: i64,
    pub height: i64,
}

/// 漫画章节的正文是一份图片清单 JSON：App 接口给 picInfos，网页给 skeleton（顺序）加 materials。
/// 两边的签名地址都指向加密过的图片，而且几天后过期；按 md5 取 novel-pic 原图是明文、不过期，缓存里存它
pub fn comic_images(text: &str) -> Option<Vec<ComicImage>> {
    if !text.trim_start().starts_with('{') {
        return None;
    }
    let v: Value = serde_json::from_str(text).ok()?;
    let image = |d: &Value| {
        let md5 = str_of(&d["md5"]);
        (!md5.is_empty()).then(|| ComicImage {
            url: format!("https://p3-novel.byteimg.com/origin/novel-pic/{md5}"),
            width: d["width"].as_i64().unwrap_or(0),
            height: d["height"].as_i64().unwrap_or(0),
        })
    };
    let list: Vec<ComicImage> = match v["picInfos"].as_array() {
        Some(a) => a.iter().filter_map(image).collect(),
        None => v["skeleton"]["data"]
            .as_array()?
            .iter()
            .filter_map(|s| image(&v["materials"][str_of(&s["elementInfo"])]["data"]))
            .collect(),
    };
    (!list.is_empty()).then_some(list)
}

type Outcome = Option<Result<ChapterData, String>>;

#[derive(Default)]
struct Cache {
    /// 章节 id → 所属书和全书章节 id 列表，打开目录时登记，预取靠它找后面的章
    books: HashMap<String, (String, Arc<Vec<String>>)>,
    mem: HashMap<String, ChapterData>,
    mem_order: VecDeque<String>,
    inflight: HashMap<String, watch::Receiver<Outcome>>,
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

/// 取正文的通道：阅读页和离线下载排一条队，接口的 6 秒间隔只认最后一次请求，两边同时发会挤在一起
static LANE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// 正在排队或正在取的阅读请求数；有它在，离线下载先让路
static READERS: AtomicUsize = AtomicUsize::new(0);

async fn reader_lane() -> tokio::sync::MutexGuard<'static, ()> {
    READERS.fetch_add(1, Ordering::SeqCst);
    let g = LANE.lock().await;
    READERS.fetch_sub(1, Ordering::SeqCst);
    g
}

fn with<T>(f: impl FnOnce(&mut Cache) -> T) -> T {
    f(CACHE.lock().unwrap().get_or_insert_with(Cache::default))
}

fn file(id: &str) -> PathBuf {
    chapter_cache_dir().join(format!("{id}.json"))
}

fn remember(c: &mut Cache, id: &str, data: ChapterData) {
    c.mem_order.retain(|k| k != id);
    c.mem_order.push_back(id.to_string());
    c.mem.insert(id.to_string(), data);
    while c.mem_order.len() > MEM_SIZE {
        if let Some(old) = c.mem_order.pop_front() {
            c.mem.remove(&old);
        }
    }
}

/// 只读磁盘缓存，不进内存（离线下载搬运用）
pub fn peek_cache(id: &str) -> Option<ChapterData> {
    serde_json::from_str(&std::fs::read_to_string(file(id)).ok()?).ok()
}

/// 内存 → 离线下载 → 磁盘缓存：下过的书断网也能读
fn read_cached(id: &str) -> Option<ChapterData> {
    if let Some(hit) = with(|c| c.mem.get(id).cloned()) {
        with(|c| remember(c, id, hit.clone()));
        return Some(hit);
    }
    let data = offline::read(id).or_else(|| peek_cache(id))?;
    with(|c| remember(c, id, data.clone()));
    Some(data)
}

fn write_cached(id: &str, data: &ChapterData) {
    with(|c| remember(c, id, data.clone()));
    let dir = chapter_cache_dir();
    if std::fs::create_dir_all(&dir).is_ok() {
        if let Ok(text) = serde_json::to_string(data) {
            if let Err(e) = std::fs::write(file(id), text) {
                crate::applog!("正文缓存写盘失败: {e}");
            }
        }
    }
}

fn to_data(text: &str) -> Option<ChapterData> {
    if let Some(images) = comic_images(text) {
        return Some(ChapterData { content: String::new(), para_idx: vec![], images });
    }
    let ch = parse_chapter_xhtml(text);
    if ch.paragraphs.is_empty() {
        None
    } else {
        Some(ChapterData { content: ch.paragraphs.join("\n"), para_idx: ch.para_idx, images: vec![] })
    }
}

/// 登记一本书的章节顺序
pub fn register_book(book_id: &str, chapter_ids: Vec<String>) {
    let ids = Arc::new(chapter_ids);
    with(|c| {
        for id in ids.iter() {
            c.books.insert(id.clone(), (book_id.to_string(), ids.clone()));
        }
    });
}

async fn wait(mut rx: watch::Receiver<Outcome>) -> R<ChapterData> {
    loop {
        if let Some(r) = rx.borrow_and_update().clone() {
            return r;
        }
        rx.changed().await.map_err(|_| "章节请求被中断".to_string())?;
    }
}

/// 取一章正文；没缓存时连同后面几章一次取回。
/// `background` 为真是预取（阅读页提前取下一章）：和离线下载一样给用户正在等的请求让路
pub async fn get_chapter(api: Arc<AppApi>, item_id: &str, background: bool) -> R<ChapterData> {
    let id = item_id.to_string();
    if let Some(hit) = read_cached(&id) {
        return Ok(hit);
    }

    // 登记 inflight 与决定批次放在同一把锁里，避免两个请求同时发出同一章
    let started = {
        let mut guard = CACHE.lock().unwrap();
        let c = guard.get_or_insert_with(Cache::default);
        if let Some(rx) = c.inflight.get(&id) {
            Err(rx.clone())
        } else {
        let mut batch = vec![id.clone()];
        let mut book_id = String::new();
        if let Some((bid, ids)) = c.books.get(&id).cloned() {
            book_id = bid;
            if let Some(i) = ids.iter().position(|x| *x == id) {
                for next in ids.iter().skip(i + 1).take(PREFETCH) {
                    if !c.mem.contains_key(next) && !c.inflight.contains_key(next) && !file(next).exists() && !offline::has(next) {
                        batch.push(next.clone());
                    }
                }
            }
        }
        let mut senders = vec![];
        let mut my_rx = None;
        for k in &batch {
            let (tx, rx) = watch::channel::<Outcome>(None);
            c.inflight.insert(k.clone(), rx.clone());
            if *k == id {
                my_rx = Some(rx);
            }
            senders.push((k.clone(), tx));
        }
        Ok((my_rx.unwrap(), batch, book_id, senders))
        }
    };
    let (rx, _batch, book_id, senders) = match started {
        Ok(s) => s,
        Err(rx) => return wait(rx).await,
    };

    tauri::async_runtime::spawn(async move {
        let lane = if background { background_lane(&api).await } else { reader_lane().await };
        // 当前章单独先取、取到就返回：一次连后面几章一起请求，服务端耗时随章数明显增长
        // （实测同一本书 1 章 1~7s，5 章 6~24s），用户会白等预取的那几章
        let mut senders = senders;
        let pos = senders.iter().position(|(k, _)| *k == id).expect("当前章必在批次里");
        let (_, current_tx) = senders.remove(pos);
        let started = Instant::now();
        let current: R<ChapterData> = match api.fetch_chapters(&[id.clone()], &book_id, 3).await {
            Ok(mut got) => match got.remove(&id).and_then(|x| to_data(&x)) {
                Some(data) => {
                    write_cached(&id, &data);
                    Ok(data)
                }
                None => Err("该章节未能获取正文".to_string()),
            },
            Err(e) => Err(e),
        };
        let kind = if background { "预取" } else { "阅读" };
        let secs = started.elapsed().as_secs_f32();
        match &current {
            Ok(d) => crate::applog!("正文 {id} {kind} App 成功 {} 字 {secs:.1}s", d.content.chars().count()),
            Err(e) => crate::applog!("正文 {id} {kind} App 失败 {secs:.1}s: {e}"),
        }
        with(|c| c.inflight.remove(&id));
        let _ = current_tx.send(Some(current.clone()));
        drop(lane);

        // 后面几章在后台取，和离线下载一样给阅读请求让路；拿不到（如未购买）不影响当前章
        let mut out: HashMap<String, ChapterData> = HashMap::new();
        if current.is_ok() && !senders.is_empty() {
            let rest: Vec<String> = senders.iter().map(|(k, _)| k.clone()).collect();
            match fetch_background(&api, &rest, &book_id).await {
                Ok(got) => {
                    for (k, data) in got {
                        write_cached(&k, &data);
                        out.insert(k, data);
                    }
                    if out.len() < rest.len() {
                        let missed: Vec<&String> = rest.iter().filter(|k| !out.contains_key(*k)).collect();
                        crate::applog!("顺带预取 {} 章，没拿到 {missed:?}", rest.len());
                    }
                }
                Err(e) => crate::applog!("顺带预取 {} 章失败: {e}", rest.len()),
            }
        }
        for (k, tx) in senders {
            let result = match (&current, out.get(&k)) {
                (_, Some(d)) => Ok(d.clone()),
                (Err(e), None) => Err(e.clone()),
                (Ok(_), None) => Err(PREFETCH_MISS.to_string()),
            };
            with(|c| c.inflight.remove(&k));
            let _ = tx.send(Some(result));
        }
    });

    wait(rx).await
}

/// 后台请求排队：阅读页有请求在排队就先让它。6 秒间隔在拿通道之前等完，
/// 免得占着通道干等，让这期间来的阅读请求白白排在后面
async fn background_lane(api: &AppApi) -> tokio::sync::MutexGuard<'static, ()> {
    loop {
        while READERS.load(Ordering::SeqCst) > 0 || !api.throttle_remaining().is_zero() {
            tokio::time::sleep(api.throttle_remaining().clamp(Duration::from_millis(50), Duration::from_millis(300))).await;
        }
        let g = LANE.lock().await;
        if READERS.load(Ordering::SeqCst) == 0 && api.throttle_remaining().is_zero() {
            return g;
        }
    }
}

/// 后台取一批（预取、离线下载）：阅读页有请求在排队就先让它，一批取完再看一眼，所以阅读最多等一批
pub async fn fetch_background(api: &AppApi, ids: &[String], book_id: &str) -> R<HashMap<String, ChapterData>> {
    let _lane = background_lane(api).await;
    // 只取一轮：拿不到的多半是没买的付费章，重试也是白等
    let got = api.fetch_chapters(ids, book_id, 1).await?;
    Ok(got.into_iter().filter_map(|(k, x)| to_data(&x).map(|d| (k, d))).collect())
}

/// 启动时取一次最近在读的那章：设备被作废的话当场恢复（只有正文接口会暴露作废，搜索、段评照常返回），
/// 不留到用户打开书时再等；设备正常则这章顺带进缓存。走后台优先级，用户先点开书就先让他
pub async fn warm_up(api: Arc<AppApi>, item_id: &str, book_id: &str) {
    match fetch_background(&api, &[item_id.to_string()], book_id).await {
        Ok(got) => got.iter().for_each(|(k, d)| write_cached(k, d)),
        Err(e) => crate::applog!("启动时取正文失败: {e}"),
    }
}

/// 启动时清理：超出上限就删最旧的。只扫 cache/chapters 这一层的文件，
/// 离线下载的正文在 data/offline/<书 id>/chapters/ 下，不在这里，所以永远不会被删
pub fn prune() {
    let Ok(rd) = std::fs::read_dir(chapter_cache_dir()) else { return };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = rd
        .filter_map(|e| e.ok())
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= DISK_SIZE {
        return;
    }
    files.sort_by_key(|(t, _)| *t);
    let excess = files.len() - DISK_SIZE;
    for (_, p) in files.into_iter().take(excess) {
        let _ = std::fs::remove_file(p);
    }
}
