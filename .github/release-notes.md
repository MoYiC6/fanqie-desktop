## 更新内容

### 问题修复

- **长时间阅读后正文一直回退成网页试读**：连续读二十分钟左右，会提示"设备注册次数已达上限"，之后每章都只剩试读内容，只能重启应用。现在每次成功取到正文就会重新计数，不用再重启；阅读和后台预取同时换设备时也不会重复注册（[f730e4e](https://github.com/MoYiC6/fanqie-desktop/commit/f730e4e)，[#42](https://github.com/MoYiC6/fanqie-desktop/issues/42)）
- **macOS 上系统已信任的 HTTPS 证书仍报 UnknownIssuer**：公司网络或代理装了自己的根证书时，系统钥匙串里已经信任，应用里请求仍然失败。现在 macOS 版改用系统钥匙串里信任的根证书来校验（[c2cd9c3](https://github.com/MoYiC6/fanqie-desktop/commit/c2cd9c3)，[#41](https://github.com/MoYiC6/fanqie-desktop/pull/41)，感谢 @HenryKamg）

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
