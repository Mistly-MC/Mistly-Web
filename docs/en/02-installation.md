+++
title = "Installation"
description = "Installer, portable version or Linux archive: how to install Mistly, where it goes and how to uninstall it."
section = "start"
+++

Mistly comes in three forms: an installer and a portable version for Windows, and an archive for Linux. All are available on the [download page](/#download) and in the [GitHub releases](https://github.com/Mistly-MC/Mistly-Launcher/releases), and all update themselves.

## Installer (recommended)

1. Download `Mistly-Setup-<version>.exe` (or, in PowerShell: `irm https://mistly.cc/install.ps1 | iex`).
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

Since it always downloads the newest version, an old copy of the installer still installs the latest Mistly. Run it again on a PC where Mistly is installed to **update**, **repair**, switch channel or **uninstall**.

> [!TIP]
> Windows does not let programs pin themselves to the taskbar. To pin Mistly, right-click it in the Start menu and choose **Pin to taskbar**.

> [!NOTE]
> `Misty.exe` and the installer are signed, but with a self-signed certificate for now: Windows SmartScreen may still show a warning the first time.

## Portable version

1. Download `Misty-<version>.zip` (the portable version has no installer: it starts on the version you downloaded).
2. Extract it wherever you like, for example on a USB drive.
3. Run `Misty-<version>\Misty.exe`.

Nothing is installed in Windows. The game data still goes to `%LOCALAPPDATA%\Misty` on the PC you play on. See [Files and folders](/docs/files-and-folders).

> [!TIP]
> Both versions use the same data folder: you can switch from one to the other without losing your profiles, worlds or settings.

## Linux

Mistly runs on Linux x86_64 with glibc 2.35 or newer: Ubuntu 22.04, Debian 12, Fedora 36 and later, and the distributions based on them.

1. Download `Misty-<version>-linux-x86_64.tar.gz`.
2. Extract it where you want to keep it, for example with `tar -xzf Misty-<version>-linux-x86_64.tar.gz`.
3. Run `Misty-<version>/Misty`.

On its first start, Mistly adds itself to your applications menu. Game data goes to `~/.local/share/Misty`.

What it needs:

- **GTK 3**, for the file dialogs (installed on most desktops);
- **a keyring** (GNOME Keyring or KWallet) to keep your Microsoft sign-in between sessions.

Or install it in one command, which downloads the latest archive into `~/.local/share/Mistly-Launcher` and starts Mistly (it then adds itself to your menu):

```sh
curl -fsSL https://mistly.cc/install.sh | sh
```

> [!NOTE]
> Microsoft sign-in works the same on Linux and Windows: Mistly shows a code, you type it on microsoft.com/link in your browser. See [Accounts](/docs/accounts).

## Nothing else to install

The program (`Misty.exe` on Windows, `Misty` on Linux) contains everything it needs: fonts, translations and images. Java is downloaded automatically when a Minecraft version needs it.

## Uninstall

- **Installer:** uninstall Mistly from **Settings → Apps → Installed apps** in Windows. Your game data (versions, profiles, worlds) is kept unless you ask for it to be deleted.
- **Portable:** delete the extracted folder.
- **Linux:** delete the extracted folder and the menu entry `~/.local/share/applications/mistly.desktop`.

To erase **all** game data as well, use **Delete everything** in **Settings → Resources** before uninstalling, or delete the data folder yourself (`%LOCALAPPDATA%\Misty` on Windows, `~/.local/share/Misty` on Linux).

> [!WARNING]
> Deleting the data folder also deletes the worlds of every profile. Back up the `saves` folders you want to keep first.
