[English](README.md) · **简体中文**

<img src="docs/images/v1.0.0/logo.png" width="72" height="72" alt="NOUS 应用图标">

# NOUS

**一个不断理解你的私人认知空间。**

把经历记在自己的电脑上，也给以后留一个回看的入口。新的经历改变了你对过去的看法时，可以回到当时的原话和依据，修订你愿意留在自我模型里的理解。

## 下载 NOUS 1.0.0

| 平台 | 下载 | 安装 |
| --- | --- | --- |
| Windows 11 x64 | [Windows 安装包](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-Windows-x64-Setup.exe) | [Windows 安装指南](INSTALL-Windows.md#zh-cn) |
| 搭载 Apple 芯片的 Mac | [macOS 磁盘映像](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-macOS-arm64.dmg) | [macOS 安装指南](INSTALL-macOS.md#zh-cn) |

请对照 [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt) 核对下载文件。[NOUS 1.0.0 发布页](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v1.0.0)

- **Windows** 安装包与应用均未签名，可能出现未知发布者或 SmartScreen 提示。
- **macOS** 版本未经 Apple 公证。核对下载后，把 NOUS 拖入「应用程序」并尝试打开一次。如果系统提示无法验证开发者，前往「系统设置 → 隐私与安全性」，选择 NOUS 的「仍要打开」。

## 你可以用 NOUS 做什么

- **记录经历。** 用自己的话记下一个想法、一种感受或一个选择。
- **探索生活空间和心镜。** 沿着一条联系或反思回到它引用的记录，查看当时写下的原话。
- **用时间视角回看。** 按月份查看过往记录，以及那段时间已经保存的修订。
- **维护自我模型。** 可以认可、更正、拒绝一条解释，也可以以后再看。哪些理解值得长期保留、何时需要修订，由你决定。
- **在英文和简体中文之间切换。** 记录保留原文，资料可以在本机备份、还原或导出。

需要先得到支持时，「关怀」可以暂停分析，给出简短回应。

## 产品截图

![NOUS 入口，可以记录想法或进入生活空间](docs/images/v1.0.0/home.png)

<details>
<summary>查看记录、生活空间、自我模型、心镜、时间视角和设置</summary>

### 记录

![一条记录保存在本机后的页面](docs/images/v1.0.0/capture.png)

### 生活空间

![生活空间中可以选中的节点](docs/images/v1.0.0/living-space.png)

### 自我模型

![一条理解的适用范围及支持它的记录](docs/images/v1.0.0/self-model.png)

### 心镜

![心镜中的反思及其引用的原始记录](docs/images/v1.0.0/mind-mirror.png)

### 时间视角

![选定月份的记录与修订](docs/images/v1.0.0/time-lens.png)

### 设置

![设置中的语言选项和本地理解入口](docs/images/v1.0.0/settings.png)

</details>

## 系统要求

- **Windows** 需使用 Windows 11 x64 并安装 Microsoft Edge WebView2。
- **macOS** 需搭载 Apple 芯片。应用包声明的最低版本为 macOS 12.0。

<a name="model-requirements-zh-cn"></a>

核心功能无需模型。可选的「本地理解」在 Windows 使用 NVIDIA CUDA，在 Apple 芯片 Mac 上使用 Metal。Windows 设置要求总显存至少 15,000 MiB、可用显存至少 8,000 MiB。Mac 的 Metal 设置要求 macOS 13.3 或更新版本、至少 24 GB 统一内存。首次设置建议预留约 11 GB 磁盘空间。[模型要求及使用限制](KNOWN-LIMITATIONS.md#zh-cn)

## 隐私与使用指南

记录、解释和自我模型保存在你的设备上。NOUS 无需账号，也没有云同步或遥测。安装完成后，核心功能可以离线使用。如果打开「本地理解」，你可以先确认是否下载模型和运行文件，推理在本机进行。[隐私说明](PRIVACY.md)

打开 NOUS 后，选择语言，点「写下此刻的想法」保存第一条记录。从 Beta 升级前请先备份数据库。[快速入门](QUICKSTART.zh-CN.md) · [升级步骤](QUICKSTART.zh-CN.md#upgrade-zh-cn) · [版本说明](RELEASE-NOTES-v1.0.0.md#zh-cn)

[Apache License 2.0](LICENSE) · [反馈问题](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
