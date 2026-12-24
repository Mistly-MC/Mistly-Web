+++
title = "Accounts"
description = "Sign in with one or several Microsoft accounts, or play with offline accounts."
section = "play"
+++

Mistly supports two kinds of accounts. Both sit in a single list, in **Settings → Account** and in the menu under your head at the top right of the window. A [Mist ID](/docs/mist-id), your Mistly account, can link them together.

## Microsoft accounts

A Microsoft account that owns **Minecraft: Java Edition** is needed to join online servers, to change your [skin and capes](/docs/skins) and to be seen by the other [Mistly Client](/docs/mistly-client) players.

1. In **Settings → Account**, click **Sign in with Microsoft** (or **Add a Microsoft account** in the account menu).
2. Mistly shows a short code. Click **Copy the code and open the page**: microsoft.com/link opens in your browser. Paste the code and sign in as you would on the web (you type your password at Microsoft, never in Mistly). Mistly connects as soon as you are signed in.

   Microsoft may say *Minecraft for Nintendo Switch*: that's normal, it's the Minecraft sign-in Mistly uses; your Java account is the one signed in.
3. Once signed in, the account shows in the list with your skin's head.

You can add **several Microsoft accounts** and switch between them. **Forget this account** removes one account without touching the others.

> [!NOTE]
> **Full sign-out**, in **Settings → Account**, also forgets the account cached on this PC. Use it on a shared computer.

If the launcher stays open for a long time, Mistly renews the Microsoft session before a game starts, so joining a server does not fail with *Invalid session*.

### When sign-in fails

| Message | What to do |
|---|---|
| *This Microsoft account has no Xbox profile* | Sign in once on minecraft.net to create the profile. |
| *Xbox Live is not available in this account's country* | The account's country does not allow Xbox Live. |
| *This account must first be age-verified on xbox.com* | Complete the age verification on xbox.com. |
| *This is a child account* | An adult must add the account to a Microsoft family. |
| *This account does not own Minecraft Java Edition* | Buy the game, or sign in with the account that owns it. |

## Offline accounts

Offline accounts are usernames you can play with without a Microsoft account. In **Settings → Account**, type a username in the field under the list and click **Add**.

With a [Mist ID](/docs/mist-id), an offline account also gets [friends](/docs/friends), messages and cosmetics seen in game. Its username is then reserved for you, 3 at most.

> [!WARNING]
> Servers that check accounts (most public servers) refuse offline accounts. Offline accounts are meant for single player, LAN worlds and servers that accept them.

## Several games, several accounts

Each game keeps the account that was selected when you clicked **Play**, even if you switch accounts while it downloads. Pick an account, play, pick another one, play again: both games run side by side.

- **Settings → Account → Ask which account to use at launch** shows your accounts before each game.
- With [Mistly Client](/docs/mistly-client) on Minecraft 26.1 and later, **Change account** on the game's main menu switches without a restart.

## Where accounts are stored

- Microsoft accounts: `msa.json` (names only: the sign-in tokens are in the Windows Credential Manager, the macOS Keychain or the keyring on Linux)
- Offline accounts: `listpseudo.txt`

Both are in `%LOCALAPPDATA%\Mistly`. See [Files and folders](/docs/files-and-folders).
