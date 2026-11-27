# Install NOUS 1.0.0 on macOS

[简体中文](#zh-cn) · [NOUS home](README.md)

## Download and check the disk image

1. Use a Mac with an Apple chip. Choose **Apple menu → About This Mac** to check the Chip line. If you already use NOUS Beta, create a database backup and quit before installing. [Upgrade steps](QUICKSTART.md#upgrade-safely)
2. In GitHub Releases, open **NOUS 1.0.0**, expand **Assets**, and download **NOUS-1.0.0-macOS-arm64.dmg** and **SHA256SUMS.txt**. GitHub's **Source code (zip)** is for browsing the source. If 1.0.0 is absent, wait for the official files. [GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases)
3. In Terminal, run the command below if the file is in Downloads. If it is elsewhere, type **shasum -a 256** followed by a space, drag the DMG into Terminal, and press Return. Compare the 64-character result with the row for the DMG in **SHA256SUMS.txt**. If they differ, leave the image unopened and download it again from Releases.

~~~sh
shasum -a 256 "$HOME/Downloads/NOUS-1.0.0-macOS-arm64.dmg"
~~~

## Install and open NOUS

1. Double-click the verified DMG. The disk image shows **NOUS Beta** in Finder. Drag that app into **Applications**, then open the copy in **Applications**. You can eject the disk image in Finder.
2. This Mac release has **no Developer ID signature or Apple notarization**. If macOS blocks the app because it cannot verify the developer or check the app for malware, close the prompt. Only if you verified the download and choose to trust it, go to **Apple menu → System Settings → Privacy & Security**, scroll to **Security**, and select **Open Anyway** for NOUS. Follow the confirmation prompt and authenticate if asked. The exception applies to this app. [Apple's Open Anyway instructions](https://support.apple.com/en-us/102445)
3. Leave Gatekeeper and System Integrity Protection (SIP) enabled. If macOS says the app is damaged or will harm your computer, if the checksum differs, or if your administrator blocks the app, stop and report the message. If **Open Anyway** is missing after a verification-only warning, try opening the app from Applications once more and check Settings promptly.
4. Once NOUS opens, choose a language and select **Write something**. You can save your first entry without enabling the model. [Quickstart](QUICKSTART.md) · [System and model limits](KNOWN-LIMITATIONS.md)

<a name="zh-cn"></a>

## 简体中文

### 下载与核对磁盘映像

1. 使用搭载 Apple 芯片的 Mac。可通过「苹果菜单 → 关于本机」查看「芯片」一栏。如果已经在用 NOUS Beta，先创建数据库备份并退出应用。[升级步骤](QUICKSTART.zh-CN.md#upgrade-zh-cn)
2. 在 GitHub Releases 打开 **NOUS 1.0.0**，展开 **Assets**，下载 **NOUS-1.0.0-macOS-arm64.dmg** 和 **SHA256SUMS.txt**。**Source code (zip)** 用于查看源码。如果发布页还没有 1.0.0，请等待正式文件。[GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases)
3. 如果文件在「下载」中，在「终端」运行下方命令。如果文件在其他位置，输入 **shasum -a 256** 和一个空格，将 DMG 拖入终端，再按回车。将输出的 64 位值与 **SHA256SUMS.txt** 中 DMG 对应的一行比较。如果不一致，请先不要打开 DMG，从发布页重新下载。

~~~sh
shasum -a 256 "$HOME/Downloads/NOUS-1.0.0-macOS-arm64.dmg"
~~~

### 安装与打开 NOUS

1. 双击已经核对的 DMG，访达中的应用名显示为 **NOUS Beta**。把它拖入「应用程序」，然后从「应用程序」打开这个副本。可以在访达中推出磁盘映像。
2. 此 Mac 版本**没有 Developer ID 签名，也未经过 Apple 公证**。如果 macOS 因无法验证开发者或检查应用是否含有恶意软件而阻止打开，请先关闭提示。确认来源和 SHA-256 并决定信任此应用后，打开「苹果菜单 → 系统设置 → 隐私与安全性」，向下滚动至「安全性」，对 NOUS 点「仍要打开」。按提示确认，必要时验证身份。这项例外仅适用于该应用。[Apple「仍要打开」说明](https://support.apple.com/zh-cn/102445)
3. 保持 Gatekeeper（门禁）和系统完整性保护（SIP）开启。如果系统提示应用已损坏、会损害电脑，校验值不同，或管理员策略阻止，请停止并反馈提示。如果仅收到无法验证的警告，但没找到「仍要打开」，可从「应用程序」再尝试一次打开，然后及时查看系统设置。
4. NOUS 打开后选择语言，点「写下此刻的想法」。无需启用模型即可保存第一条记录。[快速入门](QUICKSTART.zh-CN.md) · [系统与模型限制](KNOWN-LIMITATIONS.md#zh-cn)
