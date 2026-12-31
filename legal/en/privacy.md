+++
title = "Privacy policy"
description = "What the Mistly website and launcher send, what we keep, for how long, and your rights."
updated = "2026-12-31"
+++

Mistly does not make you create any account (the Mist ID is optional), and has no ads and no analytics tools. We collect as little as possible, and this page details each case. In short: with a Microsoft account, your **Minecraft profile and online status** are sent to the Mistly network (visible to your friends and to the Mistly team), even without telemetry; your **logs and crashes are never sent without your consent**.

## Data controller

The Mistly team, reachable at [hi@mistly.cc](mailto:hi@mistly.cc), on [Discord](https://discord.mistly.cc) or on [GitHub](https://github.com/Mistly-MC/Mistly-Launcher/issues). See the [legal notice](/legal).

## When you visit the website

- **IP address**: the site does not record it. It is only used, in memory and for one minute to one hour, to limit the number of requests and block abuse.
- **Cloudflare and the host** receive, as for any website, technical connection data (IP address, browser, requested page) to run and protect the site, under their own policies.
- **No third-party service is loaded in your browser**: fonts, scripts and images come from the site itself.

### Cookies

The site only uses cookies needed for a feature you use, and no tracking cookies. A small message tells you so on your first visit:

| Cookie | Purpose | Lifetime |
| --- | --- | --- |
| `mistly-lang` | Remember the chosen language | 1 year |
| `mistly-theme` | Remember the chosen theme (light or dark) | 1 year |
| `misty-player` | Remember the username entered in the shop | 1 year |
| `mistly_bugs` | Keep you signed in to report bugs | 7 days |
| `mistly_bugs_state` | Protect that sign-in while it happens | 10 minutes |
| `mistly-cookies` | Stop showing the message about cookies | 1 year |

You can delete them at any time from your browser.

### Shop

The Minecraft username entered in the shop is sent to **Mojang's API** (and, if it does not answer, to **mc-heads.net**) to fetch the skin and cape. The result is kept in memory for about ten minutes. No purchase is possible for now.

## In the Mistly launcher

### Updates and player count

- The launcher asks the site whether a new version exists.
- While Mistly is open, it sends an anonymous sign of life every minute: an **identifier of your PC that changes every day** (drawn at random, unrelated to your account; two launchers open on the same PC count once) and whether a game is running. It feeds the number of open launchers shown on the site. Only numbers are written (the highest of each day): the site forgets the identifier after 3 minutes.

### Telemetry (only if you accept it)

On first launch, Mistly asks whether you accept anonymous telemetry; you can change your mind at any time in the settings. If you accept, the launcher sends:

- an **installation identifier** drawn at random, unrelated to your account;
- the Mistly version, the Windows version, the amount of RAM and the language;
- events: start, game launched, game ended or crashed, update;
- after a crash, the **last lines of the game console**, cleaned up (home folder, username and tokens removed). A crash whose cause the launcher recognizes (incompatible mods, Java, memory…) is only explained to you, not sent.

Never your account, password or email address. This data is **kept for 90 days**, then deleted. A summary of the previous day's numbers and crash reports are sent to a private Discord channel of the team.

### Log reports

The console's "Send logs" button sends, at your request, the last lines of the console cleaned up the same way, even without telemetry. You get a code to give on Discord so the team can find the report. Reports are **kept for 90 days** and forwarded to the team's private Discord channel.

### Mistly Client (in game)

Mistly Client, the launcher's in-game mod, lets Mistly players recognize each other (Mistly badge, capes, elytra and hats). It is on by default and can be turned off in the launcher settings. When it is on:

- your account is verified the way a Minecraft server does it: your **username** is checked with **Mojang**, which returns your Minecraft **UUID** to us. Your Minecraft token never leaves your game;
- the game sends a sign of life every minute with the **Mistly cosmetics you wear**;
- your profile (UUID, username, date of first sign-in, also used for the "early player" cape kept for the first players) is kept as described in "Mistly network" below. Never your IP address;
- it asks which players around you use Mistly (their UUIDs, 100 at most). These lists are not kept.

The rest stays in memory: a player is forgotten 3 minutes after their last sign of life, a login after one hour of inactivity. Offline accounts cannot be verified and are not shown to others.

### Mistly network: profile and online status

With a Microsoft account, the launcher and Mistly Client connect to the Mistly network (friends, private messages, cosmetics). Your account is proven the way a Minecraft server does it (your Minecraft token only goes to Mojang). This works **even if you decline telemetry**, and the site then receives:

- your **Minecraft profile**: UUID and username (the skin comes from Mojang);
- your **online status**: launcher open and the page shown (home, servers, friends…), or in game with Mistly Client and the cosmetics you wear;
- the **dates of your first and last sign-in**, and the number of sign-ins.

This profile and status are visible to your friends and to **the Mistly team**, in its dashboard (player support, cosmetics, fighting abuse and bans). The online status stays in memory and is forgotten 3 minutes after the last sign of life; the profile is kept as long as you use Mistly, and you can ask for it to be deleted (see "Your rights").

The network also keeps your **friends** (UUIDs and dates, as long as the friendship exists; an unanswered request is forgotten after 30 days) and your **private messages** (200 at most per conversation, forgotten after 30 days, erased if the friendship is removed).

If you **open your single player world** to other players with Mistly Client, it stays on your PC. The game goes through a relay of ours (`relay.mistly.cc`), encrypted by Minecraft between you and your guests: we cannot read it. For a guest with an offline account (linked to a Mist ID), Minecraft does not encrypt: their game is encrypted up to the relay, then from the relay to you, and the relay passes it on without reading or keeping it. While the world is open, the relay keeps in memory your account, the game version, who can come in and who is playing; it writes nothing and forgets everything once the world is closed. Your guests do not see your IP address.

Mistly Client also keeps your **achievements** there: the Minecraft advancements got with Mistly, and for each one the version, the date and the place (the name of your singleplayer world or the server's address). Only you see them, in game; they are kept as long as you use Mistly, or until you ask for deletion.

**Never collected without your consent**: the game logs and console, crashes, and your PC's information (Windows version, RAM). They are only sent with telemetry accepted or when you click "Send logs". Offline accounts do not connect to the Mistly network.

### Reviews ("What can we improve?")

The launcher sometimes asks what you think of Mistly. Only if you click **Submit**, the site receives your **rating** (1 to 5 stars), your **comment** if you wrote one, the launcher version and language, and the launcher's random installation ID (the same as telemetry, with no link to your account). With a Microsoft account connected to the Mistly network, the review is also linked to your Minecraft profile, so that you only have **one review**: a new one replaces the old. Reviews are only read by the Mistly team, in its dashboard, and kept until you ask for them to be deleted. "Don't show again" sends nothing.

### Microsoft account

Signing in to your Microsoft account happens directly between the launcher and Microsoft. The site receives nothing from it.

## Mist ID (id.mistly.cc)

The Mist ID is the Mistly account, and it is **optional**. It mainly gives offline Minecraft accounts the Mistly network (friends, messages, online status), and lets us ban a cheater or a harasser for good. It is run by a service separate from the website, on `id.mistly.cc`.

- You sign in with **Google** (`openid` permission: only an account identifier) or **Discord** (`identify` permission: identifier and username). We receive neither your password, nor your email address, nor your real name; no Google or Discord token is kept.
- **Captcha**: when you sign in, when you allow an application and before some changes (name, offline username, linked account, review), `id.mistly.cc` loads **Cloudflare Turnstile** to block bots. Cloudflare then receives your IP address and technical data about your browser, under its [privacy policy](https://www.cloudflare.com/privacypolicy/). The "Report bug" form on `mistly.cc` loads it too, once you are signed in. It is not loaded on any other page.
- We keep: the Mist ID identifier, the display name and the username (you can change both), the identifier of the linked Google or Discord account, the offline Minecraft usernames you link to it (3 at most) and, if you sign in to your Mist ID in the launcher with a Microsoft account, that premium Minecraft account (username and UUID, checked with Mojang; 3 at most).
- **Bug reports** (`mistly.cc/report-bug`): you sign in with your Mist ID. The site only keeps, with each report, your Mist ID identifier and display name (and your premium Minecraft username, to show its head); the Mist ID token is checked then forgotten. A session cookie keeps you signed in for 7 days. From `id.mistly.cc` you can also equip or take off your cosmetics: the outfit is kept by `mistly.cc`, like the one chosen in the launcher.
- Launcher sync (only if you turn it on): the launcher's settings and list of profiles (no password or token), 40 KiB at most, to get them back on another computer. Deleted as soon as you turn sync off or delete the Mist ID. Your choice for the launcher's anonymous statistics is kept too.
- The rating given on your first visit to id.mistly.cc (score and text, optional) is sent to mistly.cc, like launcher feedback.
- On your profile, id.mistly.cc shows your skin and your Mistly cosmetics: it asks mistly.cc for them on your behalf, only when you open the page.
- The launcher keeps its sign-in token in your system's vault (Windows Credential Manager, Linux keyring); on the Mist ID side, only its fingerprint is kept.
- From `id.mistly.cc`, you can download your data, sign out all your devices and **delete your Mist ID**. If a Mist ID is banned, a fingerprint of its Google and Discord identifiers is kept, even after deletion, so another one cannot be created.
- To check that an offline username is not a premium account's, it is sent to Mojang.

## Discord verification (Mistly Bot)

On Discord servers that use Mistly Bot, new members are verified through the site:

- the verification link contains the **Discord IDs** of the server, the member and the role to give;
- from inside Discord (Activity), the site asks Discord who you are (`identify` permission: Discord ID and username);
- once the captcha is solved, the site gives you the role and may log the verification in the log channel chosen by the server.

The captcha and its state stay in memory for 10 minutes at most. For each server, the site only keeps its configuration (role to give, log channel, language).

## Legal bases

- **Legitimate interest**: running the website, the launcher, Mistly Client and the Mistly network (friends, online status, cosmetics), and protecting them against abuse.
- **Consent**: telemetry, which you can withdraw at any time in the settings.
- **Your request**: the log reports you send and Discord verification.

## How long

| Data | Lifetime |
| --- | --- |
| IP address (rate limiting) | 1 minute to 1 hour, in memory |
| Anonymous launcher sign of life | 3 minutes, in memory (only daily numbers on disk) |
| Mistly Client | 3 minutes to 1 hour, in memory |
| Mistly network: online status | 3 minutes, in memory |
| Mistly network: profile (UUID, username, sign-in dates) | as long as you use Mistly, or until you ask for deletion |
| Friends | as long as the friendship exists (requests: 30 days) |
| Private messages | 30 days |
| Achievements (advancements got, version, date, place) | as long as you use Mistly, or until you ask for deletion |
| Shop profiles | about 10 minutes, in memory |
| Mist ID (account, linked accounts, offline usernames) | as long as you keep it; erased as soon as you delete it |
| Launcher sign-in to the Mist ID | 60 days without use |
| Verification captcha | 10 minutes, in memory |
| Telemetry and log reports | 90 days |
| Discord server configuration | as long as the server uses Mistly Bot |
| Cookies | 10 minutes to 1 year (see "Cookies") |

## Sharing

We do not sell or rent any data. It only goes through the services needed to run Mistly: the host (netcup, in Germany), Cloudflare, Mojang (account verification and skins), mc-heads.net (skins, as a fallback), GitHub (launcher files), Discord (verification, Mist ID sign-in, the team's private channel) and Google (Mist ID sign-in). Some of these services are located in the United States.

## Your rights

You can ask to access, correct or delete your data, and object to its processing, by writing to us at [hi@mistly.cc](mailto:hi@mistly.cc) or on [Discord](https://discord.mistly.cc). Since telemetry and reports are not linked to any account, give us the installation identifier or the report code so we can find them.

You can also lodge a complaint with the [CNIL](https://www.cnil.fr/en/complaints) or with the data protection authority of your country.

## Changes

This page may change along with Mistly. The date of the last update is shown at the top of the page.
