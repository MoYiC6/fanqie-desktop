//! 用户导入的阅读字体：文件复制到 data/fonts/，清单存在 data/fonts.json：[{ id, name, file }]

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::util::{data_dir, str_of, R};

static LOCK: Mutex<()> = Mutex::new(());

/// 网页 FontFace 认得的格式；ttc 是字体集合，浏览器不支持
pub const EXTS: [&str; 4] = ["ttf", "otf", "woff", "woff2"];

fn dir() -> PathBuf {
    data_dir().join("fonts")
}

fn index_path() -> PathBuf {
    data_dir().join("fonts.json")
}

fn read_index() -> Vec<Value> {
    std::fs::read_to_string(index_path())
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Value>>(&t).ok())
        .unwrap_or_default()
}

fn write_index(list: &[Value]) -> R<()> {
    let text = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    std::fs::write(index_path(), text).map_err(|e| format!("保存字体清单失败：{e}"))
}

/// 返回给前端的只有 id 和名字，文件名是内部细节
fn public(item: &Value) -> Value {
    json!({ "id": item["id"], "name": item["name"] })
}

pub fn list() -> Value {
    let _g = LOCK.lock().unwrap();
    Value::Array(read_index().iter().map(public).collect())
}

/// 把选中的字体文件复制进来，返回新字体 { id, name }
pub fn import(src: &Path) -> R<Value> {
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !EXTS.contains(&ext.as_str()) {
        return Err("只支持 ttf、otf、woff、woff2 格式的字体".into());
    }
    let name = src
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("自定义字体")
        .to_string();
    let _g = LOCK.lock().unwrap();
    let id = format!("{:x}", chrono::Utc::now().timestamp_millis());
    let file = format!("{id}.{ext}");
    std::fs::create_dir_all(dir()).map_err(|e| e.to_string())?;
    std::fs::copy(src, dir().join(&file)).map_err(|e| format!("复制字体失败：{e}"))?;
    let item = json!({ "id": id, "name": name, "file": file });
    let mut all = read_index();
    all.push(item.clone());
    write_index(&all)?;
    Ok(public(&item))
}

/// 字体文件原始字节，按 id 从清单里找文件，不拼接前端传来的路径
pub fn data(id: &str) -> R<Vec<u8>> {
    let _g = LOCK.lock().unwrap();
    let item = read_index()
        .into_iter()
        .find(|f| str_of(&f["id"]) == id)
        .ok_or("字体不存在")?;
    std::fs::read(dir().join(str_of(&item["file"]))).map_err(|e| format!("读取字体失败：{e}"))
}

pub fn remove(id: &str) -> R<Value> {
    let _g = LOCK.lock().unwrap();
    let (gone, kept): (Vec<Value>, Vec<Value>) = read_index()
        .into_iter()
        .partition(|f| str_of(&f["id"]) == id);
    for f in &gone {
        let _ = std::fs::remove_file(dir().join(str_of(&f["file"])));
    }
    write_index(&kept)?;
    Ok(Value::Array(kept.iter().map(public).collect()))
}
