+++
title = "Présentation de Mistly"
description = "Un launcher Minecraft : Java Edition léger pour Windows et Linux, écrit en Rust. Ce qu'il fait, et ce qu'il ne fait pas."
section = "start"
+++

Mistly est un launcher gratuit pour **Minecraft : Java Edition** sur Windows et Linux. Il télécharge le jeu depuis les serveurs officiels de Mojang, gère tes profils et tes mods, et lance Minecraft avec les bons réglages. Il est écrit en [Rust](https://www.rust-lang.org/) avec une interface [Slint](https://slint.dev) : un seul programme (`Misty.exe` sous Windows, `Misty` sous Linux), rien d'autre à installer.

## En une minute

- **Toutes les versions.** Les releases et, sur demande, les snapshots, bêtas, alphas et versions Indev.
- **Des mod loaders en un clic.** Forge, NeoForge, Fabric, Quilt, OptiFine et LiteLoader, proposés seulement s'ils existent pour la version choisie. Voir [Versions et mod loaders](/docs/versions-and-loaders).
- **Des profils.** Chaque profil a sa version, son mod loader et son dossier de jeu, tandis que les gros fichiers restent partagés. Voir [Profils](/docs/profiles).
- **Des mods Modrinth et CurseForge.** Recherche, installation avec les dépendances, activation et désactivation. Voir [Mods, packs et shaders](/docs/mods-and-content).
- **Des modpacks.** Les modpacks Modrinth (`.mrpack`) et CurseForge deviennent un profil prêt à jouer. Voir [Modpacks](/docs/modpacks).
- **Skin et cosmétiques.** Change ton skin et tes capes directement depuis le launcher, sur un personnage en 3D. Voir [Skin et cosmétiques](/docs/skins).
- **Mistly Client.** Un client en jeu, facultatif : HUD, zoom, vestiaire et cosmétiques que les autres joueurs Mistly voient. Voir [Mistly Client](/docs/mistly-client).
- **Horizon.** Joue à la réécriture non officielle de Minecraft en Rust depuis le même launcher. Voir [Horizon](/docs/horizon).
- **Console du jeu.** Les logs du jeu en direct, pour une partie ou plusieurs à la fois. Voir [Console du jeu](/docs/console).
- **Éditeur de packs de textures** (expérimental). Dessine les textures pixel par pixel et exporte un pack de ressources. Voir [Éditeur de textures](/docs/texture-editor).
- **Léger.** Le launcher consomme très peu de mémoire et se fait discret pendant une partie : ton PC travaille pour le jeu.

## Configuration requise

- Windows 10 ou 11, 64 bits, ou Linux x86_64 avec glibc 2.35 ou plus récent (Ubuntu 22.04, Debian 12, Fedora 36…).
- Une connexion Internet au premier lancement de chaque version (le jeu, les bibliothèques et Java sont téléchargés une seule fois).
- Un compte Microsoft qui possède Minecraft : Java Edition pour jouer en ligne. Les comptes hors-ligne sont aussi disponibles. Voir [Comptes](/docs/accounts).

Pas besoin d'installer Java : Mistly télécharge auprès de Mojang la version de Java dont chaque version de Minecraft a besoin.

## Langues

L'interface existe en 15 langues : anglais, français, espagnol, italien, portugais, russe, allemand, néerlandais, polonais, turc, ukrainien, coréen, indonésien, chinois (simplifié) et japonais. L'anglais est la langue par défaut ; change-la dans les [Paramètres](/docs/settings), le changement s'applique tout de suite.

## Ce que Mistly n'est pas

- **Pas un produit officiel.** Mistly n'est pas affilié à Mojang Studios ni à Microsoft.
- **Pas un moyen d'avoir Minecraft gratuitement.** Mistly ne contient aucun fichier du jeu. Pour jouer en ligne, il faut un compte qui possède le jeu.
- **Pas (encore) pour macOS.** Mistly fonctionne sous Windows et Linux.

## Licence

Le code de Mistly est public, sous la [licence Misty](https://github.com/Mistly-MC/Mistly-Launcher/blob/main/LICENSE.txt) : libre de l'utiliser, de le modifier, de le partager et d'y contribuer, mais il ne peut pas être vendu.

## Pour la suite

Commence par l'[Installation](/docs/installation), puis le [Premier lancement](/docs/first-launch).
