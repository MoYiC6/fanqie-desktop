## 更新内容

### 新功能

- **应用内自动更新**：启动时检查新版本，确认后在后台下载、校验签名并安装，装好后提示重启，不用再去 GitHub 手动下载（[7db843d](https://github.com/MoYiC6/fanqie-desktop/commit/7db843d)、[a16fcb4](https://github.com/MoYiC6/fanqie-desktop/commit/a16fcb4)）

### 体验优化

- **macOS 安装包改用 ad-hoc 签名**：下载后不再提示“已损坏，无法打开”，首次打开在「隐私与安全性」里点“仍要打开”即可（[a6cc05b](https://github.com/MoYiC6/fanqie-desktop/commit/a6cc05b)）

> 从 1.2.0 及更早版本升级，需要手动下载安装这一次；装上 1.2.1 之后，后续版本都会在应用内自动更新。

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
