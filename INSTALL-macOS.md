# Install NOUS 1.0.0 on macOS

[简体中文](#zh-cn) · [NOUS home](README.md)

NOUS 1.0.0 is available for Macs with Apple silicon. The core app works without a model. Optional local understanding uses Metal. [Model requirements](README.md#optional-local-understanding)

## Download and verify

If you use NOUS Beta, [back up your database and quit](QUICKSTART.md#upgrade-safely) before installing. Download the [macOS disk image](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-macOS-arm64.dmg) and [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt). If the DMG is in Downloads, run this command in Terminal.

~~~sh
shasum -a 256 "$HOME/Downloads/NOUS-1.0.0-macOS-arm64.dmg"
~~~

Compare the result with the DMG entry in **SHA256SUMS.txt**. If it differs, download the DMG again from the [official release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v1.0.0).

## Install and open NOUS

The macOS release is unnotarized. Verify the download before installing.

1. Open the DMG and drag **NOUS Beta** into **Applications**. Try opening the copy in **Applications** once.
2. If macOS blocks it because it cannot verify the developer, close the alert. Go to **Apple menu → System Settings → Privacy & Security**, scroll to **Security**, and select **Open Anyway** for NOUS. Confirm when prompted. [Apple’s instructions](https://support.apple.com/en-us/102445)
3. When NOUS opens, choose a language and select **Write something**. [Quickstart](QUICKSTART.md)

Keep Gatekeeper and System Integrity Protection enabled. Stop if macOS reports that the app is damaged or harmful, or if your device policy blocks it.

<a name="zh-cn"></a>

## 简体中文

NOUS 1.0.0 适用于搭载 Apple 芯片的 Mac。核心功能无需模型，可选的本地理解使用 Metal 推理。[模型要求](README.zh-CN.md#model-requirements-zh-cn)

### 下载与核对

如果在用 NOUS Beta，请先[备份数据库并退出](QUICKSTART.zh-CN.md#upgrade-zh-cn)。下载 [macOS 磁盘映像](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-macOS-arm64.dmg)和 [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt)。如果 DMG 在「下载」文件夹，请在「终端」运行以下命令。

~~~sh
shasum -a 256 "$HOME/Downloads/NOUS-1.0.0-macOS-arm64.dmg"
~~~

将结果与 **SHA256SUMS.txt** 中 DMG 对应的一行比对。若有差异，请从[正式发布页](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v1.0.0)重新下载。

### 安装与首次打开

macOS 版本未经 Apple 公证。确认下载文件的校验值后，按以下步骤打开。

1. 打开 DMG，将 **NOUS Beta** 拖入「应用程序」，然后从「应用程序」尝试打开一次。
2. 如果 macOS 提示无法验证开发者，先关闭提示。前往「苹果菜单 → 系统设置 → 隐私与安全性」，滚动到「安全性」，对 NOUS 选择「仍要打开」，再按提示确认。[Apple 官方说明](https://support.apple.com/zh-cn/102445)
3. 打开 NOUS 后选择语言，点「写下此刻的想法」。[快速入门](QUICKSTART.zh-CN.md)

请保持 Gatekeeper 和系统完整性保护开启。系统提示应用已损坏、会危害电脑，或设备策略阻止打开时，请停止安装。
