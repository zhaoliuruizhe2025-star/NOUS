# NOUS 1.0.0 build and verification

[简体中文](#zh-cn) · [Installation and usage](../README.md)

This document records the build inputs and verification available for the published v1.0.0 files. The [v1.0.0 tag](https://github.com/zhaoliuruizhe2025-star/NOUS/tree/v1.0.0) points to the reviewed public source and its original release documentation at `c5e995035c982b7ff4b0df2c66dd797cf0d63030`. The Windows and Mac packages use the product baseline `b00a84b960f155ec029f1a20b5a9a97d32e06f07`.

## Published Windows x64 installer

The Windows build uses that product baseline. The final EXE was checked against the build output and inspected for its version and contents. One isolated CI check installed the published EXE for the current user and observed the main window, WebView2, local database initialization, and normal exit. Installed checks of Living Space counts, bilingual Care, backup and restore, and CUDA inference remain open for those exact bytes. Network observation covering NOUS, WebView2, and the model process remains incomplete. The installer and app are unsigned and have no Authenticode timestamp.

A previous Windows trial installer with a different SHA-256 successfully upgraded synthetic data in the public Beta.5 database format using the compatibility code included in 1.0.0. That check applies to the earlier installer.

## Published macOS ARM64 disk image

The DMG was built from CI commit `4d5b08d1001fcfc12de2d3de2cd9405d19ac1cf5` in run `46083391078` using the same product baseline. CI checked the mounted app, version, ARM64 architecture, and ad-hoc signature. Native installation and first launch of this exact DMG remain unverified. On-device acceptance covered an earlier DMG with a different SHA-256. The published image has no Developer ID signature or Apple notarization. The app bundle declares macOS 12.0 as its minimum. The oldest version exercised with the final DMG is unconfirmed in the release records.

## Other evidence

Earlier native runs recorded CUDA on an RTX 5080 and Metal on an M4 Pro with 24 GB of unified memory. These runs document those configurations. Hardware checks in setup cannot establish compatibility or speed for all devices. Source review and earlier loopback observations cover part of the local inference network behavior.

Product screenshots use synthetic entries. Installed Windows screenshots are from 1.0 acceptance builds, and the Self Model screenshot uses the 1.0 application interface with a demonstration record.

[Published checksums](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt) · [Build instructions](BUILDING.md) · [Third-party notices](../THIRD_PARTY.md) · [MPL-2.0 selectors 0.36.1 source](https://crates.io/crates/selectors/0.36.1)

<a name="zh-cn"></a>

## 简体中文

本文记录 v1.0.0 正式下载文件的构建来源和已有验证范围。[v1.0.0 标签](https://github.com/zhaoliuruizhe2025-star/NOUS/tree/v1.0.0)指向公开源码和当时的发布说明，提交为 `c5e995035c982b7ff4b0df2c66dd797cf0d63030`。Windows 和 Mac 安装包采用共同的产品基线 `b00a84b960f155ec029f1a20b5a9a97d32e06f07`。

### Windows x64 正式安装包

安装包从上述产品基线构建。最终 EXE 已核对构建输出、版本和内容。同一份 EXE 在隔离 CI 中完成了一次当前用户安装启动检查，观测到主窗口、WebView2、本地数据库初始化和正常退出。该文件的生活空间计数、双语关怀、备份与还原及 CUDA 推理仍缺安装后验证。覆盖 NOUS、WebView2 和模型进程的联网观察也尚未完成。安装包和应用均未签名，无 Authenticode 时间戳。

此前另一份 SHA-256 不同的 Windows 试验安装包，曾用 1.0.0 所包含的兼容代码成功升级公开 Beta.5 格式的合成数据库。这条记录对应此前的试验包。

### macOS ARM64 正式磁盘映像

DMG 使用同一产品基线，由 CI 提交 `4d5b08d1001fcfc12de2d3de2cd9405d19ac1cf5` 在运行 `46083391078` 中构建。CI 核对了挂载后的应用、版本、ARM64 架构和临时签名。这一份正式 DMG 的实机安装和首次启动尚未验证。已有的实机验收对应一份 SHA-256 不同的早期 DMG。正式版没有 Developer ID 签名，也未经过 Apple 公证。应用包声明的最低版本为 macOS 12.0，现有发布记录未确认最终 DMG 实测覆盖的最低系统版本。

### 其他已有记录

此前的原生运行记录覆盖 RTX 5080 上的 CUDA 和 24 GB M4 Pro 上的 Metal。设置中的设备检查无法覆盖所有配置的兼容性或速度。源码核对和此前的本机回环观察覆盖部分本地推理联网行为。

产品截图使用合成资料。Windows 安装版截图来自 1.0 验收构建，自我模型截图在 1.0 应用界面中展示演示记录。

[发布文件校验值](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt) · [构建说明](BUILDING.md) · [第三方声明](../THIRD_PARTY.md) · [MPL-2.0 selectors 0.36.1 源码](https://crates.io/crates/selectors/0.36.1)
