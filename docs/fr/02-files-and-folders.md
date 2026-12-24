+++
title = "Fichiers et dossiers"
description = "Où Mistly range le jeu, tes profils, tes comptes et ses réglages."
section = "help"
+++

## Le dossier de données

Tout ce que Mistly télécharge ou crée va dans **`%LOCALAPPDATA%\Mistly`** sous Windows, **`~/Library/Application Support/Mistly`** sous macOS et **`~/.local/share/Mistly`** sous Linux. Sous Windows, colle ce chemin dans la barre d'adresse de l'Explorateur pour l'ouvrir ; sur un Mac, utilise **Aller → Aller au dossier** dans le Finder. Sur tous les systèmes, tu peux utiliser **Paramètres → Téléchargements → Dossier de Mistly**.

> [!NOTE]
> Avant la 0.5.3, ce dossier s'appelait `Misty`. Mistly le renomme au démarrage ; un lien `Misty` reste à sa place pour les anciennes versions.

| Fichier / dossier | Contenu |
|---|---|
| `reglages.json` | Réglages : dernier compte et dernière version, RAM, langue, thème, Rich Presence, dernier profil… (avant 0.4.0 : `data.txt`, converti automatiquement) |
| `listpseudo.txt` | Comptes hors-ligne |
| `msa.json` | Comptes Microsoft connectés (les noms seulement : les jetons de connexion sont gardés dans le Gestionnaire d'identification de Windows, le Trousseau de macOS ou le trousseau sous Linux) |
| `game\` | Le dossier de jeu du *Jeu rapide* : mondes, captures, options, mods |
| `instances\<id>\` | Un dossier par [profil](/docs/profiles) |
| `versions\`, `libraries\`, `assets\`, Java | L'installation de Minecraft, partagée par tous les profils |
| `logs\misty\` | Le journal de Mistly (`launcher.log`) et un fichier de log pour chacune des 10 dernières parties |

## Le dossier d'un profil

Chaque profil de `instances\<id>\` contient :

| Fichier / dossier | Contenu |
|---|---|
| `instance.json` | Les réglages du profil : nom, version, mod loader… |
| `mods\` | Mods |
| `resourcepacks\` | Packs de ressources |
| `shaderpacks\` | Shaders |
| `saves\` | Mondes |
| `screenshots\` | Captures, visibles aussi dans la [Galerie](/docs/gallery) |
| `misty-contenu.json` | Ce que Mistly sait du contenu installé |

**Ouvrir le dossier du profil**, sur la page du profil, l'ouvre directement.

## Les journaux du jeu

Minecraft écrit ses journaux dans le dossier de jeu utilisé (celui du profil, ou `game\` en *Jeu rapide*) :

- `logs\latest.log` : le journal de la dernière partie ;
- `crash-reports\` : un rapport par plantage.

Mistly garde aussi ses propres copies dans `logs\misty\` du dossier de données. **Paramètres → À propos → Journaux** les ouvre, et la [console](/docs/console) affiche les logs en direct.

Joins ces fichiers quand tu [signales un problème](/docs/troubleshooting#signaler-un-bug).

## Le dossier de l'application

- Installeur sous Windows : `%LOCALAPPDATA%\Programs\Misty\`, avec un dossier `Misty-<version>` par version installée et, à côté, un `Misty.exe` qui lance la plus récente. Les raccourcis pointent vers ce `Misty.exe` : ils survivent donc aux mises à jour.
- macOS : `Mistly Launcher.app` dans **Applications**. Une mise à jour remplace l'application.
- Installeur sous Linux : `~/.local/share/Mistly-Launcher`.
- Portable : là où tu as extrait le zip.

> [!TIP]
> Sous Windows, pour donner ta propre icône à Mistly, place un fichier `Icon.ico` à côté de `Misty.exe`.
