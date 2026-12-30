+++
title = "Mods, packs and shaders"
description = "Find content on Modrinth or CurseForge, install it with its dependencies and manage what a profile contains."
section = "play"
+++

Content is installed per [profile](/docs/profiles). Use **Discover** to find content, and the profile's page to manage what is installed.

## Discover

1. Open **Discover** in the top bar, or from a profile to install straight into it.
2. Choose the platform: **Modrinth** or **CurseForge**.
3. Choose the type: mods, modpacks, resource packs, datapacks, shaders or maps.
4. Search, and sort by relevance, downloads, popularity, newest, recently updated, featured or name.
5. Click **Install**.

Results are filtered to stay **compatible** with the profile's version and mod loader. When a mod needs other mods, Mistly installs its **dependencies** too and tells you how many.

> [!NOTE]
> Mods need a mod loader. On a Vanilla or OptiFine profile, Mistly asks you to pick a loader first. See [Versions and mod loaders](/docs/versions-and-loaders).

### Datapacks

Datapacks are installed **into a world**. Mistly asks which world to use. If the profile has no world yet, launch it once, create a world, then come back.

### Shaders

Shaders need OptiFine, or the Iris (Fabric, NeoForge) or Oculus (Forge) mod. If it is missing, Mistly offers to install it with the shader. See [Shaders](/docs/versions-and-loaders#shaders).

## Content

A profile's page lists everything installed in it, with a filter field, a sort button (name, client or server, enabled first…) and filters by type. For each item you can:

- **click it** to open its card: description, authors, version, file name and its Modrinth or CurseForge page;
- **enable or disable** it: the file is renamed with a `.disabled` extension and the game ignores it;
- **update** it, or **Change version** to go back to an older one or try a beta;
- **delete** it.

**Update all** updates every file at once, after asking you. Select several items to enable, disable, update or delete them together.

> [!WARNING]
> In a modpack, a newer version of a mod can break the pack. Update the modpack itself instead.

Files you added to the folders by hand show up right away, without reopening the profile. They are identified too, by their hash on Modrinth or their fingerprint on CurseForge, so they show with their real name.

## Hotwire

[Hotwire](https://modrinth.com/mod/irenehotwire) is a mod by **Irene (Moonshee)** that adds, removes and updates mods while you play, without restarting. Its code is on [GitHub](https://github.com/dearIrene/hotwire-public).

1. Open **Settings → Game** and turn on **Hotwire**. It is off by default.
2. Start a game on Fabric 1.21.1 or later, with [Mistly Client](/docs/mistly-client).
3. In game, press **H**.

Mistly does not contain Hotwire: it downloads the official file, unmodified, from Modrinth when the game starts.

> [!NOTE]
> For now, the option is in the launcher's Dev build (see [Update channels](/docs/updates#update-channels)). Hotwire is in beta: some mods may misbehave.

### Irene's permission

Hotwire's license asks Minecraft clients for written permission. Irene gave it on December 30, 2026, for Mistly Launcher only: an unmodified file, taken from Modrinth, never bundled with Mistly, installed with the player's knowledge, with credit and links. Thank you Irene!

![Discord conversation where Irene agrees to Mistly Launcher offering Hotwire, on these terms](/assets/hotwire-permission.png)

## CurseForge

Some CurseForge authors do not allow downloads from other apps. Mistly then takes the file from Modrinth when it is there, otherwise from the CurseForge file server, and checks it. You have nothing to do, except in rare cases: see [Manual downloads](/docs/modpacks#manual-downloads).
