[简体中文](README.zh-CN.md) · **English**

<img src="docs/images/v1.0.0/logo.png" width="72" height="72" alt="NOUS app icon">

# NOUS

**Understand yourself, over time.**

A private, local-first space for recording experiences, connecting them to their evidence, and revising your understanding of yourself.

## Download NOUS 1.0.0

| Platform | File under Assets | Guide |
| --- | --- | --- |
| [Windows x64](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-Windows-x64-Setup.exe) | NOUS-1.0.0-Windows-x64-Setup.exe | [Install on Windows](INSTALL-Windows.md) |
| [macOS with Apple silicon](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-macOS-arm64.dmg) | NOUS-1.0.0-macOS-arm64.dmg | [Install on macOS](INSTALL-macOS.md) |

Compare your download with [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt). [Official NOUS 1.0.0 release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v1.0.0)

**Windows** ships unsigned and may trigger SmartScreen. **macOS** is unnotarized. First launch requires per-app approval in **System Settings → Privacy & Security → Open Anyway**. Keep Gatekeeper and SIP enabled.

## What NOUS is

Start with something you experienced. It can be a single sentence, a feeling you cannot yet explain, or a choice you want to revisit. NOUS saves your words and gives you ways to return to them. Over time, your records can support, complicate, or change a reading of what mattered to you.

The **Self Model** holds the understandings you explicitly choose to keep. Each can have a scope, source records, and revision history. Your original words, a proposed interpretation, and an understanding you have authorized are visible as different things. You can decide what to share, what to keep and what to change. Decisions about your life remain yours.

## Why NOUS exists

A decision can feel different a month later. A phrase that seems to recur can mean something different each time. When the original circumstances are easy to revisit, you can judge whether a new reading fits, whether an older one still applies, or whether there is too little evidence to decide.

## How it differs from a journal, notes app, or AI chat

| Familiar tool | What NOUS adds |
| --- | --- |
| Journal | Follow a possible connection across entries and reopen the words that support or complicate it. |
| Notes app | See where a long-term understanding applies, how it was authorized, and how it changed. |
| AI chat | Begin with an experience. Optional on-device AI can offer a limited reading or a clarification. You decide what enters the Self Model. |

## Core features

| Feature | What you can do |
| --- | --- |
| **Capture** | Write a thought, experience, feeling, or choice in your own words. Save the original first, then optionally organize details or ask for help understanding the entry. |
| **Living Space** | Explore a visual map of available thoughts, understandings, and links. Select a node to inspect its status and supporting material. |
| **Self Model** | See understandings you authorized, review their scope and evidence, and revisit earlier versions. You can narrow, correct, replace, or retire an understanding. |
| **Mind Mirror** | Look at a reflection alongside the recorded experiences and other material it used. Open the original and consider whether the reading fits. A reflection can stay provisional. |
| **Time Lens** | Browse saved records by period and revisit their original wording. See recorded revisions from that period when available. |
| **Care** | When a request or wording calls for care, NOUS can pause ordinary analysis and offer brief, grounded support. |
| **Local understanding** | Optionally use an experimental on-device model to help interpret an entry and surface questions or connections when supported. A saved entry can stand on its own. |
| **Review and control** | Confirm part or all of a proposed reading, correct it, decline it, or return later. Keeping an understanding in the long-term Self Model requires a separate decision. |
| **Backup and restore** | Make a local database backup, restore a compatible backup after confirmation, or export a readable copy for your own use. |
| **English and Simplified Chinese** | Switch the interface at the entrance or in Settings. Your original entries keep the language you wrote them in. |

## Product screenshots

The screenshots use synthetic entries. The installed Windows images are from 1.0 acceptance builds. The Self Model image shows the 1.0 application interface populated with a demonstration record.

![NOUS entrance with Enter Living Space, Write something, and the language selector](docs/images/v1.0.0/home.png)

<details>
<summary>See Capture, Living Space, Self Model, Mind Mirror, Time Lens, and Settings</summary>

### Capture

![Capture confirmation after saving an original entry](docs/images/v1.0.0/capture.png)

### Living Space

![Living Space with two selectable nodes](docs/images/v1.0.0/living-space.png)

### Self Model

![A synthetic authorized understanding with scope dates and supporting evidence](docs/images/v1.0.0/self-model.png)

### Mind Mirror

![Mind Mirror with the original synthetic experiences open for comparison](docs/images/v1.0.0/mind-mirror.png)

### Time Lens

![Time Lens showing a selected month, original records, and a revision section](docs/images/v1.0.0/time-lens.png)

### Settings

![Settings with the language selector and optional local understanding setup](docs/images/v1.0.0/settings.png)

</details>

## Local AI and privacy

Records, interpretations, and authorizations are kept in an on-device database. NOUS has no account, cloud sync, telemetry, or remote logging integration. Capture, saved records, Time Lens, existing Living Space and Self Model content, manual review, and local backup and restore can be used without a model or an internet connection after installation.

