+++
title = "Modpacks"
description = "Install, import, update and export Modrinth or CurseForge modpacks as ready-to-play profiles."
section = "play"
+++

A modpack is a set of mods and settings put together by its author. Mistly turns it into a new [profile](/docs/profiles), with the right Minecraft version and mod loader (Forge, NeoForge, Fabric or Quilt).

## Install a modpack

1. Open the **Profiles** tab, then click **Install a modpack**.
2. Pick the platform, **Modrinth** or **CurseForge**, and search.
3. Choose the **version** of the modpack you want.
4. Check the summary. Tick **Add Mistly Client to this modpack** if you want it (when the modpack's version and loader support it).
5. Confirm: a new profile is created and its files are downloaded.

Mistly installs the mod loader version the modpack asks for, copies its configuration files and downloads every mod.

## Import a modpack file

Already have a modpack file? Click **Import a modpack** in the Profiles tab, then **From a file**, and pick a Modrinth `.mrpack` or a CurseForge `.zip`. Mistly creates a profile with the name written in the modpack, its mods, its configs and the right mod loader.

If the file is not a modpack, Mistly says so, and a half-created profile is removed when the import fails.

### With a share code

A friend gave you a code? Click **Import a modpack → With a share code** and type it. Mistly installs the same Minecraft version, loader and mods.

### Unknown mods

When a modpack contains mods that are neither on Modrinth nor on CurseForge, Mistly lists them: nothing tells where they come from, and they could contain a virus. **Remove them** is recommended; keep them only if you trust the person who made the pack. Files hosted anywhere else than Modrinth, GitHub, GitLab and CurseForge are skipped.

## Update a modpack

A modpack profile has a button that lists the versions of the modpack (the installed one is marked) and switches to the one you pick. The modpack's mods and configs are replaced; **your worlds, your options and the mods you added yourself are kept**.

An imported file is recognized when the modpack is published on Modrinth or CurseForge, so it can be updated too.

## Export a profile

**Export the modpack**, on a profile's page, saves it as a `.mrpack` file: mods, configs, resource packs, shaders and options, without the worlds. Mistly, the Modrinth App and Prism can import it. Mistly Client goes with it when its box is ticked.

**Share code (24 h)** gives an 8-character code instead, copied for you, that works for 24 hours. Only the list of mods is sent to Mistly, never the files: a mod that is not on Modrinth or CurseForge has to be sent to your friend another way.

> [!NOTE]
> Launch the profile once before exporting it: until then, the mod loader version is not known.

## Manual downloads

They are now rare. When a CurseForge author blocks other apps, Mistly takes the file from **Modrinth** if it is there, otherwise straight from the CurseForge file server, and checks it.

If that server cannot be reached, Mistly opens the download pages in your browser one by one: each download starts by itself, and Mistly moves every file into the profile as soon as it arrives.

## Common errors

| Message | Meaning |
|---|---|
| *This modpack has no published version* | The author has not published a file yet. |
| *The modpack doesn't specify its Minecraft version* | The modpack is incomplete; try another version of it. |
| *Unsupported mod loader* | The modpack uses a loader Mistly does not install. |
