# NOUS beta

[English](README.md)

NOUS 是一款本地优先的桌面应用，帮助你从自己的真实经历出发，逐渐形成可以查看、纠正和删除的自我理解。

**实验性开源 Beta。** 你可以自然记录经历、感受、想法、观点和信念。NOUS 先保存原话和来源，再在有依据时连接相关经历，提出可查看、拒绝、纠正的理解；长期 Self Model 的更新需要独立授权。它不是普通 AI 聊天工具，也不提供心理诊断或治疗。

## 下载

| 平台 | 安装文件 | SHA256 |
| --- | --- | --- |
| Windows x64 | [NOUS-Beta-Windows-x64-Setup.exe](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-Windows-x64-Setup.exe) | `3D2DF985F4A39D77BCCA14543EA5277CA7149DE60A0C7C8B32FD193E109933EA` |
| Apple Silicon macOS — **实验性、未经 Apple 公证** | [NOUS-Beta-macOS-arm64.dmg](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/NOUS-Beta-macOS-arm64.dmg) | `B704A0EDDF58362B8FF5135FB244F4A1B9B1F00BC44EBB38F3FB294487E604D4` |

打开前请用 [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v0.1.0-beta.5/SHA256SUMS.txt) 核对下载文件。安装包不含 Gemma 权重或 llama.cpp 运行文件。

## 产品画面

![隔离 Windows 原生验证中的 NOUS 欢迎页，使用合成数据](docs/images/native-welcome-synthetic.jpg)

![同一次隔离原生验证中的 Living Self 与有来源的初始观察](docs/images/native-living-self-synthetic.jpg)

这是内部 beta.4 使用合成回答取得的真实原生应用截图，不含 Owner 私人经历。发布版 beta.5 保留这些视觉页面；之后的修改集中在设置、安全与语义处理。

## 平台与使用范围

| 平台 | 当前状态 |
| --- | --- |
| Windows x64 | 实验性安装包，内部版本 `0.1.0-beta.5`。RTX 5080 16 GB 上验证 CUDA 49/49；安装包通过独立 CI 的无交互首装与重装检查。安装后交互、一键 Gemma 与 beta.4 升级仍未完整验证。安装包尚未签名。 |
| macOS Apple Silicon | **实验性版本，未经 Apple 公证。** Owner 在 M4 Pro 24 GB 上验收 Gemma Metal 49/49、自动恢复、真实语义链路与正确的过去／现在归属。Candidate 接受／拒绝尚未实测。DMG 使用 Ad-hoc 签名，没有 Developer ID 签名或公证。 |

**NOUS Core 无需大型模型**，可以在本机记录、查看、修订和删除内容。可选的“本地理解”只会在你同意后下载固定版本的 Gemma 模型和对应平台的 llama.cpp 运行程序；安装包不包含这些文件。该实验性模型只处理当前来源中明确表达的内容，不负责自动决定长期 Self Model。现有首次正式资格评估结论仍是 `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`。上述两台设备的验证不能推及其他显卡或性能。参见[本地模型文件与许可](docs/LOCAL_AI_ASSETS.md)。

当前代码没有开发者账户、云端同步或远程读取本地经历的服务；原话只发往用户设备上的模型进程，不会随模型文件下载发送给托管方。只有用户同意设置时才会访问外部文件托管服务。主动导出、分享或在反馈中提供数据是另一种由用户决定的行为，详见[隐私说明](PRIVACY.md)。语义理解仍可能出错。

## 在 Windows 上安装 NOUS Beta

下载上方 Windows 安装包并核对 SHA256，再运行安装程序。从桌面或开始菜单打开 NOUS beta，即可先使用无需模型的 Core。若想启用本地理解，进入 **Settings／设置 → 本地理解 → 设置本地理解**，查看设备检查和下载大小后自行确认；也可以跳过。Gemma GGUF 约 7 GB，还需要为运行文件和安全下载留出空间；以应用内设备检查为准。模型与运行程序校验通过后才会启用。数据保留与升级说明见 [Windows 安装指南](WINDOWS_BETA.md)。未签名安装包可能遇到 Windows 安全提示，不要全局关闭系统保护。

## macOS 首次启动与安全提示 / macOS First Launch

**这是当前未经 Apple 公证的 NOUS Beta 的临时安装说明。** DMG 使用 Ad-hoc 签名，没有 Apple Developer ID 签名，也不代表 Apple 已认证 NOUS。这些步骤不能替代未来的正式签名与公证。

