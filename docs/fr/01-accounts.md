+++
title = "Comptes"
description = "Connecte-toi avec un ou plusieurs comptes Microsoft, ou joue avec des comptes hors-ligne."
section = "play"
+++

Mistly gère deux sortes de comptes. Les deux sont dans une seule liste, dans **Paramètres → Compte** et dans le menu sous ta tête, en haut à droite de la fenêtre. Un [Mist ID](/docs/mist-id), ton compte Mistly, peut les relier.

## Comptes Microsoft

Un compte Microsoft qui possède **Minecraft : Java Edition** est nécessaire pour rejoindre les serveurs en ligne, pour changer ton [skin et tes capes](/docs/skins) et pour être vu par les autres joueurs [Mistly Client](/docs/mistly-client).

1. Dans **Paramètres → Compte**, clique sur **Se connecter avec Microsoft** (ou **Ajouter un compte Microsoft** dans le menu des comptes).
2. Mistly affiche un code court. Clique sur **Copier le code et ouvrir la page** : microsoft.com/link s'ouvre dans ton navigateur. Colle le code et connecte-toi comme sur le web (ton mot de passe se tape chez Microsoft, jamais dans Mistly). Mistly se connecte dès que tu es connecté.

   Microsoft peut indiquer *Minecraft for Nintendo Switch* : c'est normal, c'est la connexion Minecraft qu'utilise Mistly ; c'est bien ton compte Java qui est connecté.
3. Une fois connecté, le compte apparaît dans la liste avec la tête de ton skin.

Tu peux ajouter **plusieurs comptes Microsoft** et passer de l'un à l'autre. **Oublier ce compte** en retire un sans toucher aux autres.

> [!NOTE]
> La **Déconnexion totale**, dans **Paramètres → Compte**, oublie aussi le compte mémorisé sur ce PC. Utilise-la sur un ordinateur partagé.

Si le launcher reste ouvert longtemps, Mistly renouvelle la session Microsoft avant de lancer une partie, pour que la connexion à un serveur n'échoue pas avec *Session invalide*.

### Si la connexion échoue

| Message | Que faire |
|---|---|
| *Ce compte Microsoft n'a pas de profil Xbox* | Connecte-toi une fois sur minecraft.net pour créer le profil. |
| *Xbox Live n'est pas disponible dans le pays de ce compte* | Le pays du compte n'autorise pas Xbox Live. |
| *Ce compte doit d'abord être vérifié sur xbox.com* | Termine la vérification de l'âge sur xbox.com. |
| *C'est un compte enfant* | Un adulte doit ajouter le compte à une famille Microsoft. |
| *Ce compte ne possède pas Minecraft Java Edition* | Achète le jeu, ou connecte-toi avec le compte qui le possède. |

## Comptes hors-ligne

Les comptes hors-ligne sont des pseudos avec lesquels tu peux jouer sans compte Microsoft. Dans **Paramètres → Compte**, tape un pseudo dans le champ sous la liste et clique sur **Ajouter**.

Avec un [Mist ID](/docs/mist-id), un compte hors-ligne a aussi les [amis](/docs/friends), les messages et des cosmétiques visibles en jeu. Son pseudo t'est alors réservé, dans la limite de 3.

> [!WARNING]
> Les serveurs qui vérifient les comptes (la plupart des serveurs publics) refusent les comptes hors-ligne. Ils sont faits pour le solo, les mondes en LAN et les serveurs qui les acceptent.

## Plusieurs parties, plusieurs comptes

Chaque partie garde le compte qui était sélectionné quand tu as cliqué sur **Jouer**, même si tu changes de compte pendant son téléchargement. Choisis un compte, joue, choisis-en un autre, rejoue : les deux parties tournent côte à côte.

- **Paramètres → Compte → Demander quel compte utiliser au lancement** affiche tes comptes avant chaque partie.
- Avec [Mistly Client](/docs/mistly-client) sur Minecraft 26.1 et plus, **Changer de compte**, dans le menu principal du jeu, change de compte sans redémarrer.

## Où sont rangés les comptes

- Comptes Microsoft : `msa.json` (les noms seulement : les jetons de connexion sont dans le Gestionnaire d'identification de Windows, le Trousseau de macOS ou le trousseau sous Linux)
- Comptes hors-ligne : `listpseudo.txt`

Les deux sont dans `%LOCALAPPDATA%\Mistly`. Voir [Fichiers et dossiers](/docs/files-and-folders).