If you enable Local understanding, NOUS sends selected working context to a model process on the same device. The optional setup connects to Hugging Face and GitHub for the model and runtime after you confirm the download. A Windows installer may also download WebView2 when it is missing. Opening an external link or an operating-system security check can involve a network connection. Final-package Windows network observation remains incomplete.

Exports and backups can contain original text. Keep copies somewhere you control. Deleting an entry in NOUS does not remove files you already exported or backed up. [Privacy](PRIVACY.md) · [Back up and restore](QUICKSTART.md#back-up-and-restore)

## System requirements

### NOUS Core

- **Windows** Windows 11 on an x64 PC with Microsoft Edge WebView2. Windows 11 is the Windows acceptance baseline. A dedicated GPU and model are optional.
- **macOS** Apple silicon Mac. The shared app configuration declares macOS 12.0 as the bundle minimum. The oldest version verified with the final DMG has not been established in these release materials. A local model is optional.

### Optional Local understanding

| Platform | Setup requirements |
| --- | --- |
| Windows x64 | NVIDIA CUDA GPU and compatible driver. Setup checks for at least **15,000 MiB of total VRAM** and **8,000 MiB free**. A 16 GB class card that passes both checks is a practical starting point. |
| Apple silicon | Apple silicon with **at least 24 GB of unified memory** and **macOS 13.3 or later** for the bundled setup's Metal runtime. |

NOUS uses one pinned **Gemma 4 12B IT QAT Q4_0** GGUF model, **6,975,879,296 bytes (6.98 GB)**, with the matching **llama.cpp b11146** runtime. A fresh download adds about **0.57 GB** for the Windows runtime or **11.19 MB** for the Mac runtime. Plan for **11 GB of free space** for a fresh setup, including temporary files. Settings shows the actual requirement on your device. The model and runtime are separate downloads.

Earlier native runs recorded CUDA on an RTX 5080 and Metal on an M4 Pro with 24 GB of memory. These are examples of tested devices. Setup checks do not certify every GPU or predict speed. CPU-only inference, AMD and Intel GPU backends, and arbitrary models are outside the supported local AI path. [Hardware and validation limits](KNOWN-LIMITATIONS.md)

## Quick installation and first use

1. Download the platform installer from **NOUS 1.0.0** and compare its SHA-256 with **SHA256SUMS.txt**. Run the Windows setup or drag the Mac app from the DMG into **Applications**. [Windows guide](INSTALL-Windows.md) · [macOS guide](INSTALL-macOS.md)
2. Open NOUS, choose a language, then select **Write something**. Write a few words and select **Save locally**.
3. Select **View the original you just saved** to see your words again, or choose **Enter Living Space** at the entrance to explore. The Space menu opens **My records**, **Mind Mirror**, and **Explore past records**.
4. Leave Local understanding off while you get started, or enable it later in **Settings**. [Full quickstart](QUICKSTART.md)

## Upgrading from Beta

In your current version, create and keep a **database backup** before you quit. Install 1.0.0 in the same OS account, then open it and check that your earlier records are present. Keep the backup until you have verified your records. Version 1.0.0 includes a compatibility fix for a known public Beta.5 database history, verified with synthetic data in a previous Windows trial installer. If records are missing or an upgrade error appears, stop and keep the original data and backup. [Upgrade steps](QUICKSTART.md#upgrade-safely)

## Frequently asked questions

**Do I need to install the model first?** No. Start by saving and revisiting a record. Existing understandings stay available when the model is off.

**Does an AI suggestion change the Self Model?** An eligible suggestion can be reviewed and separately authorized. You can correct it, decline it, or leave it pending.

**Can I use the same profile on two computers?** NOUS has no account or cloud sync. Use the backup and restore options for compatible database copies. Treat both copies as private.

**Which file should I download?** Choose the named Windows EXE or Mac DMG under the v1.0.0 release's **Assets**. Download **SHA256SUMS.txt** to check it.

## Known limitations

Local understanding is experimental and can misread an entry or abstain. NOUS is for personal reflection and provides no medical diagnosis, psychotherapy, or emergency monitoring. The Windows installer is unsigned. The Mac release has no Developer ID signature or Apple notarization. The final Windows EXE passed one isolated CI install and launch check. Interactive feature coverage remains open. The published Mac DMG passed CI packaging and signing checks. Native install and first launch of that exact DMG remain unverified. [All known limitations](KNOWN-LIMITATIONS.md)

## License and feedback

NOUS is open source under the **Apache License 2.0**. [License](LICENSE)

Report a problem or suggest an improvement with your NOUS version, OS version, and steps using invented examples. Keep private entries, backups, and account details out of public reports. [GitHub Issues](https://github.com/zhaoliuruizhe2025-star/NOUS/issues) · [v1.0.0 release notes](RELEASE-NOTES-v1.0.0.md)
