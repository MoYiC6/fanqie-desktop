## 更新内容

### 问题修复

- **正文只显示开头一小段**：番茄停用了批量正文接口，App 接口取不到正文，每章都退回成网页版试读片段。现在改用单章接口，又能读到完整章节，翻章也更快了（[f26f412](https://github.com/MoYiC6/fanqie-desktop/commit/f26f412)）
- **残章提示**：万一 App 接口又取不到正文、只能显示网页版内容，章节末尾会提示内容可能不完整，可以点「重新获取」；预取下一章失败时也不再拿网页残章充数（[504ba5f](https://github.com/MoYiC6/fanqie-desktop/commit/504ba5f)）

### 新功能

- **运行日志**：「关于」里新增「打开日志」，反馈问题时把选中的 `app.log` 一起发过来，方便定位。日志不含设备号等敏感参数，最多占用约 2MB，自动轮转（[b80b264](https://github.com/MoYiC6/fanqie-desktop/commit/b80b264)）

> 1.2.1 及以后的版本会在应用内自动更新到这一版；1.2.0 及更早版本需要手动下载安装一次。

## 下载

| 系统 | 文件 |
| --- | --- |
| macOS（Apple 芯片） | `*-mac-arm64.dmg` |
| macOS（Intel） | `*-mac-x64.dmg` |
| Windows | `*-win-x64.exe` |
| Linux | `*-linux-x86_64.AppImage` |

## 首次打开

安装包没有用 Apple / 微软的开发者证书签名，首次打开需要手动放行：

- **macOS**：提示"无法验证开发者"时，在「系统设置 → 隐私与安全性」里点"仍要打开"。如果提示"已损坏，无法打开"，在终端执行 `xattr -cr /Applications/番茄小说.app`。
- **Windows**：SmartScreen 拦截时，点"更多信息 → 仍要运行"。
- **Linux**：执行 `chmod +x fanqie-desktop-*.AppImage` 后运行。

装好之后不用再手动下载新版：应用启动时会检查更新，确认后在后台下载安装，重启即生效（v1.2.1 起）。

## 免责声明

本项目是非官方第三方客户端，仅供学习与技术研究，严禁商用。使用前请阅读 [免责声明](https://github.com/MoYiC6/fanqie-desktop/blob/main/DISCLAIMER.md)。
