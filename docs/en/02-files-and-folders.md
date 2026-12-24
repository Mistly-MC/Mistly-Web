+++
title = "Files and folders"
description = "Where Mistly stores the game, your profiles, your accounts and its settings."
section = "help"
+++

## The data folder

Everything Mistly downloads or creates goes to **`%LOCALAPPDATA%\Mistly`** on Windows, **`~/Library/Application Support/Mistly`** on macOS and **`~/.local/share/Mistly`** on Linux. On Windows, paste this path into the Explorer address bar to open it; on a Mac, use **Go → Go to Folder** in the Finder. On every system you can use **Settings → Downloads → Mistly folder**.

> [!NOTE]
> Before 0.5.3 this folder was named `Misty`. Mistly renames it at startup; a `Misty` link stays in its place for older versions.

| File / folder | Content |
|---|---|
| `reglages.json` | Settings: last account and version, RAM, language, theme, Rich Presence, last profile… (before 0.4.0: `data.txt`, converted automatically) |
| `listpseudo.txt` | Offline accounts |
| `msa.json` | Signed-in Microsoft accounts (names only: the sign-in tokens are kept in the Windows Credential Manager, the macOS Keychain or the keyring on Linux) |
| `game\` | The game folder of *Quick play*: worlds, screenshots, options, mods |
| `instances\<id>\` | One folder per [profile](/docs/profiles) |
| `versions\`, `libraries\`, `assets\`, Java | The Minecraft installation, shared by every profile |
| `logs\misty\` | Mistly's own log (`launcher.log`) and a log file for each of the last 10 games |

## A profile's folder

Each profile in `instances\<id>\` contains:

| File / folder | Content |
|---|---|
| `instance.json` | The profile's settings: name, version, mod loader… |
| `mods\` | Mods |
| `resourcepacks\` | Resource packs |
| `shaderpacks\` | Shaders |
| `saves\` | Worlds |
| `screenshots\` | Screenshots, also shown in the [Gallery](/docs/gallery) |
| `misty-contenu.json` | What Mistly knows about the installed content |

**Open the profile folder**, on the profile's page, opens it directly.

## Game logs

Minecraft writes its logs in the game folder it runs in (the profile's folder, or `game\` with *Quick play*):

- `logs\latest.log`: the log of the last game;
- `crash-reports\`: one report per crash.

Mistly also keeps its own copies in `logs\misty\` of the data folder. **Settings → About → Logs** opens them, and the [console](/docs/console) shows the logs live.

Attach these files when you [report a problem](/docs/troubleshooting#report-a-bug).

## The application folder

- Installer on Windows: `%LOCALAPPDATA%\Programs\Misty\`, with one `Misty-<version>` folder per installed version and a `Misty.exe` next to them that starts the newest one. Shortcuts point to that `Misty.exe`, so they survive updates.
- macOS: `Mistly Launcher.app` in **Applications**. An update replaces the app.
- Installer on Linux: `~/.local/share/Mistly-Launcher`.
- Portable: wherever you extracted the zip.

> [!TIP]
> On Windows, to give Mistly your own icon, put an `Icon.ico` file next to `Misty.exe`.
