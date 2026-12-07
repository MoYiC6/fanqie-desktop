## 更新内容

### 新功能

- **书架分组**：分组栏按组筛选，右键书籍移到分组，右键分组重命名或删除（[6a2be52](https://github.com/MoYiC6/fanqie-desktop/commit/6a2be52)）
- **导入字体**：阅读设置里可以导入本地字体，阅读页和摸鱼窗口都能用，也能随时切换、删除（[5ef5b23](https://github.com/MoYiC6/fanqie-desktop/commit/5ef5b23)、[7b19ad2](https://github.com/MoYiC6/fanqie-desktop/commit/7b19ad2)、[4ef2a76](https://github.com/MoYiC6/fanqie-desktop/commit/4ef2a76)）

### 体验优化

- **打开没缓存的书更快**：设备失效时立即重新注册，不再先白等 15 秒；启动时在后台先验一遍设备，顺带把最近在读的一章取进缓存（[5c34b8e](https://github.com/MoYiC6/fanqie-desktop/commit/5c34b8e)、[88f2309](https://github.com/MoYiC6/fanqie-desktop/commit/88f2309)）
- **跳章、换书不再被预取卡住**：预取下一章改为给正在等的请求让路，开书后马上跳章从约 30 秒降到 10 秒左右（[6541cf8](https://github.com/MoYiC6/fanqie-desktop/commit/6541cf8)、[9e1c3f0](https://github.com/MoYiC6/fanqie-desktop/commit/9e1c3f0)）

> 1.2.1 会在应用内自动更新到这一版；1.2.0 及更早版本需要手动下载安装一次。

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
