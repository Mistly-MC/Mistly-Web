+++
title = "Mises à jour"
description = "Comment Mistly se met à jour tout seul, comment vérifier à la main, et comment recevoir les versions bêta."
section = "help"
+++

Mistly se met à jour depuis ses [releases GitHub](https://github.com/Mistly-MC/Mistly-Launcher/releases) sous Windows, macOS et Linux, pour l'installeur comme pour la version portable.

## Mises à jour automatiques

Au démarrage, Mistly vérifie si une version plus récente est sortie. Si oui, il l'installe pendant l'écran de chargement, puis redémarre.

Pour choisir toi-même, désactive **Paramètres → À propos → Mettre à jour au démarrage** : Mistly affiche alors **Mise à jour disponible** et attend ta réponse.

Le fichier téléchargé est vérifié avant d'être installé : son empreinte SHA-256 et sa signature doivent correspondre à celles publiées avec la release, sinon il est supprimé et rien ne change. Après le redémarrage, Mistly montre ce qui a changé et supprime l'ancienne version.

Tes données (profils, mondes, comptes, réglages) ne sont pas touchées par une mise à jour.

### Quand GitHub ne répond pas

Si GitHub est injoignable ou refuse la demande, la mise à jour vient du site de Mistly, qui garde une copie de la dernière version.

### Raccourcis et épingles

Sous Windows, les raccourcis (menu Démarrer, bureau, épingles de la barre des tâches) pointent vers un `Misty.exe` dont le chemin ne change jamais, à côté des dossiers de version, et qui lance la version la plus récente. Ils continuent de fonctionner après chaque mise à jour, et les anciens raccourcis sont redirigés automatiquement.

Sous macOS, l'application du dossier **Applications** est remplacée par la nouvelle. Laisse-la à cet endroit : lancé depuis l'image disque, Mistly ne peut pas se mettre à jour.

## Vérifier à la main

**Paramètres → À propos** affiche la version installée et un bouton **Rechercher les mises à jour**. Il t'indique si tu es déjà à jour.

## Canaux de mise à jour

**Paramètres → À propos → Mises à jour du launcher** choisit les versions que Mistly installe quand il se met à jour :

| Canal | Ce que tu reçois |
|---|---|
| **Version principale** | Seulement les versions stables. Conseillé. |
| **Bêta** | Aussi les versions bêta : les nouveautés en premier, mais elles peuvent avoir des bugs. |
| **Build de dev** | Chaque changement dès qu'il est fait, compilé automatiquement. Pour les testeurs : peut être instable. |

L'[installeur](/docs/installation) demande aussi le canal, et enregistre ton choix ici. Reviens à **Version principale** quand tu veux : Mistly attend alors la prochaine version stable, il n'installe jamais une version plus ancienne.

## Mistly Client

[Mistly Client](/docs/mistly-client) a ses propres versions : le launcher télécharge la plus récente avant une partie, sans mise à jour du launcher. Il a aussi son propre canal, dans **Paramètres → À propos → Mises à jour de Mistly Client**.

## État des services

[status.mistly.cc](https://status.mistly.cc) indique si les mises à jour, le réseau Mistly et Mist ID fonctionnent en ce moment, et liste les incidents passés.

## Qu'est-ce qui a changé ?

- Dans le launcher : une fenêtre de nouveautés s'ouvre après une mise à jour. **Paramètres → Jeu → Patch notes au démarrage** la désactive.
- Sur ce site : les [patch notes](/patch-notes) montrent chaque version du launcher, de Mistly Client et de l'installeur, avec ses fichiers.

> [!NOTE]
> Mistly ne propose jamais de « mettre à jour » vers une version plus ancienne que celle installée.
