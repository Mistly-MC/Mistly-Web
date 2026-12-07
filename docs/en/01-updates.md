+++
title = "Updates"
description = "How Mistly updates itself, how to check for a new version by hand, and how to get beta versions."
section = "help"
+++

Mistly updates itself from its [GitHub releases](https://github.com/Mistly-MC/Mistly-Launcher/releases), for both the installer and the portable version.

## Automatic updates

When Mistly starts, it checks whether a newer version was released. If so, it shows **Update available** with the new and current version numbers:

- **Update** opens a window with a progress bar (percentage, megabytes downloaded and the source), then unpacks the new version and restarts Mistly.
- **Later** keeps the current version; you will be asked again next time.

The downloaded file is checked before it is installed: its SHA-256 fingerprint and its signature must match the ones published with the release, otherwise it is deleted and nothing changes. After the restart, Mistly shows **Update complete** and removes the old version.

Your data (profiles, worlds, accounts, settings) is not touched by an update.

### When GitHub is down

If GitHub cannot be reached or refuses the request, the update comes from the Mistly website, which keeps a copy of the latest version.

### Shortcuts and pins

Shortcuts (Start menu, desktop, taskbar pins) point to a `Misty.exe` whose path never changes, next to the version folders, and which starts the newest version. They keep working after every update, and older shortcuts are redirected automatically.

## Check by hand

**Settings → Troubleshooting → Updates** shows the installed version and a **Check for updates** button. It tells you whether you are already up to date.

## Update channels

**Settings → Troubleshooting → Launcher updates** chooses which versions Mistly installs when it updates itself:

| Channel | What you get |
|---|---|
| **Main release** | Only the stable versions. Recommended. |
| **Beta** | Also the beta versions: new features first, but they can have bugs. |
| **Dev build** | Every change as soon as it is made, built automatically. For testers: can be unstable. |

The [Windows installer](/docs/installation) asks for the channel too, and saves your choice here. Go back to **Main release** at any time: Mistly then waits for the next stable version, it never installs an older one.

## Mistly Client

[Mistly Client](/docs/mistly-client) has its own releases: the launcher downloads the newest one before a game, without a launcher update.

## What changed?

- In the launcher: the **Release notes** tab lists every version on the left, and the notes of the chosen one on the right, with filters for new features, fixes, the launcher and Mistly Client.
- On this site: the [patch notes](/patch-notes) page shows every release, with its files.

> [!NOTE]
> Mistly never offers to "update" to an older version than the one installed.
