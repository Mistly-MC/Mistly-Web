+++
title = "Mods, packs et shaders"
description = "Trouve du contenu sur Modrinth ou CurseForge, installe-le avec ses dépendances et gère ce que contient un profil."
section = "play"
+++

Le contenu s'installe par [profil](/docs/profiles). Utilise **Découvrir** pour trouver du contenu, et la page du profil pour gérer ce qui est installé.

## Découvrir

1. Ouvre **Découvrir** dans la barre du haut, ou depuis un profil pour installer directement dedans.
2. Choisis la plateforme : **Modrinth** ou **CurseForge**.
3. Choisis le type : mods, modpacks, packs de ressources, datapacks, shaders ou maps.
4. Cherche, et trie par pertinence, téléchargements, popularité, plus récents, mis à jour, en vedette ou nom.
5. Clique sur **Installer**.

Les résultats sont filtrés pour rester **compatibles** avec la version et le mod loader du profil. Quand un mod a besoin d'autres mods, Mistly installe aussi ses **dépendances** et t'indique combien.

> [!NOTE]
> Les mods ont besoin d'un mod loader. Sur un profil Vanilla ou OptiFine, Mistly te demande d'abord de choisir un loader. Voir [Versions et mod loaders](/docs/versions-and-loaders).

### Datapacks

Les datapacks s'installent **dans un monde**. Mistly te demande lequel utiliser. Si le profil n'a encore aucun monde, lance-le une fois, crée un monde, puis reviens.

### Shaders

Les shaders ont besoin d'OptiFine, ou du mod Iris (Fabric, NeoForge) ou Oculus (Forge). S'il manque, Mistly propose de l'installer avec le shader. Voir [Shaders](/docs/versions-and-loaders#shaders).

## Contenu

La page d'un profil liste tout ce qui y est installé, avec un champ de filtre, un bouton de tri (nom, client ou serveur, activés d'abord…) et des filtres par type. Pour chaque élément, tu peux :

- **cliquer dessus** pour ouvrir sa fiche : description, auteurs, version, nom du fichier et sa page Modrinth ou CurseForge ;
- l'**activer ou le désactiver** : le fichier est renommé avec l'extension `.disabled` et le jeu l'ignore ;
- le **mettre à jour**, ou **Changer de version** pour revenir à une plus ancienne ou essayer une bêta ;
- le **supprimer**.

**Tout mettre à jour** met à jour tous les fichiers d'un coup, après confirmation. Sélectionne plusieurs éléments pour les activer, les désactiver, les mettre à jour ou les supprimer ensemble.

> [!WARNING]
> Dans un modpack, une version plus récente d'un mod peut casser le pack. Mets plutôt à jour le modpack lui-même.

Les fichiers que tu as ajoutés à la main dans les dossiers apparaissent tout de suite, sans rouvrir le profil. Ils sont aussi identifiés, grâce à leur hash sur Modrinth ou leur empreinte sur CurseForge : ils s'affichent avec leur vrai nom.

## Hotwire

[Hotwire](https://modrinth.com/mod/irenehotwire) est un mod d'**Irene (Moonshee)** qui ajoute, retire et met à jour des mods pendant la partie, sans redémarrer. Son code est sur [GitHub](https://github.com/dearIrene/hotwire-public).

1. Ouvre **Paramètres → Jeu** et active **Hotwire**. Il est désactivé de base.
2. Lance une partie sur Fabric 1.21.1 ou plus, avec [Mistly Client](/docs/mistly-client).
3. En jeu, appuie sur **H**.

Mistly ne contient pas Hotwire : il télécharge le fichier officiel, sans le modifier, depuis Modrinth au lancement de la partie.

> [!NOTE]
> L'option est pour l'instant dans la version Dev du launcher (voir [Canaux de mise à jour](/docs/updates#canaux-de-mise-à-jour)). Hotwire est en bêta : certains mods peuvent mal réagir.

### L'accord d'Irene

La licence de Hotwire demande un accord écrit aux clients Minecraft. Irene l'a donné le 30 décembre 2026, pour Mistly Launcher seulement : fichier non modifié, pris sur Modrinth, jamais inclus dans Mistly, installé en le disant au joueur, avec un crédit et des liens. Merci Irene !

![Conversation Discord où Irene accepte que Mistly Launcher propose Hotwire, à ces conditions](/assets/hotwire-permission.png)

## CurseForge

Certains auteurs CurseForge n'autorisent pas le téléchargement depuis d'autres applications. Mistly prend alors le fichier sur Modrinth quand il y est, sinon sur le serveur de fichiers de CurseForge, et le vérifie. Tu n'as rien à faire, sauf dans de rares cas : voir [Téléchargements manuels](/docs/modpacks#téléchargements-manuels).
