# First steps with NOUS

[简体中文](QUICKSTART.zh-CN.md) · [NOUS home](README.md)

## Install and open

Download the installer for your computer and its checksum file from **NOUS 1.0.0** on GitHub Releases. After checking the file, install it and open NOUS. The platform guides cover security prompts and checksums. [Windows installation](INSTALL-Windows.md) · [macOS installation](INSTALL-macOS.md)

At the entrance, choose **English** or **简体中文**. Choose **Write something** to record an experience or **Enter Living Space** to explore. You can start with the model off.

## Save your first entry

1. In **Home**, write about something that happened, a feeling, or a choice. One sentence is enough. For example, “I asked for another day to decide, and I felt clearer about what I wanted the next morning.”
2. Select **Save locally**. Wait for the confirmation that your original words are saved.
3. Choose **View the original you just saved** to reopen the record. **Manual details** is optional. When Local understanding is enabled, the controls under **Understanding this entry · optional** let you choose **Only record** or set other limits.

## Return to records and explore Living Space

- **Today** is for records saved today. For earlier records, enter **Self** from the main navigation, or **Enter Living Space** from the entrance. Open the Space menu with **☰** or **M**, then select **My records**. To browse by month, select **Explore past records**. In Time Lens, the time a record was saved can differ from the date the experience happened.
- Select a node in Living Space to see what it represents and which records support it. A node can be something you said, a tentative reading, or an understanding you authorized. A dashed link can point to related words or an unconfirmed connection. Check the connected text and its status before drawing a conclusion.
- Open **Mind Mirror** from the Space menu to revisit an interpretation with the available evidence. Open a cited record to see your own words in context.
- **More options → Changes in my thinking** opens the Self Model review. Here you can inspect current and past versions, the situations they describe, and any supporting records. An empty view is normal when you have yet to authorize an understanding.

## Review, correct, or decline an understanding

1. When there is a proposal, open **More options → Understandings to review** from the Space menu. Read the proposed wording, the original records, and any limits or other relevant situations.
2. Choose **Basically accurate**, **Partly accurate**, **Not accurate**, **Correct**, or **Later**. A review says whether the wording fits. Your original records remain available.
3. To keep an eligible understanding long term, open **More options → Changes in my thinking** and review the available update. When a proposal is ready, choose **Add / update** or **Edit and add** to authorize it. **Do not add** and **Decide later** are also available. You can later choose **Revise this understanding** on a current version and authorize the revised version separately.

## Optional Local understanding

Go to **Settings → Local understanding → Set up local understanding**. Review the device check, the disk space, and the download sizes. Choose **Confirm download and enable** if you want to proceed. The model and runtime download after confirmation. If you already have the supported files, expand **Already have model files?**, select the matching runtime and model, and choose **Confirm and enable**. Open **Turn off automatic understanding** in the same section to turn it off. [Model and hardware requirements](README.md#optional-local-understanding)

## Back up and restore

1. Go to **Settings → Manage local data → Create database backup**. Choose a private folder and keep the resulting backup. NOUS can also export readable data. Use a database backup for restoring.
2. To restore, choose **Restore a local backup → Select SQLite backup** under **Manage local data**. Read what will be replaced, then choose **Restore this backup** only if you want to replace the active data. NOUS makes a recovery copy of the current database before replacement. Entries made after the selected backup can disappear from the active profile.
3. When NOUS reports a verified restore, reopen the app and check **My records**. Keep the recovery copy until you have checked the restored data.

## Upgrade safely

Create a database backup from the version you use now and save it somewhere private. If your old version has no backup option, preserve its original app data and seek help before replacing it. Quit NOUS, install the new version in the same OS account, then reopen it and check your previous records and approved understandings before adding new ones. Keep the old backup. If you encounter an upgrade error or missing records, pause and report the version and error message. Preserve the existing data and backup. [Report an issue](https://github.com/zhaoliuruizhe2025-star/NOUS/issues)
