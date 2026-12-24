+++
title = "Troubleshooting"
description = "The most common problems, what they mean and how to fix them. And how to report a bug."
section = "help"
+++

## The version list doesn't load

*Could not load versions* means Mojang's servers could not be reached. Check your Internet connection, then restart Mistly.

## macOS refuses to open Mistly

Mistly is not notarized by Apple yet. Open **System Settings → Privacy & Security** and click **Open Anyway**, once. See [Installation](/docs/installation#open-mistly-the-first-time).

## An old version doesn't start on an Apple silicon Mac

Minecraft versions before 1.19 need Rosetta. Install it with `softwareupdate --install-rosetta` in Terminal, then click **Play** again.

## A mod loader is missing

Mistly only offers the loaders that exist for the chosen version. NeoForge starts at 1.20.1, Fabric and Quilt at 1.14, and LiteLoader stops at 1.12.2. See [Versions and mod loaders](/docs/versions-and-loaders).

## A mod won't install

| Message | What to do |
|---|---|
| *… has no version compatible with …* | The mod does not exist for this version and loader. Try another version of Minecraft or another loader. |
| *… can only be downloaded from the CurseForge website* | Mistly opens the pages and moves the files into the profile by itself. See [Manual downloads](/docs/modpacks#manual-downloads). |
| *Pick a mod loader (Fabric, Forge…) to install mods* | The profile is Vanilla or OptiFine. Create a profile with a mod loader. |
| *Shaders not supported* | Use an OptiFine profile, or install Iris (Fabric, NeoForge) or Oculus (Forge). |

## The game doesn't start or crashes

After a crash, the **The game crashed** window says what happened when Mistly recognizes the cause: incompatible or missing mods, a mod for another version, the same mod twice, not enough memory, graphics drivers… It then offers what can fix it, for example:

- **Disable** the mod in cause, or **Change its version**;
- **Switch to Minecraft …** when a mod needs another version;
- **Disable the optimization pack** or **Disable Mistly Client**, to see whether the problem comes from there.

If that is not enough:

1. Open the [console](/docs/console) and filter on **Errors** to find the line that matters.
2. For the full files, read `logs\latest.log`, or the newest file in `crash-reports\`. See [Files and folders](/docs/files-and-folders#game-logs).
3. If you use many mods, raise the memory in [Settings](/docs/settings#game).
4. Disable the most recently added mods one by one from the profile's page.
5. If the graphics card stopped responding, update its drivers from the NVIDIA, AMD or Intel website and restart the PC.

## Not enough disk space

Mistly stops the download and removes the half-written file. Free up some space with **Settings → Downloads → Manage storage**, then try again.

## Mistly Client or an update won't download

Check [status.mistly.cc](https://status.mistly.cc). If everything works there, check your connection, then your antivirus or firewall.

## "Invalid session" when joining a server

The Microsoft session had expired. Mistly now renews it before a game starts; if it still happens, close the game and click **Play** again.

## Downloads fail

Lower **Simultaneous downloads** in **Settings → Downloads**, then try again.

## A friend doesn't see you online

**Settings → About → Mistly network** says whether the launcher is connected. Press **Reconnect**, or open its logs to see the error. An offline account needs a [Mist ID](/docs/mist-id).

## Microsoft sign-in fails

The message says what is wrong with the account: no Xbox profile, age verification, child account, game not owned… See [Accounts](/docs/accounts#when-sign-in-fails).

## "The game may still be running"

Some files cannot be deleted while Minecraft is open. Close the game, then try again.

## "Request limit reached"

Mojang temporarily limits the number of requests. Mistly shows your last known skin and capes and retries by itself. See [Skin and cosmetics](/docs/skins).

## Get help

The quickest way: in the [console](/docs/console), click **Send to the team** and share the report code on the [Discord server](https://discord.mistly.cc).

## Report a bug

Use the [bug report form](/report-bug), or open an issue on [GitHub](https://github.com/Mistly-MC/Mistly-Launcher/issues), with:

- the Mistly version (Settings → About), or the file made by **Export debug info**;
- the Minecraft version and the mod loader;
- what you did, what you expected and what happened;
- `logs\latest.log` and, after a crash, the report from `crash-reports\`.
