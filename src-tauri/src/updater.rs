//! 启动时检查更新：读 GitHub Release 上的 latest.json（发版流程生成），有新版本就询问，
//! 确认后在后台下载、校验签名并安装，装好再问要不要重启。Windows 安装器会自己退出应用。
//! 更新包用 Tauri 的更新密钥签名（公钥在 tauri.conf.json），和系统代码签名无关；安装包仍没有代码签名。

use tauri::AppHandle;
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

const RELEASES: &str = "https://github.com/MoYiC6/fanqie-desktop/releases/latest";

async fn ask(app: &AppHandle, title: String, message: String, ok: &str, cancel: &str) -> bool {
    let (tx, rx) = tokio::sync::oneshot::channel();
    app.dialog()
        .message(message)
        .title(title)
        .buttons(MessageDialogButtons::OkCancelCustom(ok.into(), cancel.into()))
        .show(move |ok| {
            let _ = tx.send(ok);
        });
    rx.await.unwrap_or(false)
}

pub fn check(app: AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    tauri::async_runtime::spawn(async move {
        // 没网、清单还没发布（老版本没有 latest.json）都静默跳过，下次启动再查
        let Ok(updater) = app.updater() else { return };
        let Ok(Some(update)) = updater.check().await else { return };
        let version = update.version.clone();
        let current = update.current_version.clone();
        if !ask(
            &app,
            format!("发现新版本 v{version}"),
            format!("当前版本 v{current}。更新会在后台下载并安装，装好后提示重启。"),
            "立即更新",
            "稍后",
        )
        .await
        {
            return;
        }
        match update.download_and_install(|_, _| {}, || {}).await {
            Ok(()) => {
                if ask(&app, "更新已安装".into(), format!("v{version} 已装好，重启应用后生效。"), "立即重启", "稍后").await {
                    app.restart();
                }
            }
            Err(e) => {
                if ask(&app, "自动更新失败".into(), format!("{e}\n\n可以去 GitHub 手动下载新版安装包。"), "去下载", "关闭").await {
                    let _ = app.opener().open_url(RELEASES, None::<&str>);
                }
            }
        }
    });
}
