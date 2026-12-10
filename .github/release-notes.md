## 更新内容

### 新功能

- **更多阅读主题**：新增羊皮纸、护眼绿、雾蓝、墨黑四种阅读主题，在阅读页「Aa」面板里切换；墨黑是纯黑底，适合关灯阅读和 OLED 屏（[bf55c24](https://github.com/MoYiC6/fanqie-desktop/commit/bf55c24)，[#11](https://github.com/MoYiC6/fanqie-desktop/issues/11)）
- **老板键可修改或关闭**：侧栏新增设置入口，可以录制新的组合键或关掉老板键；新组合键被占用注册不上时自动退回原来的键（[5897fbe](https://github.com/MoYiC6/fanqie-desktop/commit/5897fbe)）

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
