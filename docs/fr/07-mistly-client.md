+++
title = "Mistly Client"
description = "Mistly côté jeu : un HUD, un zoom, des clips, des options PvP, tes amis en jeu et des cosmétiques que les autres joueurs Mistly voient."
section = "play"
+++

Mistly Client est un **mod** qui amène Mistly dans le jeu, comme le font les clients PvP : un menu principal et un écran de chargement au style de Mistly, un HUD que tu arranges toi-même, et les cosmétiques de la [Garde-robe](/docs/skins).

Il n'est pas intégré au launcher : Mistly le télécharge la première fois qu'une partie en a besoin, et vérifie s'il existe une version plus récente avant de jouer. Une nouvelle version de Mistly Client t'arrive donc sans mise à jour du launcher.

## Versions compatibles

| Mod loader | Versions de Minecraft |
|---|---|
| **Fabric** | 1.14.4, 1.15.2, 1.16.5, 1.18.2, 1.19.4, 1.20, 1.20.1, 1.20.3 à 1.20.6, 1.21.1, 1.21.8, 1.21.11, 26.1 à 26.4.1 |
| **Forge** | 1.7.10, 1.8.9, 1.12.2 |
| **NeoForge** | 1.21.1, 26.1.2, 26.2 (Mistly ajoute Sinytra Connector, qui fait tourner le mod sur NeoForge) |

Certaines fonctions demandent une version récente du jeu. Quand l'une ne convient pas à la tienne, seule cette fonction est désactivée.

## Jouer avec Mistly Client

Deux façons :

- **Depuis l'accueil.** Choisis **Mistly Client** en haut à gauche, clique sur la version pour en prendre une autre, puis sur **Jouer**.
- **Dans un profil.** Sur un profil dont la version et le loader sont compatibles, coche **Mistly Client**. Coché, le mod est ajouté au profil ; décoché, il est retiré. Chaque profil garde son choix.

**Paramètres → Jeu → Mistly Client coché par défaut** choisit si la case est cochée d'office sur les nouveaux profils.

## Pack d'optimisation

Les profils avec Mistly Client reçoivent aussi des mods de performance, dans la version faite pour ton Minecraft : Sodium, Iris (shaders), Lithium, FerriteCore, EntityCulling, ImmediatelyFast et ModernFix. En 1.7.10, 1.8.9 et 1.12.2, le pack s'appuie sur OptiFine et FoamFix.

- Les modpacks ne le reçoivent pas, car ils ont leurs propres optimisations. Un interrupteur sur la page du profil l'active ou le désactive pour chaque profil.
- Un mod que tu as déjà n'est jamais remplacé.
- Pour le désactiver partout : **Paramètres → Jeu → Pack d'optimisation**.

## En jeu

### Menus

Le menu principal affiche les entrées habituelles et ton personnage en 3D avec ce que tu portes. **Changer de compte**, au-dessus de ton personnage, passe d'un compte du launcher à l'autre sans relancer le jeu (Minecraft 26.1 et plus, avec le launcher ouvert). Le menu Mistly peut être désactivé, puis réactivé depuis le menu classique.

### HUD

Appuie sur **Maj droite** en jeu pour arranger le HUD : fais glisser un module pour le déplacer, clique dessus pour l'activer ou le désactiver, utilise la molette pour le redimensionner et le clic droit pour le réinitialiser. Les modules qui ont leurs propres options ont un engrenage dans les réglages Mistly.

| Module | Ce qu'il affiche |
|---|---|
| FPS, RAM, coordonnées, horloge | Les bases |
| Ping et serveur | Ton ping, coloré selon la latence, et l'adresse où tu joues |
| CPS et touches | Les clics par seconde et les touches que tu presses |
| Armure, effets, saturation | Ton armure et sa durabilité, tes effets de potion avec leur temps restant, ta nourriture |
| Totems et potions | Combien il t'en reste |
| Portée, combo, kills | La distance de ton dernier coup, les coups que tu enchaînes, tes kills de la partie en cours |
| Mini-carte | La carte autour de toi |
| Musique | Le morceau qui joue sur ton PC, lu depuis Windows. Aucune connexion à faire |

Les **presets** enregistrent tous tes réglages et ton HUD dans 5 emplacements.

### Touches

| Touche | Action |
|---|---|
| Maj droite | Éditeur du HUD |
| `C` (maintenue) | Zoom ; la molette zoome plus ou moins |
| `B` (maintenue) | Roue des emotes |
| `F8` | Enregistrer un clip |
| `R` | Conversations Mistly : répondre au dernier message |

Tu peux toutes les changer dans Options → Contrôles, et en donner une au Fullbright.

### Clips

Activés dans les réglages Mistly, les **clips** gardent les dernières secondes du jeu. `F8` les enregistre en vidéo dans `Vidéos/Mistly`. La première fois, Mistly télécharge l'encodeur vidéo (FFmpeg). La durée, la qualité et le son se règlent.

### PvP et visuels

- **PvP** : feu bas, bouclier bas, épées courtes, ting au kill, compte à rebours de la TNT, crystal optimizer, particules de coups.
- **Visuels** : fullbright, motion blur, hitboxes, bordures de chunks, couleur des enchantements, objets au sol en 2D ou à plat, aperçu des shulkers.
- **Serveurs** : Auto GG, liste des serveurs en colonnes, leaderboard caché, barres de connexion en couleur.

### Garde-robe et emotes

Équipe tes cosmétiques en jeu : ta tenue est la même dans le launcher. La roue des emotes joue une animation que les autres joueurs Mistly voient. L'emote **Sur le dos** permet de porter un autre joueur Mistly (Minecraft 1.21.2 et plus).

### Tes amis en jeu

Lis les messages de tes [amis](/docs/friends) et réponds-leur sans quitter le jeu. Le menu pause liste les joueurs Mistly du même serveur, pour les ajouter. **Montrer mon serveur** et **Visible par les autres** choisissent ce qu'ils voient de toi.

### Succès

Tes progrès Minecraft, réunis entre toutes les versions où tu joues avec Mistly Client (1.16.5 et plus). Pour chacun, tu vois dans quelles versions tu l'as obtenu, quand et où. Un progrès ne compte pas s'il est obtenu en créatif ou spectateur, dans un monde plat, en paisible, avec un mod de triche, ou après une commande qui le donne.

## Le réseau Mistly

Pour montrer tes cosmétiques et le nuage Mistly à côté de ton pseudo aux autres joueurs Mistly, le jeu prouve ton compte Microsoft au site de Mistly de la même façon que lorsqu'il rejoint un serveur. Ton jeton Minecraft ne quitte jamais le jeu. Les comptes hors ligne liés à un [Mist ID](/docs/mist-id) sont aussi sur le réseau.

**Réseau Mistly**, dans les réglages Mistly en jeu, désactive tout cela : rien n'est envoyé et rien n'est demandé.

## Bon à savoir

- **Paramètres → À propos → Mises à jour de Mistly Client** choisit le canal : version principale, bêta ou build de dev.
- À chaque lancement, Mistly ne garde que le fichier Mistly Client le plus récent pour la version de Minecraft, et supprime les anciens.
- Si une partie plante, la fenêtre de plantage peut désactiver Mistly Client ou le pack d'optimisation pour ce profil. Voir [Dépannage](/docs/troubleshooting).
