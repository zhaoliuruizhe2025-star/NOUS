# NOUS

[English](README.md)

NOUS 是一款本地优先的桌面应用，帮助你从自己的真实经历出发，逐渐形成可以查看、纠正和删除的自我理解。

**当前为实验性 Beta。** NOUS 先保存你的原话，再按需连接相关经历，提出可供你检查的理解。模型提出的内容不会自行变成长期 Self Model。NOUS 不是诊断或治疗工具。

## 平台与使用范围

| 平台 | 当前状态 |
| --- | --- |
| Windows x64 | Owner 正在使用内部 beta.4；NOUS Beta 候选的内部版本为 `0.1.0-beta.5`。RTX 5080 16 GB 上曾验证 CUDA 49/49 层加载。候选安装包通过了 CI 无交互首装与重装检查；安装后的交互操作和 beta.4 升级仍待隔离验证。 |
| macOS Apple Silicon | 当前有 Ad-hoc 签名的 arm64 私有测试 DMG。Owner 已在 M4 Pro 24 GB 上验收修复后的原生链路：Gemma Metal 49/49、自动恢复、真实语义请求与验证，以及过去／现在的正确归属。Candidate 的接受／拒绝尚未实测。DMG 尚无 Apple Developer ID 签名和公证。 |

**NOUS Core 无需大型模型**，可以在本机记录、查看、修订和删除内容。可选的“本地理解”只会在你同意后下载固定版本的 Gemma 模型和对应平台的 llama.cpp 运行程序；安装包不包含这些文件。该实验性模型只处理当前来源中明确表达的内容，不负责自动决定长期 Self Model。现有首次正式资格评估结论仍是 `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`。上述两台设备的验证不能推及其他显卡或性能。参见[本地模型文件与许可](docs/LOCAL_AI_ASSETS.md)。

当前代码没有开发者账户、云端同步或远程读取本地经历的服务；经历只发往用户设备上的模型进程，不会随模型文件下载发送给托管方。语义理解仍可能出错。更小的语言模型与 Embedding 检索只是后续研发方向，**不是本 Beta 已有功能**。

## 在 Windows 上安装 NOUS Beta

获得公开发布批准后，从 [NOUS 官方 GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases) 下载 `NOUS-Beta-Windows-x64-Setup.exe`，核对该 Release 的 SHA256，再运行安装程序。从桌面或开始菜单打开 NOUS Beta，即可先使用无需模型的 Core。若想启用本地理解，进入 **Settings／设置 → 本地理解 → 设置本地理解**，查看设备检查和下载大小后自行确认；也可以跳过。模型与运行程序校验通过后才会启用。数据保留与升级说明见 [Windows 安装指南](WINDOWS_BETA.md)。这里的链接不表示候选版本已经公开发布。

## macOS 首次启动与安全提示 / macOS First Launch

**这是当前未经 Apple 公证的 NOUS Beta 的临时安装说明。** DMG 使用 Ad-hoc 签名，没有 Apple Developer ID 签名，也不代表 Apple 已认证 NOUS。这些步骤不能替代未来的正式签名与公证。

1. **核对来源和文件。** 公开发布获得批准后，仅从 [NOUS 官方 GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases) 获取 `NOUS-Beta-macOS-arm64.dmg`，确认仓库所有者，并将所下载文件的完整 SHA256 与同一 Release 公布的校验值逐字比较。可在“终端”运行 `shasum -a 256 ~/Downloads/NOUS-Beta-macOS-arm64.dmg` 计算哈希；该命令只读取文件。来源或校验值无法确认时，不要打开。
2. **安装。** 打开 DMG，把 **NOUS Beta** 拖入“应用程序”（Applications），然后正常尝试打开复制后的 App。
3. **仅当提示“Apple 无法检查 App 是不是包含恶意软件”或“无法验证 App 开发者”时：** 在已确认来源和 SHA256、且你自行决定继续的前提下，按照 Apple 的步骤打开 **“系统设置”→“隐私与安全性”→“仍要打开”**，再于弹出的提示中确认 **“打开”**。你也可以选择等待未来获得 Developer ID 签名和公证的版本。
4. **若提示“App 已损坏”、会损坏电脑或签名/资源完整性错误：立即停止。** 这与开发者身份无法验证不是一回事，可能意味着包损坏、被改动或存在其他安全问题。重新核对 SHA256，必要时从官方来源重新下载并报告问题；不要使用“仍要打开”强行绕过。

[Apple 官方说明与不含个人内容的真实 macOS 界面截图](https://support.apple.com/zh-cn/102445)展示了警告与“仍要打开”所在页面；它们是 Apple 的示例，并非 NOUS 安装截图。这里同时提供完整文字步骤。不要关闭 Gatekeeper 或 SIP，不要清除 quarantine 属性，也不要运行终端绕过命令。更多信息见 [macOS 安装指南](MAC_BUILD_HANDOFF.md)。

## 开发与发布状态

从源码构建需要 Node.js、npm、Rust 和 [Tauri 2 对应平台的开发依赖](https://v2.tauri.app/start/prerequisites/)；安装已打包的应用不需要这些工具。可在仓库根目录运行 `npm ci` 和 `npm run tauri:dev`。Windows 的 `Start-NOUS-FirstRun-Preview.bat` 可用隔离数据库体验首次入场、四题、初始画像、Home 与 Living Self，不读取已安装 Beta 的经历。

NOUS Beta 面向用户的名称保持不变，`0.1.0-beta.5` 是用于安装升级的内部版本。当前[发布清单](BETA_RELEASE_MANIFEST.json)区分已安装的内部版本和候选包；CI 构建、私有 Mac 测试都不等于公开发布。没有自动更新，也不会随应用捆绑模型。参见 [Windows 指南](WINDOWS_BETA.md)、[macOS 安装指南](MAC_BUILD_HANDOFF.md)及[发布审核清单](RELEASE_CHECKLIST.md)。

## 数据、贡献和许可

安装版将本地数据库 `nous.db` 放在 `com.nous.beta` 对应的应用配置目录；开发版使用单独的 `com.nous.desktop` 标识。卸载应用不会自动删除用户数据库。导出与备份由用户管理。详情见[隐私说明](PRIVACY.md)。贡献代码前请阅读[贡献指南](CONTRIBUTING.md)；安全问题请按[安全政策](SECURITY.md)私下报告。

NOUS 采用 [Apache License 2.0](LICENSE)。
