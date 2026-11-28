# NOUS 1.0.0 known limitations

[简体中文](#zh-cn) · [NOUS home](README.md)

## Which devices can run NOUS

The release provides installers for Windows 11 x64 and Macs with Apple silicon. The macOS bundle specifies macOS 12.0 as its minimum. The Windows installer and app are unsigned, and the Mac release is unnotarized. [Windows installation guide](INSTALL-Windows.md) · [macOS installation guide](INSTALL-macOS.md)

## Optional local understanding

- Model setup downloads the Gemma 4 12B IT QAT Q4_0 model and its matching llama.cpp runtime. Allow about 11 GB of free space for setup. Recording, review, and backups work with the model off.
- Windows setup uses an NVIDIA CUDA GPU with a compatible driver and requires at least 15,000 MiB total and 8,000 MiB available VRAM. On Apple silicon, Metal setup requires macOS 13.3 or later and at least 24 GB of unified memory. The current setup supports these two GPU paths and the specified model.
- Local understanding is experimental. It can misread an entry, miss a connection, or return no interpretation. Check proposed connections against the original records before deciding what to keep.
- NOUS is for personal reflection. It does not provide diagnosis, psychotherapy, or emergency monitoring.

## Local data and upgrades

- Core recording and review work offline after installation. Installation, optional downloads, external links, and system security checks can involve a network connection. [Privacy policy](PRIVACY.md)
- Backups and exports can contain private text, and NOUS adds no encryption to these files. Restoring a backup replaces your active data after confirmation. Copies you already saved stay under your control.
- Back up before upgrading from Beta. If you encounter an error or missing records, keep the original data and backup. [Safe upgrade steps](QUICKSTART.md#upgrade-safely)

[Build and verification details](release/VERIFICATION.md) · [Report a problem with a synthetic example](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)

<a name="zh-cn"></a>

## 简体中文

### 适用设备

本次发布提供 Windows 11 x64 和搭载 Apple 芯片的 Mac 安装包。Mac 应用包声明的最低版本为 macOS 12.0。Windows 安装包及应用均未签名，Mac 版本未经 Apple 公证。[Windows 安装指南](INSTALL-Windows.md#zh-cn) · [macOS 安装指南](INSTALL-macOS.md#zh-cn)

### 可选的本地理解

- 设置时会下载 Gemma 4 12B IT QAT Q4_0 模型和配套的 llama.cpp 运行文件。首次设置建议预留约 11 GB 空间。关闭模型后仍可记录、回看及备份。
- Windows 需要支持 NVIDIA CUDA 的显卡和兼容驱动，总显存至少 15,000 MiB、可用显存至少 8,000 MiB。Apple 芯片 Mac 使用 Metal，要求 macOS 13.3 或更新版本、至少 24 GB 统一内存。当前设置面向这两种 GPU 环境及配套模型。
- 本地理解仍在实验阶段。它可能误读原话、漏掉联系，也可能不给出解释。可以先回看依据，再决定是否保留一条理解。
- NOUS 用于个人反思，不提供诊断、心理治疗或紧急监护。

### 本地资料与升级

- 安装完成后，核心记录与回看功能可以离线使用。安装、可选下载、外部链接和系统安全检查可能需要联网。[隐私说明](PRIVACY.md)
- 备份和导出文件可能包含私密文字，NOUS 不会额外加密这些文件。还原会在确认后替换当前数据。已经保存到其他位置的副本仍由你管理。
- 从 Beta 升级前请备份。遇到错误或发现记录缺失时，保留原始数据和备份。[安全升级步骤](QUICKSTART.zh-CN.md#upgrade-zh-cn)

[构建与验证说明](release/VERIFICATION.md#zh-cn) · [用合成示例反馈问题](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
