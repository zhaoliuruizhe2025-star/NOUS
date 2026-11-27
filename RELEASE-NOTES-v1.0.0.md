# NOUS 1.0.0

**Understand yourself, over time.**

NOUS gives you a private place on your computer to record what happened, return to your own words, and reconsider how you understand an experience. Over time, you can follow the evidence behind an interpretation and decide what belongs in your Self Model.

[简体中文](#zh-cn)

## What you can do

- **Capture** a thought or an experience in your own words. NOUS saves the original before trying to understand it.
- **Explore Living Space, Mind Mirror, and Time Lens.** Follow a connection back to its source. Look at a reflection alongside the evidence or revisit earlier entries by month.
- **Keep a Self Model you can revise.** Accept, correct, decline, or defer a proposed reading. You separately authorize anything you choose to keep long term.
- **Use NOUS in English or Simplified Chinese.** Care can pause analysis and offer brief support. You can back up or restore your data locally.
- **Enable local understanding when you want it.** The optional experimental model and runtime download after consent. Recording and reviewing existing material are available with the model off.

Version 1.0.0 also corrects the wording of Living Space counts, lets active Care guidance follow the interface language while keeping original entries intact, and handles a known database upgrade path from public Beta.5.

## Download and install

Choose the installer for your platform under **Assets** and compare its SHA-256 with **SHA256SUMS.txt**. GitHub's **Source code (zip)** is for browsing the project. [GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases) · [NOUS home and user guides](https://github.com/zhaoliuruizhe2025-star/NOUS#readme)

### Windows x64

Download **NOUS-1.0.0-Windows-x64-Setup.exe** under **Assets**, then run the verified setup. Windows may show an unknown-publisher or SmartScreen notice.

### macOS ARM64 · Apple silicon

Download **NOUS-1.0.0-macOS-arm64.dmg** under **Assets**. **First launch requires manual approval for NOUS.** This release has no Developer ID signature or Apple notarization.

1. Verify and open the DMG. In Finder, drag the app named **NOUS Beta** to **Applications**.
2. Open that copy from **Applications** once. If macOS blocks it because it cannot verify the developer, close the alert.
3. Open **Apple menu → System Settings → Privacy & Security**. Scroll to **Security** and choose **Open Anyway** for NOUS. Confirm and authenticate if prompted. Keep Gatekeeper and SIP enabled. Stop if macOS reports a damaged app or malware. [Apple's instructions](https://support.apple.com/en-us/102445)

**Upgrading from Beta.** Make a database backup in your current NOUS version and close the app before installing. Install in the same OS account and check your records on first launch. If you see an upgrade error or missing records, stop and keep the original data and backup. A prior Windows trial verified the public Beta.5 upgrade with synthetic data.

## Known limitations and feedback

**macOS draft verification.** The ARM64 CI DMG passed packaging and signing checks. This exact download still needs one native install and first-launch check.

The Windows installer and bundled app are unsigned. Windows may show a SmartScreen warning. The Mac release has no Developer ID signature or Apple notarization. macOS may require an **Open Anyway** exception for this app after you verify the file. Leave system protections enabled.

The frozen Windows installer passed one isolated CI install and launch, with the NOUS window, WebView2, local database initialization, and normal exit observed. Some interactive behavior tested on earlier packages still lacks verification on the final EXE. Local understanding can make mistakes or provide no interpretation. NOUS is for personal reflection and provides no medical diagnosis, psychotherapy, or emergency monitoring.

For a problem or suggestion, include your NOUS version, OS version, and a synthetic example. [GitHub Issues](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)

---

<a name="zh-cn"></a>

## 简体中文

**一个不断理解你的私人认知空间。**

NOUS 在你的电脑上留出一个地方，让你记下经历，重读自己的原话，再看看对这件事的理解有没有变化。沿着一条解释回到它的依据，你可以决定哪些理解值得长期保留。

### 这个版本可以做什么

- **记录。** 用自己的话写下想法或经历。NOUS 先保存原话，再按需尝试理解。
- **回看生活空间、心镜和时间视角。** 沿着联系查看原始记录，把反思和依据放在一起看，也可以按月浏览以前的记录。
- **维护可以修订的自我模型。** 认可、更正、拒绝或暂缓一条解释。长期保留需要你另行授权。
- **使用英文或简体中文。** 关怀可以暂停分析并提供简短支持。你的资料可以在本机备份和还原。
- **按需要启用本地理解。** 可选的实验性模型与运行文件在你同意后下载。模型关闭时仍可记录和查看已有内容。

1.0.0 还修正了生活空间的计数文案，使当前关怀提示随界面语言切换并保留用户原话，并修复了公开 Beta.5 的一种已知数据库升级问题。

### 下载与安装

在 **Assets** 中选择对应平台的安装包，对照 **SHA256SUMS.txt** 核对。GitHub 自动生成的 **Source code (zip)** 用于查看项目文件。[发布页](https://github.com/zhaoliuruizhe2025-star/NOUS/releases) · [产品首页和用户指南](https://github.com/zhaoliuruizhe2025-star/NOUS#readme)

#### Windows x64

在 **Assets** 下载 **NOUS-1.0.0-Windows-x64-Setup.exe**，核对后运行。Windows 可能提示未知发布者或 SmartScreen。

#### macOS ARM64 · Apple 芯片

在 **Assets** 下载 **NOUS-1.0.0-macOS-arm64.dmg**。**首次启动需要为 NOUS 手动授权。** 本版本没有 Developer ID 签名，也未经过 Apple 公证。

1. 核对并打开 DMG，将访达里名为 **NOUS Beta** 的应用拖入「应用程序」。
2. 从「应用程序」尝试打开一次。若 macOS 因无法验证开发者而阻止，请关闭提示。
3. 打开「苹果菜单 → 系统设置 → 隐私与安全性」，向下滚动到「安全性」，对 NOUS 点「仍要打开」。按提示确认，必要时验证身份。保持 Gatekeeper 和 SIP 开启。系统提示应用已损坏或含恶意软件时，请停止。[Apple 官方说明](https://support.apple.com/zh-cn/102445)

**从 Beta 升级。** 先在当前 NOUS 版本创建数据库备份，再退出应用。用同一系统账户安装新版，第一次打开时检查旧记录是否还在。遇到升级错误或记录缺失，请停止操作，保留原数据和备份。此前的 Windows 试验已使用合成资料验证公开 Beta.5 升级。

### 已知限制与反馈

**macOS 草稿验证。** CI 生成的 ARM64 DMG 已通过打包和签名检查。这一下载构件仍需一次实机安装及首次启动检查。

Windows 安装包和内置应用未签名，可能触发 SmartScreen 提示。Mac 版本没有 Developer ID 签名或 Apple 公证，核对文件后可能需要为这个应用选择「仍要打开」。请保持系统安全保护开启。

冻结的 Windows 安装包已通过一次隔离 CI 安装启动检查，观测到 NOUS 窗口、WebView2、本地数据库初始化和正常退出。此前只在较早安装包上测试的部分交互行为仍缺最终包实测。本地理解可能出错，也可能不给出解释。NOUS 用于个人回顾与反思，不提供医疗诊断、心理治疗或紧急监护。

反馈问题或建议时，请注明 NOUS 版本、系统版本，并用合成示例描述。[GitHub Issues](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
