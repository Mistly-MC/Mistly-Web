+++
title = "Installation"
description = "Installeur Windows et Linux, paquet .msi ou version portable : comment installer Mistly, où il s'installe et comment le désinstaller."
section = "start"
+++

Mistly a un installeur pour Windows et Linux, et une version sans installeur pour chacun. Tout est sur la [page de téléchargement](/#download), et tout se met à jour tout seul.

Ces liens donnent toujours le dernier installeur : [Windows (.exe)](/download/setup), [Windows (.msi)](/download/msi), [Linux](/download/linux).

## Installeur (recommandé)

1. Télécharge [`Mistly-Setup.exe`](/download/setup) (ou, dans PowerShell : `irm https://mistly.cc/install.ps1 | iex`).
2. Lance-le. Il te demande trois choses, un écran chacune :
   - ta **langue** (Mistly Launcher l'utilisera aussi) ;
   - la **version** : **Release** (stable, conseillée), **Bêta** (les nouveautés un peu en avance) ou **Dev build** (chaque changement dès qu'il est fait). La dernière version de chacune vient de mistly.cc ;
   - le **dossier**, et si tu veux un raccourci sur le **bureau** et dans le **menu Démarrer**.
3. Accepte les conditions et clique sur **Installer**. L'installeur télécharge la version choisie, vérifie sa signature, puis l'installe.
4. Clique sur **Lancer Mistly**, ou démarre-le plus tard depuis le menu Démarrer.

Ce que fait l'installeur :

- il installe Mistly dans `%LOCALAPPDATA%\Programs\Misty`, **sans droits administrateur** ;
- il ajoute les raccourcis demandés ;
- il inscrit Mistly dans les **Applications installées** de Windows, pour une désinstallation propre ;
- il enregistre ta langue et ton canal : le launcher démarre dans ta langue et se [met à jour](/docs/updates) sur le canal choisi.

Sous Linux, il installe Mistly dans `~/.local/share/Mistly-Launcher` et l'ajoute au menu des applications.

Comme il télécharge toujours la version la plus récente, une ancienne copie de l'installeur installe quand même le dernier Mistly. Relance-le sur un PC où Mistly est installé pour **mettre à jour**, **réparer**, changer de canal ou **désinstaller**.

### Le paquet .msi

[`Mistly-Setup.msi`](/download/msi) sert aux outils de déploiement et aux PC qui n'acceptent que les paquets Windows Installer. Il place Mistly-Setup sur le PC et l'ouvre : les étapes sont les mêmes. Si tu ne sais pas lequel prendre, prends le `.exe`.

> [!TIP]
> Windows ne laisse pas un programme s'épingler tout seul à la barre des tâches. Pour épingler Mistly, fais un clic droit dessus dans le menu Démarrer, puis **Épingler à la barre des tâches**.

> [!NOTE]
> `Misty.exe` et l'installeur sont signés, mais avec un certificat auto-signé pour l'instant : Windows SmartScreen peut encore afficher un avertissement la première fois.

## Version portable

1. Télécharge [`Misty-<version>.zip`](/download/portable) (la version portable n'a pas d'installeur : elle démarre sur la version téléchargée).
2. Extrais-le où tu veux, par exemple sur une clé USB.
3. Lance `Misty-<version>\Misty.exe`.

Rien n'est installé dans Windows. Les données du jeu vont quand même dans `%LOCALAPPDATA%\Mistly` sur le PC où tu joues. Voir [Fichiers et dossiers](/docs/files-and-folders).

> [!TIP]
> Les deux versions utilisent le même dossier de données : tu peux passer de l'une à l'autre sans perdre tes profils, tes mondes ni tes réglages.

## Linux

Mistly fonctionne sous Linux x86_64 avec glibc 2.35 ou plus récent : Ubuntu 22.04, Debian 12, Fedora 36 et versions suivantes, et les distributions basées dessus.

1. Télécharge [`Mistly-Setup-linux-x86_64.tar.gz`](/download/linux).
2. Extrais-la, puis lance `Mistly-Setup`.
3. Suis les mêmes étapes que sous Windows : langue, version, dossier et raccourcis.

Ce qu'il lui faut :

- **GTK 3**, pour les fenêtres de choix de fichier (déjà installé sur la plupart des bureaux) ;
- **un trousseau** (GNOME Keyring ou KWallet) pour garder ta connexion Microsoft d'une session à l'autre.

### Sans l'installeur

En une commande, qui télécharge la dernière archive dans `~/.local/share/Mistly-Launcher` et démarre Mistly (il s'ajoute ensuite à ton menu) :

```sh
curl -fsSL https://mistly.cc/install.sh | sh
```

Ou télécharge `Misty-<version>-linux-x86_64.tar.gz` dans les [releases GitHub](https://github.com/Mistly-MC/Mistly-Launcher/releases), extrais-la là où tu veux la garder et lance `Misty`.

> [!NOTE]
> La connexion Microsoft est la même sous Linux et sous Windows : Mistly affiche un code, que tu saisis sur microsoft.com/link dans ton navigateur. Voir [Comptes](/docs/accounts).

## Rien d'autre à installer

Le programme (`Misty.exe` sous Windows, `Misty` sous Linux) contient tout ce dont il a besoin : polices, traductions et images. Java est téléchargé automatiquement quand une version de Minecraft en a besoin.

## Désinstaller

- **Installeur :** désinstalle Mistly depuis **Paramètres → Applications → Applications installées** dans Windows. Tes données de jeu (versions, profils, mondes) sont gardées, sauf si tu demandes leur suppression.
- **Portable :** supprime le dossier extrait.
- **Linux :** relance `Mistly-Setup` et choisis de désinstaller. Pour l'archive, supprime le dossier extrait et l'entrée du menu `~/.local/share/applications/mistly.desktop`.

Pour effacer aussi **toutes** les données de jeu, utilise **Tout supprimer** dans **Paramètres → Téléchargements** avant de désinstaller, ou supprime toi-même le dossier de données (`%LOCALAPPDATA%\Mistly` sous Windows, `~/.local/share/Mistly` sous Linux).

> [!WARNING]
> Supprimer le dossier de données supprime aussi les mondes de tous les profils. Sauvegarde d'abord les dossiers `saves` que tu veux garder.
