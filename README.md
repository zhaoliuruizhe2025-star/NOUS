[简体中文](README.zh-CN.md) · **English**

<img src="docs/images/v1.0.0/logo.png" width="72" height="72" alt="NOUS app icon">

# NOUS

**Understand yourself, over time.**

NOUS is a private space on your computer to record what happened and revisit it in your own words. When a later experience changes how you see an earlier one, you can follow the evidence and revise what you've chosen to keep in your Self Model.

## Download NOUS 1.0.0

| Platform | Download | Setup |
| --- | --- | --- |
| Windows 11 x64 | [Windows installer](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-Windows-x64-Setup.exe) | [Windows installation guide](INSTALL-Windows.md) |
| Mac with Apple silicon | [macOS disk image](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/NOUS-1.0.0-macOS-arm64.dmg) | [macOS installation guide](INSTALL-macOS.md) |

Check the download against [SHA256SUMS.txt](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/download/v1.0.0/SHA256SUMS.txt). [NOUS 1.0.0 release](https://github.com/zhaoliuruizhe2025-star/NOUS/releases/tag/v1.0.0)

- **Windows.** The installer and app are unsigned. Windows may show an unknown-publisher or SmartScreen warning.
- **macOS.** The app is unnotarized. After verifying the download, move NOUS to **Applications** and try opening it once. If macOS blocks it because it cannot verify the developer, go to **System Settings → Privacy & Security → Open Anyway** and approve NOUS.

## What you can do

- **Record an experience.** Save a thought, feeling, or decision in your own words.
- **Explore Living Space and Mind Mirror.** Follow a connection or a reflection back to the original entries it draws on.
- **Revisit the past with Time Lens.** Browse earlier entries by month and see saved revisions from that period.
- **Shape your Self Model.** Review an interpretation, correct it, or leave it pending. You decide which understandings to keep and when to revise them.
- **Use NOUS in English or Simplified Chinese.** Your entries keep their original language. You can back up, restore, or export your data locally.

Care can pause analysis and offer brief support when needed.

## Product screenshots

![NOUS welcome screen with options to write an entry or enter Living Space](docs/images/v1.0.0/home.png)

<details>
<summary>See Capture, Living Space, Self Model, Mind Mirror, Time Lens, and Settings</summary>

### Capture

![An entry after it has been saved locally](docs/images/v1.0.0/capture.png)

### Living Space

![Living Space with selectable nodes](docs/images/v1.0.0/living-space.png)

### Self Model

![An understanding in the Self Model with its scope and supporting records](docs/images/v1.0.0/self-model.png)

### Mind Mirror

![Mind Mirror showing a reflection and its source entries](docs/images/v1.0.0/mind-mirror.png)

### Time Lens

![Time Lens showing records and revisions for a selected month](docs/images/v1.0.0/time-lens.png)

### Settings

![Language and local understanding options in Settings](docs/images/v1.0.0/settings.png)

</details>

## System requirements

- **Windows.** Windows 11 x64 with Microsoft Edge WebView2.
- **macOS.** An Apple silicon Mac. The app bundle specifies macOS 12.0 as its minimum.

<a name="optional-local-understanding"></a>

The core app works without a model. Optional **Local understanding** runs on-device with NVIDIA CUDA on Windows or Metal on Apple silicon. On Windows, setup checks for at least 15,000 MiB total VRAM and 8,000 MiB available. On Mac, Metal setup requires macOS 13.3 or later and at least 24 GB of unified memory. Allow about 11 GB of free disk space for model setup. [Model requirements and limitations](KNOWN-LIMITATIONS.md)

## Privacy and getting started

Your entries, interpretations, and Self Model are stored on your device. NOUS requires no account and includes no cloud sync or telemetry. Core features work offline after installation. If you enable Local understanding, you approve the model and runtime download first. Inference then runs on the same device. [Privacy policy](PRIVACY.md)

Open NOUS, choose your language, select **Write something**, and save your first entry. If you're upgrading from Beta, back up your database before installing. [Quickstart](QUICKSTART.md) · [Upgrade steps](QUICKSTART.md#upgrade-safely) · [Release notes](RELEASE-NOTES-v1.0.0.md)

[Apache License 2.0](LICENSE) · [Report an issue](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
