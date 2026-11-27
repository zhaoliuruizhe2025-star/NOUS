# Install NOUS 1.0.0 on Windows

[简体中文](#zh-cn) · [NOUS home](README.md)

## Download and check the installer

1. Use a Windows 11 x64 PC with Microsoft Edge WebView2. NOUS Core can be used without the optional model. If you have NOUS Beta, first keep a database backup and close the app. [Upgrade steps](QUICKSTART.md#upgrade-safely)
2. In GitHub Releases, open **NOUS 1.0.0**, expand **Assets**, and download **NOUS-1.0.0-Windows-x64-Setup.exe** and **SHA256SUMS.txt**. **Source code (zip)** is for browsing the source. If the 1.0.0 release is absent, wait for the official files. [GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases)
3. Open PowerShell in the download folder. Run the command below and compare its 64-character result with the row for the EXE in **SHA256SUMS.txt**. Letter case is immaterial. If the values differ, leave the file unopened and download it again from Releases.

~~~powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\NOUS-1.0.0-Windows-x64-Setup.exe
~~~

## Install and open NOUS

1. Double-click the verified EXE and follow the installer. It installs for the current Windows user and may be labelled **NOUS Beta**. Windows may need an internet connection if the installer has to obtain WebView2.
2. The installer and bundled application are **unsigned** and have no Authenticode timestamp. Windows may show **Unknown publisher** or **Windows protected your PC**. If the prompt only concerns an unrecognized publisher and you've verified the source and checksum, **More info** may show **Run anyway**. Proceed only if you trust the file and your device policy permits it. Stop if Windows reports malware, the file differs, or device policy blocks it. Keep Defender, SmartScreen, and Smart App Control enabled. [Microsoft SmartScreen guidance](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)
3. Open NOUS from Start. At the entrance, choose a language and select **Write something**. Existing Beta users can first open **Self → Space menu → My records** to check their data. [Quickstart](QUICKSTART.md)

The frozen Windows EXE passed one current-user install and launch on an isolated CI runner. The NOUS window, WebView2, local database initialization, and normal exit were observed. Interactive feature and upgrade coverage on the final EXE remains open. [Known limitations](KNOWN-LIMITATIONS.md)

<a name="zh-cn"></a>

## 简体中文

### 下载与核对安装包

1. 使用运行 Windows 11 的 x64 电脑，需有 Microsoft Edge WebView2。核心功能无需本地模型。如果已经在用 NOUS Beta，先保留数据库备份并关闭应用。[升级步骤](QUICKSTART.zh-CN.md#upgrade-zh-cn)
2. 在 GitHub Releases 打开 **NOUS 1.0.0**，展开 **Assets**，下载 **NOUS-1.0.0-Windows-x64-Setup.exe** 和 **SHA256SUMS.txt**。**Source code (zip)** 用于查看源码。如果发布页还没有 1.0.0，请等待正式文件。[GitHub Releases](https://github.com/zhaoliuruizhe2025-star/NOUS/releases)
3. 在下载文件夹打开 PowerShell，运行下方命令，将输出的 64 位值与 **SHA256SUMS.txt** 中 EXE 对应的一行比较。大小写不影响比对。如果不一致，请先不要打开安装包，从发布页重新下载。

~~~powershell
Get-FileHash -Algorithm SHA256 -LiteralPath .\NOUS-1.0.0-Windows-x64-Setup.exe
~~~

### 安装与打开 NOUS

1. 双击已核对的 EXE，按引导安装。安装包为当前 Windows 账户安装，可能显示 **NOUS Beta**。缺少 WebView2 时，安装程序可能需要联网获取。
2. 安装包及内置应用**未签名**，也没有 Authenticode 时间戳。Windows 可能显示「未知发布者」或「Windows 已保护你的电脑」。如果提示仅涉及发布者或应用无法识别，且已核对来源和 SHA-256，可以查看「更多信息」中是否提供「仍要运行」。仅在信任文件并且设备策略允许时继续。如果系统提示恶意软件、文件校验不符，或设备策略阻止，请停止。保持 Defender、SmartScreen 和智能应用控制开启。[Microsoft SmartScreen 说明（英文）](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation)
3. 从「开始」菜单打开 NOUS。在入口选择语言，点「写下此刻的想法」。Beta 用户也可以先打开「我的空间 → 空间菜单 → 我的记录」，确认旧记录可用。[快速入门](QUICKSTART.zh-CN.md)

冻结的 Windows 最终 EXE 已在隔离 CI runner 通过一次当前用户安装和启动检查。检查观测到 NOUS 窗口、WebView2、本地数据库初始化和正常退出。最终 EXE 的交互功能及升级覆盖仍有限。[已知限制](KNOWN-LIMITATIONS.md#zh-cn)
