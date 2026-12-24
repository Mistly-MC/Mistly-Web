+++
title = "Dépannage"
description = "Les problèmes les plus courants, ce qu'ils veulent dire et comment les régler. Et comment signaler un bug."
section = "help"
+++

## La liste des versions ne se charge pas

*Impossible de charger les versions* signifie que les serveurs de Mojang n'ont pas répondu. Vérifie ta connexion Internet, puis redémarre Mistly.

## macOS refuse d'ouvrir Mistly

Mistly n'est pas encore notarisé par Apple. Ouvre **Réglages Système → Confidentialité et sécurité** et clique sur **Ouvrir quand même**, une seule fois. Voir [Installation](/docs/installation#ouvrir-mistly-la-première-fois).

## Une ancienne version ne démarre pas sur un Mac Apple silicon

Les versions de Minecraft avant la 1.19 ont besoin de Rosetta. Installe-le avec `softwareupdate --install-rosetta` dans le Terminal, puis clique de nouveau sur **Jouer**.

## Un mod loader n'apparaît pas

Mistly ne propose que les loaders qui existent pour la version choisie. NeoForge commence à la 1.20.1, Fabric et Quilt à la 1.14, et LiteLoader s'arrête à la 1.12.2. Voir [Versions et mod loaders](/docs/versions-and-loaders).

## Un mod refuse de s'installer

| Message | Que faire |
|---|---|
| *… n'a pas de version compatible avec …* | Le mod n'existe pas pour cette version et ce loader. Essaie une autre version de Minecraft ou un autre loader. |
| *… ne peuvent être téléchargés que depuis le site de CurseForge* | Mistly ouvre les pages et range les fichiers dans le profil tout seul. Voir [Téléchargements manuels](/docs/modpacks#téléchargements-manuels). |
| *Choisis un mod loader (Fabric, Forge…) pour installer des mods* | Le profil est en Vanilla ou OptiFine. Crée un profil avec un mod loader. |
| *Shaders non pris en charge* | Utilise un profil OptiFine, ou installe Iris (Fabric, NeoForge) ou Oculus (Forge). |

## Le jeu ne démarre pas ou plante

Après un plantage, la fenêtre **Le jeu a planté** dit ce qui s'est passé quand Mistly reconnaît la cause : mods incompatibles ou manquants, mod fait pour une autre version, même mod en double, pas assez de mémoire, pilotes graphiques… Elle propose alors ce qui peut régler le problème, par exemple :

- **Désactiver** le mod en cause, ou **Changer sa version** ;
- **Passer à Minecraft …** quand un mod demande une autre version ;
- **Désactiver le pack d'optimisation** ou **Désactiver Mistly Client**, pour voir si le problème vient de là.

Si cela ne suffit pas :

1. Ouvre la [console](/docs/console) et filtre sur **Erreurs** pour trouver la ligne qui compte.
2. Pour les fichiers complets, lis `logs\latest.log`, ou le fichier le plus récent de `crash-reports\`. Voir [Fichiers et dossiers](/docs/files-and-folders#les-journaux-du-jeu).
3. Si tu utilises beaucoup de mods, augmente la mémoire dans les [Paramètres](/docs/settings#jeu).
4. Désactive un par un les derniers mods ajoutés, depuis la page du profil.
5. Si la carte graphique a cessé de répondre, mets à jour ses pilotes depuis le site de NVIDIA, AMD ou Intel et redémarre le PC.

## Pas assez de place sur le disque

Mistly arrête le téléchargement et supprime le fichier incomplet. Libère de la place avec **Paramètres → Téléchargements → Gérer le stockage**, puis réessaie.

## Mistly Client ou une mise à jour ne se télécharge pas

Regarde [status.mistly.cc](https://status.mistly.cc). Si tout y fonctionne, vérifie ta connexion, puis ton antivirus ou ton pare-feu.

## « Session invalide » en rejoignant un serveur

La session Microsoft avait expiré. Mistly la renouvelle maintenant avant de lancer une partie ; si cela arrive encore, ferme le jeu et clique à nouveau sur **Jouer**.

## Les téléchargements échouent

Baisse **Téléchargements simultanés** dans **Paramètres → Téléchargements**, puis réessaie.

## Un ami ne te voit pas en ligne

**Paramètres → À propos → Réseau Mistly** indique si le launcher est connecté. Reconnecte-toi, ou ouvre son journal pour voir l'erreur. Un compte hors ligne a besoin d'un [Mist ID](/docs/mist-id).

## La connexion Microsoft échoue

Le message indique ce qui ne va pas avec le compte : pas de profil Xbox, vérification d'âge, compte enfant, jeu non possédé… Voir [Comptes](/docs/accounts#si-la-connexion-échoue).

## « Le jeu est peut-être encore ouvert »

Certains fichiers ne peuvent pas être supprimés pendant que Minecraft tourne. Ferme le jeu, puis réessaie.

## « Limite de requêtes atteinte »

Mojang limite temporairement le nombre de demandes. Mistly affiche ton dernier skin et tes capes connus et réessaie tout seul. Voir [Skin et cosmétiques](/docs/skins).

## Te faire aider

Le plus rapide : dans la [console](/docs/console), clique sur **Envoyer à l'équipe** et donne le code de rapport sur le [serveur Discord](https://discord.mistly.cc).

## Signaler un bug

Utilise le [formulaire de bug](/report-bug), ou ouvre une issue sur [GitHub](https://github.com/Mistly-MC/Mistly-Launcher/issues), avec :

- la version de Mistly (Paramètres → À propos), ou le fichier créé par **Exporter les infos** ;
- la version de Minecraft et le mod loader ;
- ce que tu as fait, ce que tu attendais et ce qui s'est passé ;
- `logs\latest.log` et, après un plantage, le rapport de `crash-reports\`.
