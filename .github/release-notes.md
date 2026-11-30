## 更新内容

### 新功能

- **支持番茄漫画**：漫画章节直接显示图片，不再出现一堆乱码；默认一格占满一屏，固定深色界面，可在 Aa 设置里调宽度（[c0a612a](https://github.com/MoYiC6/fanqie-desktop/commit/c0a612a)、[6cc4847](https://github.com/MoYiC6/fanqie-desktop/commit/6cc4847)、[3364a5f](https://github.com/MoYiC6/fanqie-desktop/commit/3364a5f)、[66862f0](https://github.com/MoYiC6/fanqie-desktop/commit/66862f0)、[d3457d8](https://github.com/MoYiC6/fanqie-desktop/commit/d3457d8)）
- **发现页换成 App 书城榜单**：推荐、完本、番茄、黑马、热搜、听书、巅峰，男频 / 女频高分和新上共 11 个榜，保留「分类」选项卡（[bf5bce8](https://github.com/MoYiC6/fanqie-desktop/commit/bf5bce8)）
- **阅读历史**：书架新增「历史」选项卡，列出番茄账号的阅读历史，包括只点开过、没加入书架的书（[c250f07](https://github.com/MoYiC6/fanqie-desktop/commit/c250f07)）
- **离线下载**：详情页一键下载整本书，断网也能打开详情页和阅读；书架新增「离线」选项卡（[5a03148](https://github.com/MoYiC6/fanqie-desktop/commit/5a03148)）
- **双击段落听书**：听书时双击任意段落，从该段开始播（#6，[a13deda](https://github.com/MoYiC6/fanqie-desktop/commit/a13deda)、[bfba6db](https://github.com/MoYiC6/fanqie-desktop/commit/bfba6db)、[af13f8e](https://github.com/MoYiC6/fanqie-desktop/commit/af13f8e)、[88a7209](https://github.com/MoYiC6/fanqie-desktop/commit/88a7209)、[4809bd0](https://github.com/MoYiC6/fanqie-desktop/commit/4809bd0)）
- **听书倍速**增加 2.5x 和 3x（[ea05c81](https://github.com/MoYiC6/fanqie-desktop/commit/ea05c81)）
- **阅读页顶栏**新增加入 / 移出书架和书籍详情按钮（[527a22f](https://github.com/MoYiC6/fanqie-desktop/commit/527a22f)）

### 体验优化

- 书籍详情与目录在页面间缓存，详情页和阅读页来回切不再重拉整本目录（[8e81f2b](https://github.com/MoYiC6/fanqie-desktop/commit/8e81f2b)）
- 搜索页保留上次的关键词和结果，点进书再返回不用重搜（[482e205](https://github.com/MoYiC6/fanqie-desktop/commit/482e205)）
- 书籍详情页加返回按钮和加载骨架，从正文返回时停在原来的位置（[7cfea61](https://github.com/MoYiC6/fanqie-desktop/commit/7cfea61)）

### 修复

- 翻页模式下听书不高亮正在读的段落、也不跟着翻页（[98eb6a2](https://github.com/MoYiC6/fanqie-desktop/commit/98eb6a2)）
- 切书时旧书目录晚到，会覆盖新书目录（[d7629ff](https://github.com/MoYiC6/fanqie-desktop/commit/d7629ff)）

## 致谢

感谢 [@Linmord](https://github.com/Linmord) 提交 #6，以及在 [Linmord/fanqie-desktop](https://github.com/Linmord/fanqie-desktop) 里的探索：本版的双击听书、App 榜单、阅读历史、离线下载界面、听书倍速、目录缓存、搜索结果保留、顶栏收藏和详情页优化，都源自或参考了这些工作。

## 下载

| 系统 | 文件 |
| --- | --- |
| macOS（Apple 芯片） | `*-mac-arm64.dmg` |
| macOS（Intel） | `*-mac-x64.dmg` |
| Windows | `*-win-x64.exe` |
| Linux | `*-linux-x86_64.AppImage` |

## 首次打开

安装包都没有做代码签名，首次打开需要手动放行：

- **macOS**：如果提示"无法验证开发者"，在「系统设置 → 隐私与安全性」里点"仍要打开"；如果提示"已损坏，无法打开"，在终端执行 `xattr -cr /Applications/番茄小说.app`。
- **Windows**：SmartScreen 拦截时，点"更多信息 → 仍要运行"。
- **Linux**：执行 `chmod +x fanqie-desktop-*.AppImage` 后运行。

## 免责声明

本项目是非官方第三方客户端，仅供学习与技术研究，严禁商用。使用前请阅读 [免责声明](https://github.com/MoYiC6/fanqie-desktop/blob/main/DISCLAIMER.md)。
