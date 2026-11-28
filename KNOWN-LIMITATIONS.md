# NOUS 1.0.0 known limitations

[简体中文](#zh-cn) · [NOUS home](README.md)

## Installation and platform coverage

- **Windows x64.** The installer and bundled application are unsigned and have no Authenticode timestamp. Windows can display an unknown-publisher or SmartScreen warning. The frozen final EXE was checked against the build output and inspected for version and contents. A single isolated CI check of those exact bytes passed current-user installation and launch. It observed the main window, WebView2, creation of the local database, and normal exit. Final installed checks for Space counts, bilingual Care, backup and restore, CUDA inference, and network behavior also remain open. Earlier packages provide partial evidence. [Windows installation guide](INSTALL-Windows.md)
- **Apple silicon.** The published CI DMG passed ARM64 packaging and ad-hoc signing checks. Native installation and first launch of this exact DMG remain unverified. On-device acceptance covered an earlier DMG with a different SHA-256. This release has no Developer ID signature or Apple notarization. First launch requires a per-app exception after you verify the download. The shared app bundle configuration declares macOS 12.0. The oldest macOS release exercised with the final DMG is unconfirmed here. [macOS installation guide](INSTALL-macOS.md)
- **Other platforms.** The release packages are Windows x64 and macOS ARM64. Intel Mac, Windows ARM64, and Linux are outside the distributed builds. Windows 10 is outside the Windows 11 acceptance baseline.

## Model and interpretation

- The optional Gemma 4 12B IT QAT Q4_0 model and the matching llama.cpp b11146 runtime are downloaded separately. Stock setup targets NVIDIA CUDA on Windows and Apple silicon Metal on macOS. Other models, AMD or Intel GPU backends, and CPU-only inference are outside this path.
- Setup requires at least 15,000 MiB total and 8,000 MiB available NVIDIA VRAM on Windows, or at least 24 GB unified memory and macOS 13.3 or later for the Metal runtime. Earlier native runs used an RTX 5080 and a 24 GB M4 Pro. These observations establish neither broader device compatibility nor a throughput guarantee. Check the setup screen for driver, memory, and storage readiness.
- Local understanding is experimental. It can misread context, miss a link, or leave an entry without a proposed interpretation. The Space layout reflects what is available from your records and reviews. Use the indicated status and supporting records to understand a connection. You decide whether to accept, correct, decline, or authorize a proposal.
- NOUS is for personal reflection only. Its scope excludes medical-device functions, psychotherapy, professional psychological diagnosis, and emergency monitoring. Care can offer brief support and pause analysis.

## Local data and upgrades

- Core recording and review are designed to work locally after installation. Source review and prior loopback probes show the intended local inference path. They cover only part of runtime network behavior. Final Windows observation covering NOUS, WebView2, and the model process remains incomplete. Installation, optional asset downloads, external links, and OS security checks can involve the network.
- Backup and export files may include private text and have no extra encryption from NOUS. Keep the files somewhere you control. Restoration replaces active data after confirmation. Deleting from the active database leaves separately saved copies under your control.
- A previous Windows trial installer successfully upgraded synthetic public Beta.5 data using the compatibility code included in 1.0.0. That trial has a different installer hash. Back up before upgrading and preserve both the original data and the backup if the new version shows a compatibility error. [Safe upgrade steps](QUICKSTART.md#upgrade-safely)

Please share a synthetic example, NOUS version, OS version, and the exact error when reporting a problem. [GitHub Issues](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)

<a name="zh-cn"></a>

## 简体中文

### 安装与平台覆盖

- **Windows x64。** 安装包及内置应用未签名，也没有 Authenticode 时间戳。Windows 可能提示未知发布者或 SmartScreen 警告。冻结的最终 EXE 已核对构建输出、版本及内容，这个文件已在隔离 CI 中通过一次当前用户安装启动检查，观测到主窗口、WebView2、本地数据库初始化以及正常退出。空间计数、双语关怀、备份还原、CUDA 推理和联网行为也缺最终安装版回执。此前的安装包有部分验收证据。[Windows 安装指南](INSTALL-Windows.md#zh-cn)
- **Apple 芯片。** 发布的 CI DMG 已通过 ARM64 打包和临时签名检查。该文件的实机安装及首次启动尚未验证。已有实机验收对应另一个 SHA-256 不同的 DMG。发布版本没有 Developer ID 签名，也未经过 Apple 公证。核对下载后，首次启动需要为 NOUS 单独授权。共同源码的应用包配置声明最低为 macOS 12.0，最终 DMG 实际验收的最低 macOS 版本在本套材料中尚未确认。[macOS 安装指南](INSTALL-macOS.md#zh-cn)
- **其他平台。** 本次提供 Windows x64 和 macOS ARM64 安装包。Intel Mac、Windows ARM64、Linux 没有对应发布安装包。Windows 10 不在此次 Windows 11 验收基线内。

### 模型与理解

- 可选的 Gemma 4 12B IT QAT Q4_0 模型和配套 llama.cpp b11146 运行文件需单独下载。内置设置面向 Windows 的 NVIDIA CUDA 和 Apple 芯片的 Metal。其他模型、AMD 或 Intel GPU 后端、纯 CPU 推理均不在这条支持路径内。
- Windows 设置要求 NVIDIA 总显存至少 15,000 MiB、可用显存至少 8,000 MiB。Mac 设置检查至少 24 GB 统一内存，配套 Metal 运行文件要求 macOS 13.3 或更新版本。此前的原生运行使用过 RTX 5080 和 24 GB 的 M4 Pro。其他设备的兼容性和速度仍取决于实际环境。请以设置中的驱动、内存和空间检查为准。
- 本地理解仍在实验阶段。它可能误解语境、漏掉联系，也可能只保存记录而不给出解释。空间中展示的内容取决于你已有的记录和审核。判断节点间的关系时，以标出的状态和依据为准。你可以认可、更正、拒绝或授权理解。
- NOUS 用于个人回顾与反思。用途不包括医疗设备功能、心理治疗、专业心理诊断或紧急监护。关怀可以给出简短支持并暂停分析。

### 本地数据与升级

- 核心记录与回看在安装完成后可在本机使用。源码核对和此前的本机回环探针有助于确认本地推理路径，覆盖范围有限。Windows 最终安装版仍缺覆盖 NOUS、WebView2 和模型进程的联网观察。安装、下载可选组件、访问外部链接和系统安全检查可能涉及联网。
- 备份和导出文件可能包含私人文字，NOUS 不会额外加密。请存放在自己能管理的位置。还原会在确认后替换当前数据。在当前数据库里删除内容后，已经另存的文件仍需自行管理。
- 先前的 Windows 试验包曾用 1.0.0 中包含的兼容代码成功升级公开 Beta.5 的合成资料。该试验包的散列和最终包不同。升级前请先备份。遇到兼容错误时，请保留原始数据和备份。[安全升级步骤](QUICKSTART.zh-CN.md#upgrade-zh-cn)

反馈时，请提供合成示例、NOUS 版本、系统版本和原样错误提示。[GitHub Issues](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
