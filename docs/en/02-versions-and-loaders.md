+++
title = "Versions and mod loaders"
description = "The version picker, which Minecraft versions Mistly shows, and which mod loaders it offers for each of them."
section = "play"
+++

## The version picker

On **Home**, pick **Java** at the top left, then click the version next to **Play**.

- **Versions** shows one line per update (26.x, 1.21, 1.20…) with its versions as chips. A search field finds a version, and filters show **Releases**, **Snapshots** (test versions of the next release), **Betas** and **Alphas** (the very first versions of the game).
- Pick a version to see the **mod loaders** that exist for it.
- **Profiles** picks one of your [profiles](/docs/profiles) instead, which has its own version.
- The button at the bottom says what you are about to pick. Nothing changes until you click it.

[Mistly Client](/docs/mistly-client) and [Horizon](/docs/horizon) have their own list: pick them at the top left of Home first.

## Mod loaders

A mod loader is what lets Minecraft load mods. When you pick a version, Mistly asks each loader whether it exists for that version, and only shows the ones that do. *Vanilla* (no loader) is always available.

| Loader | Minecraft versions | Notes |
|---|---|---|
| Forge | 1.7.10 and later | The historical loader, a huge mod library. |
| NeoForge | 1.20.1 and later | Fork of Forge for recent versions. |
| Fabric | 1.14 and later | Light and quick to update. |
| Quilt | 1.14 and later | Fork of Fabric; Quilt profiles also load Fabric mods. |
| OptiFine | 1.7.2 and later | Performance and shaders. Does not install other mods. |
| LiteLoader | 1.5.2 to 1.12.2 | For older versions. |

These ranges are a first filter: a loader may still be missing for a given version if it was never released for it. For Quilt, Mistly picks the latest stable loader and skips beta builds.

> [!NOTE]
> Mods can only be installed on a profile with a mod loader (Forge, NeoForge, Fabric, Quilt or LiteLoader). Vanilla and OptiFine profiles accept resource packs, datapacks and, for OptiFine, shaders.

## Shaders

Minecraft cannot load shaders by itself. Mistly tells you what is needed when you install a shader:

- **OptiFine** loads shaders directly;
- with **Fabric** or **NeoForge**, the **Iris** mod is needed;
- with **Forge**, the **Oculus** mod is needed.

When the required mod is missing, Mistly offers to install it with the shader.

## What gets downloaded

The first launch of a version downloads the game, its libraries and assets, and the Java version it needs. The loader is installed on top. Everything is shared between profiles, so each version is downloaded only once. **Cancel** stops a download in progress. If the disk is full, Mistly says so and removes the half-written file.
