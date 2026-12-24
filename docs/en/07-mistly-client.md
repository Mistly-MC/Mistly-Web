+++
title = "Mistly Client"
description = "The in-game side of Mistly: a HUD, zoom, clips, PvP options, friends in game and cosmetics the other Mistly players can see."
section = "play"
+++

Mistly Client is a **mod** that brings Mistly into the game, like PvP clients do: a main menu and loading screen in Mistly's style, a HUD you arrange yourself, and the cosmetics of the [Wardrobe](/docs/skins).

It is not built into the launcher: Mistly downloads it the first time a game needs it, and checks for a newer version before you play. A new Mistly Client version reaches you without a launcher update.

## Supported versions

| Mod loader | Minecraft versions |
|---|---|
| **Fabric** | 1.14.4, 1.15.2, 1.16.5, 1.18.2, 1.19.4, 1.20, 1.20.1, 1.20.3 to 1.20.6, 1.21.1, 1.21.8, 1.21.11, 26.1 to 26.4.1 |
| **Forge** | 1.7.10, 1.8.9, 1.12.2 |
| **NeoForge** | 1.21.1, 26.1.2, 26.2 (Mistly adds Sinytra Connector, which runs the mod on NeoForge) |

Some features need a recent version of the game. When one does not fit yours, only that feature is turned off.

## Play with Mistly Client

Two ways:

- **From Home.** Pick **Mistly Client** at the top left, click the version to choose another one, then **Play**.
- **In a profile.** On a profile with a supported version and loader, tick **Mistly Client**. Ticked, the mod is added to the profile; unticked, it is removed. Each profile keeps its own choice.

**Settings → Game → Mistly Client ticked by default** chooses whether the box starts ticked on new profiles.

## Optimization pack

Profiles with Mistly Client also get performance mods, in the version made for your Minecraft: Sodium, Iris (shaders), Lithium, FerriteCore, EntityCulling, ImmediatelyFast and ModernFix. On 1.7.10, 1.8.9 and 1.12.2, the pack is built around OptiFine and FoamFix.

- Modpacks do not get it, since they bring their own optimizations. A switch on the profile's page turns it on or off for each profile.
- A mod you already have is never replaced.
- To turn it off everywhere: **Settings → Game → Optimization pack**.

## In game

### Menus

The main menu shows the usual entries and your character in 3D with what you wear. **Change account**, above your character, switches between the accounts of the launcher without restarting the game (Minecraft 26.1 and later, with the launcher open). The Mistly menu can be turned off, and back on from the classic menu.

### HUD

Press **Right Shift** in game to arrange the HUD: drag a module to move it, click it to turn it on or off, scroll to resize it, right-click to reset it. Modules with their own options have a gear in the Mistly settings.

| Module | What it shows |
|---|---|
| FPS, RAM, coordinates, clock | The basics |
| Ping and server | Your ping, coloured by latency, and the address you play on |
| CPS and keystrokes | Clicks per second and the keys you press |
| Armor, effects, saturation | Your armor and its durability, your potion effects with their time left, your food |
| Totems and potions | How many you have left |
| Reach, combo, kills | The distance of your last hit, the hits you land in a row, your kills in the current game |
| Mini-map | The map around you |
| Music | The song playing on your PC, read from Windows. Nothing to sign in to |

**Presets** save all your settings and your HUD in 5 slots.

### Keys

| Key | Action |
|---|---|
| Right Shift | HUD editor |
| `C` (hold) | Zoom; the mouse wheel zooms more or less |
| `B` (hold) | Emote wheel |
| `F8` | Save a clip |
| `R` | Mistly conversations: answer the last message |

You can change them all in Options → Controls, and give one to Fullbright.

### Clips

Turned on in the Mistly settings, **Clips** keeps the last seconds of the game. `F8` saves them as a video in `Videos/Mistly`. The first time, Mistly downloads the video encoder (FFmpeg). Length, quality and sound are up to you.

### PvP and visuals

- **PvP**: low fire, low shield, short swords, kill sound, TNT countdown, crystal optimizer, hit particles.
- **Visuals**: fullbright, motion blur, hitboxes, chunk borders, colour of the enchantment glint, 2D or lying dropped items, shulker box preview.
- **Servers**: Auto GG, server list in columns, hidden leaderboard, coloured connection bars.

### Wardrobe and emotes

Equip your cosmetics in game: what you wear is the same in the launcher. The emote wheel plays an animation the other Mistly players see. **Piggyback** lets another Mistly player ride on your back (Minecraft 1.21.2 and later).

### Friends in game

Read and answer your [friends](/docs/friends)' messages without leaving the game. The pause menu lists the Mistly players on the same server, to add them. **Show my server** and **Visible to others** choose what they see of you.

### Achievements

Your Minecraft advancements, gathered across every version you play with Mistly Client (1.16.5 and above). For each one, you see in which versions you got it, when and where. An advancement does not count if you got it in creative or spectator, in a flat world, on peaceful, with a cheat mod, or after a command that gives it.

## The Mistly network

To show your cosmetics and the Mistly cloud next to your name to the other Mistly players, the game proves your Microsoft account to the Mistly site the same way it does when it joins a server. Your Minecraft token never leaves the game. Offline accounts linked to a [Mist ID](/docs/mist-id) are on the network too.

**Mistly network**, in the in-game Mistly settings, turns this off: nothing is sent and nothing is fetched.

## Good to know

- **Settings → About → Mistly Client updates** chooses the channel: main release, beta or dev build.
- At each start, Mistly keeps only the newest Mistly Client file for the Minecraft version and deletes the older ones.
- If a game crashes, the crash window can turn off Mistly Client or the optimization pack for that profile. See [Troubleshooting](/docs/troubleshooting).
