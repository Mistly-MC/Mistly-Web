+++
title = "Installation"
description = "Installer for Windows, macOS and Linux, .msi package or portable version: how to install Mistly, where it goes and how to remove it."
section = "start"
+++

Mistly has an installer for Windows, macOS and Linux, and a version without installer for each. All are on the [download page](/#download), and all update themselves.

These links always give the latest installer: [Windows (.exe)](/download/setup), [Windows (.msi)](/download/msi), [macOS](/download/macos), [Linux](/download/linux).

The steps below are for Windows. On another system, see [macOS](#macos) or [Linux](#linux).

## Installer (recommended)

1. Download [`Mistly-Setup.exe`](/download/setup) (or, in PowerShell: `irm https://mistly.cc/install.ps1 | iex`).
2. Run it. It asks three things, one screen each:
   - your **language** (Mistly Launcher will use it too);
   - the **version**: **Release** (stable, recommended), **Beta** (new features a little earlier) or **Dev build** (every change as soon as it is made). The latest version of each comes from mistly.cc;
   - the **folder**, and whether you want a **desktop** shortcut and a **Start menu** entry.
3. Accept the terms and click **Install**. The installer downloads the chosen version, checks its signature, and installs it.
4. Click **Launch Mistly**, or start it later from the Start menu.

What the installer does:

- installs Mistly in `%LOCALAPPDATA%\Programs\Misty`, **without administrator rights**;
- adds the shortcuts you asked for;
- registers Mistly in Windows' **Installed apps**, so you can uninstall it cleanly;
- saves your language and channel, so the launcher starts in your language and [updates](/docs/updates) on the channel you chose.

On macOS, it puts **Mistly Launcher** in **Applications**. On Linux, it installs Mistly in `~/.local/share/Mistly-Launcher` and adds it to the applications menu.

Since it always downloads the newest version, an old copy of the installer still installs the latest Mistly. Run it again on a PC where Mistly is installed to **update**, **repair**, switch channel or **uninstall**.

### The .msi package

[`Mistly-Setup.msi`](/download/msi) is for deployment tools and for PCs that only allow Windows Installer packages. It places Mistly-Setup on the PC and opens it: the steps are the same. If you don't know which one to take, take the `.exe`.

> [!TIP]
> Windows does not let programs pin themselves to the taskbar. To pin Mistly, right-click it in the Start menu and choose **Pin to taskbar**.

> [!NOTE]
> `Misty.exe` and the installer are signed, but with a self-signed certificate for now: Windows SmartScreen may still show a warning the first time.

## Portable version

1. Download [`Misty-<version>.zip`](/download/portable) (the portable version has no installer: it starts on the version you downloaded).
2. Extract it wherever you like, for example on a USB drive.
3. Run `Misty-<version>\Misty.exe`.

Nothing is installed in Windows. The game data still goes to `%LOCALAPPDATA%\Mistly` on the PC you play on. See [Files and folders](/docs/files-and-folders).

> [!TIP]
> Both versions use the same data folder: you can switch from one to the other without losing your profiles, worlds or settings.

## macOS

Mistly runs on macOS 11 or newer, on Apple silicon (M1 and later) and Intel: the same download works on both.

1. Download [`Mistly-Setup-macos-universal.dmg`](/download/macos) and open it.
2. Open **Mistly Setup**. The first time, macOS blocks it: see [below](#open-mistly-the-first-time).
3. Choose your language and the version, then click **Install**. **Mistly Launcher** is added to **Applications**.

> [!NOTE]
> The macOS version arrives with Mistly 0.5.4. Until 0.5.4 is out as a **Release**, choose **Beta** in the installer.

### Open Mistly the first time

Mistly is not notarized by Apple yet, so macOS refuses to open an app you have just downloaded. You only have to allow it once:

1. Open the app, then close the warning.
2. Open **System Settings → Privacy & Security** and scroll down to **Security**.
3. Next to the name of the app, click **Open Anyway** and confirm with your password.

On macOS 14 and older, you can also right-click the app and choose **Open**.

> [!WARNING]
> Only do this for a file that comes from [mistly.cc](/#download) or from our [GitHub releases](https://github.com/Mistly-MC).

### Old Minecraft versions on Apple silicon

Versions before 1.19 only exist for Intel processors. macOS runs them with **Rosetta**, as with the official launcher. If it is not installed yet, open **Terminal** and run:

```sh
softwareupdate --install-rosetta
```

### Install from the disk image

Download `Misty-<version>-macos-universal.dmg` from the [GitHub releases](https://github.com/Mistly-MC/Mistly-Launcher/releases), open it and drag **Mistly Launcher** into **Applications**. Do not start it from the disk image: it could not update itself.

> [!TIP]
> Your Microsoft sign-in is kept in the macOS **Keychain**. After an update, macOS may ask for your Mac's password: choose **Always Allow**.

## Linux

Mistly runs on Linux x86_64 with glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora 36 and later, and the distributions based on them.

1. Download [`Mistly-Setup-linux-x86_64.tar.gz`](/download/linux).
2. Extract it, then run `Mistly-Setup`.
3. Follow the same steps as on Windows: language, version, folder and shortcuts.

What it needs:

- **GTK 3**, for the file dialogs (installed on most desktops);
- **a keyring** (GNOME Keyring or KWallet) to keep your Microsoft sign-in between sessions.

### Without the installer

In one command, which downloads the latest archive into `~/.local/share/Mistly-Launcher` and starts Mistly (it then adds itself to your menu):

```sh
curl -fsSL https://mistly.cc/install.sh | sh
```

Or download `Misty-<version>-linux-x86_64.tar.gz` from the [GitHub releases](https://github.com/Mistly-MC/Mistly-Launcher/releases), extract it where you want to keep it and run `Misty`.

> [!NOTE]
> Microsoft sign-in works the same on every system: Mistly shows a code, you type it on microsoft.com/link in your browser. See [Accounts](/docs/accounts).

## Nothing else to install

The program (`Misty.exe` on Windows, `Mistly Launcher.app` on macOS, `Misty` on Linux) contains everything it needs: fonts, translations and images. Java is downloaded automatically when a Minecraft version needs it.

## Uninstall

- **Installer:** uninstall Mistly from **Settings → Apps → Installed apps** in Windows. Your game data (versions, profiles, worlds) is kept unless you ask for it to be deleted.
- **Portable:** delete the extracted folder.
- **macOS:** open Mistly Setup again and choose to uninstall, or move **Mistly Launcher** from **Applications** to the Trash.
- **Linux:** run `Mistly-Setup` again and choose to uninstall. For the archive, delete the extracted folder and the menu entry `~/.local/share/applications/mistly.desktop`.

To erase **all** game data as well, use **Delete everything** in **Settings → Downloads** before uninstalling, or delete the data folder yourself (`%LOCALAPPDATA%\Mistly` on Windows, `~/Library/Application Support/Mistly` on macOS, `~/.local/share/Mistly` on Linux).

> [!WARNING]
> Deleting the data folder also deletes the worlds of every profile. Back up the `saves` folders you want to keep first.