1. **核对来源和文件。** 仅从 [NOUS 官方 GitHub Release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v0.1.0-beta.5) 获取 `NOUS-Beta-macOS-arm64.dmg`，确认仓库所有者，并将所下载文件的完整 SHA256 与同一 Release 公布的校验值逐字比较。可在“终端”运行 `shasum -a 256 ~/Downloads/NOUS-Beta-macOS-arm64.dmg` 计算哈希；该命令只读取文件。来源或校验值无法确认时，不要打开。
2. **安装。** 打开 DMG，把 **NOUS Beta** 拖入“应用程序”（Applications），然后正常尝试打开复制后的 App。
3. **仅当提示“Apple 无法检查 App 是不是包含恶意软件”或“无法验证 App 开发者”时：** 在已确认来源和 SHA256、且你自行决定继续的前提下，按照 Apple 的步骤打开 **“系统设置”→“隐私与安全性”→“仍要打开”**，再于弹出的提示中确认 **“打开”**。你也可以选择等待未来获得 Developer ID 签名和公证的版本。
4. **若提示“App 已损坏”、会损坏电脑或签名/资源完整性错误：立即停止。** 这与开发者身份无法验证不是一回事，可能意味着包损坏、被改动或存在其他安全问题。重新核对 SHA256，必要时从官方来源重新下载并报告问题；不要使用“仍要打开”强行绕过。

[Apple 官方说明与不含个人内容的真实 macOS 界面截图](https://support.apple.com/zh-cn/102445)展示了警告与“仍要打开”所在页面；它们是 Apple 的示例，并非 NOUS 安装截图。这里同时提供完整文字步骤。不要关闭 Gatekeeper 或 SIP，不要清除 quarantine 属性，也不要运行终端绕过命令。更多信息见 [macOS 安装指南](MAC_BUILD_HANDOFF.md)。

## 开发与发布状态

从源码构建需要 Node.js、npm、Rust 和 [Tauri 2 对应平台的开发依赖](https://v2.tauri.app/start/prerequisites/)；安装已打包的应用不需要这些工具。可在仓库根目录运行 `npm ci` 和 `npm run tauri:dev`。Windows 的 `Start-NOUS-FirstRun-Preview.bat` 可用隔离数据库体验首次入场、四题、初始画像、Home 与 Living Self，不读取已安装 Beta 的经历。

`0.1.0-beta.5` 是用于安装升级的内部版本，不是产品名称。当前[发布清单](BETA_RELEASE_MANIFEST.json)记录准确的构建提交和文件哈希；没有自动更新，也不会随应用捆绑模型。参见 [Windows 指南](WINDOWS_BETA.md)、[macOS 安装指南](MAC_BUILD_HANDOFF.md)及[发布说明](RELEASE_NOTES.md)。

## 如何形成理解

经历 → 可选的有限语义识别 → 本地历史检索 → Evidence → Reasoning → 待确认理解 → 用户审核 → 经授权的长期 Self Model 修订。任何环节都可能合理地停下，不要求每段记录都有问题、Candidate 或长期更新。Gemma 4 12B IT QAT Q4_0 只处理当前记录中明确表达的内容，不能自行决定长期 Self Model；现有历史资格评估仍为 `LIMITED_SEMANTIC_PROVIDER_NOT_QUALIFIED`。

## Lighter Local Understanding — 正在研发

Gemma 12B 对显存、统一内存和存储空间的要求较高。后续研发方向包括 Qwen 等更小的本地语言模型、参数高效微调、Small Language Model + Embedding 历史检索，以及降低资源需求。**这些都不是当前 NOUS beta 已提供的功能**，也没有承诺发布时间或尚未验证的性能。

## 数据、贡献和许可

安装版将本地数据库 `nous.db` 放在 `com.nous.beta` 对应的应用配置目录；开发版使用单独的 `com.nous.desktop` 标识。卸载应用不会自动删除用户数据库。导出与备份由用户管理。语义识别可能出错，Mac 本轮未覆盖 Candidate 接受／拒绝，Windows 安装版交互与 beta.4 升级也尚未完整验收。详情见[隐私说明](PRIVACY.md)。贡献代码前请阅读[贡献指南](CONTRIBUTING.md)；安全问题请按[安全政策](SECURITY.md)私下报告。

NOUS 采用 [Apache License 2.0](LICENSE)。
