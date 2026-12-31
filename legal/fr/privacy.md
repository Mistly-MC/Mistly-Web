+++
title = "Politique de confidentialité"
description = "Ce que le site et le launcher Mistly envoient, ce que nous gardons, combien de temps, et vos droits."
updated = "2026-12-31"
+++

Mistly ne vous oblige à créer aucun compte (le Mist ID est facultatif), et n'a ni publicité ni outil de mesure d'audience. Nous collectons le moins possible, et cette page détaille chaque cas. En bref : avec un compte Microsoft, votre **profil Minecraft et votre statut en ligne** sont envoyés au réseau Mistly (visibles de vos amis et de l'équipe Mistly), même sans télémétrie ; vos **logs et plantages ne partent jamais sans votre accord**.

## Responsable du traitement

L'équipe Mistly, joignable à [hi@mistly.cc](mailto:hi@mistly.cc), sur [Discord](https://discord.mistly.cc) ou sur [GitHub](https://github.com/Mistly-MC/Mistly-Launcher/issues). Voir les [mentions légales](/legal).

## En visitant le site

- **Adresse IP** : le site ne l'enregistre pas. Elle sert seulement, en mémoire et pendant une minute à une heure, à limiter le nombre de requêtes et à bloquer les abus.
- **Cloudflare et l'hébergeur** reçoivent, comme pour tout site web, des données techniques de connexion (adresse IP, navigateur, page demandée) pour faire fonctionner et protéger le site, selon leurs propres politiques.
- **Aucun service tiers n'est chargé dans votre navigateur** : polices, scripts et images viennent du site lui-même.

### Cookies

Le site n'utilise que des cookies nécessaires à une fonction que vous utilisez, et aucun cookie de suivi. Un petit message vous en informe à la première visite :

| Cookie | Rôle | Durée |
| --- | --- | --- |
| `mistly-lang` | Retenir la langue choisie | 1 an |
| `mistly-theme` | Retenir le thème choisi (clair ou sombre) | 1 an |
| `misty-player` | Retenir le pseudo saisi dans la boutique | 1 an |
| `mistly_bugs` | Rester connecté pour signaler des bugs | 7 jours |
| `mistly_bugs_state` | Protéger cette connexion pendant qu'elle se fait | 10 minutes |
| `mistly-cookies` | Ne plus afficher le message sur les cookies | 1 an |

Vous pouvez les supprimer à tout moment depuis votre navigateur.

### Boutique

Le pseudo Minecraft saisi dans la boutique est envoyé à l'**API de Mojang** (et, si elle ne répond pas, à **mc-heads.net**) pour récupérer le skin et la cape. Le résultat est gardé en mémoire une dizaine de minutes. Aucun achat n'est possible pour l'instant.

## Dans le launcher Mistly

### Mises à jour et compteur de joueurs

- Le launcher demande au site si une nouvelle version existe.
- Tant que Mistly est ouvert, il envoie toutes les minutes un signe de vie anonyme : un **identifiant de votre PC qui change chaque jour** (tiré au hasard, sans lien avec votre compte ; deux launchers ouverts sur le même PC comptent une fois) et le fait qu'une partie soit en cours ou non. Cela sert au nombre de launchers ouverts affiché sur le site. Seuls des nombres sont écrits (le plus haut de chaque jour) : le site oublie l'identifiant après 3 minutes.

### Télémétrie (seulement si vous l'acceptez)

Au premier lancement, Mistly vous demande si vous acceptez la télémétrie anonyme ; vous pouvez changer d'avis à tout moment dans les options. Si vous l'acceptez, le launcher envoie :

- un **identifiant d'installation** tiré au hasard, sans lien avec votre compte ;
- la version de Mistly, la version de Windows, la quantité de RAM et la langue ;
- les événements : démarrage, partie lancée, partie terminée ou plantée, mise à jour ;
- en cas de plantage, les **dernières lignes de la console** du jeu, nettoyées (dossier personnel, pseudo et jetons retirés). Un plantage dont le launcher reconnaît la cause (mods incompatibles, Java, mémoire…) vous est seulement expliqué, pas envoyé.

Jamais votre compte, votre mot de passe ni votre adresse e-mail. Ces données sont **conservées 90 jours**, puis supprimées. Un résumé chiffré de la veille et les rapports de plantage sont envoyés dans un salon Discord privé de l'équipe.

### Rapports de logs

Le bouton « Envoyer les logs » de la console envoie, à votre demande, les dernières lignes de la console nettoyées de la même manière, même sans télémétrie. Vous recevez un code à donner sur Discord pour que l'équipe retrouve le rapport. Les rapports sont **conservés 90 jours** et transmis au salon Discord privé de l'équipe.

### Mistly Client (en jeu)

Mistly Client, le mod en jeu du launcher, permet aux joueurs Mistly de se reconnaître (badge, capes, élytres et chapeaux Mistly). Il est activé par défaut et se désactive dans les options du launcher. Quand il est actif :

- votre compte est vérifié comme le ferait un serveur Minecraft : votre **pseudo** est vérifié auprès de **Mojang**, qui nous renvoie votre **UUID** Minecraft. Votre jeton Minecraft ne quitte jamais votre jeu ;
- le jeu envoie toutes les minutes un signe de vie avec les **cosmétiques Mistly portés** ;
- votre profil (UUID, pseudo, date de première connexion, qui sert aussi à la cape « early player » réservée aux premiers joueurs) est gardé comme décrit dans « Réseau Mistly » ci-dessous. Jamais votre adresse IP ;
- il demande quels joueurs autour de vous utilisent Mistly (leurs UUID, 100 au plus). Ces listes ne sont pas gardées.

Le reste est en mémoire : un joueur est oublié 3 minutes après son dernier signe de vie, une connexion après une heure d'inactivité. Les comptes hors ligne ne peuvent pas être vérifiés et ne sont pas visibles des autres.

### Réseau Mistly : profil et statut en ligne

Avec un compte Microsoft, le launcher et Mistly Client se connectent au réseau Mistly (amis, messages privés, cosmétiques). Votre compte est prouvé comme le ferait un serveur Minecraft (votre jeton Minecraft ne part que chez Mojang). Cela fonctionne **même si vous refusez la télémétrie**, et le site reçoit alors :

- votre **profil Minecraft** : UUID et pseudo (le skin vient de Mojang) ;
- votre **statut en ligne** : launcher ouvert et la page affichée (accueil, serveurs, amis…), ou en jeu avec Mistly Client et les cosmétiques portés ;
- les **dates de première et de dernière connexion**, et le nombre de connexions.

Ce profil et ce statut sont visibles de vos amis et de **l'équipe Mistly**, dans son tableau de bord (aide aux joueurs, cosmétiques, lutte contre les abus et bannissements). Le statut en ligne reste en mémoire et est oublié 3 minutes après le dernier signe de vie ; le profil est gardé tant que vous utilisez Mistly, et vous pouvez en demander la suppression (voir « Vos droits »).

Le réseau garde aussi vos **amis** (des UUID et des dates, tant que l'amitié existe ; une demande sans réponse est oubliée au bout de 30 jours) et vos **messages privés** (200 au plus par conversation, oubliés au bout de 30 jours, effacés si l'amitié est retirée).

Si vous **ouvrez votre monde solo** à d'autres joueurs avec Mistly Client, il reste sur votre PC. La partie passe par un relais à nous (`relay.mistly.cc`), chiffrée par Minecraft entre vous et vos invités : nous ne pouvons pas la lire. Pour un invité avec un compte hors ligne (lié à un Mist ID), Minecraft ne chiffre pas : sa partie est chiffrée jusqu'au relais, puis du relais à vous, et le relais la transmet sans la lire ni la garder. Le temps que le monde est ouvert, le relais garde en mémoire votre compte, la version du jeu, qui peut entrer et qui y joue ; il n'écrit rien et oublie tout à la fermeture. Vos invités ne voient pas votre adresse IP.

Mistly Client y garde enfin vos **succès** : les progrès Minecraft obtenus avec Mistly, et pour chacun la version, la date et le lieu (le nom de votre monde solo ou l'adresse du serveur). Seul vous les voyez, dans le jeu ; ils sont gardés tant que vous utilisez Mistly, ou jusqu'à votre demande de suppression.

**Ce qui n'est jamais collecté sans votre accord** : les logs et la console du jeu, les plantages, et les informations de votre PC (version de Windows, RAM). Ils ne partent qu'avec la télémétrie acceptée ou quand vous cliquez sur « Envoyer les logs ». Les comptes hors ligne ne se connectent pas au réseau Mistly.

### Avis (« Qu'est-ce qu'on peut améliorer ? »)

Le launcher demande parfois ce que vous pensez de Mistly. Seulement si vous cliquez sur **Envoyer**, le site reçoit votre **note** (1 à 5 étoiles), votre **commentaire** si vous en avez écrit un, la version et la langue du launcher, et l'identifiant d'installation aléatoire du launcher (le même que la télémétrie, sans lien avec votre compte). Avec un compte Microsoft connecté au réseau Mistly, l'avis est aussi lié à votre profil Minecraft, pour que vous n'ayez **qu'un seul avis** : un nouveau remplace l'ancien. Les avis ne sont lus que par l'équipe Mistly, dans son tableau de bord, et gardés jusqu'à ce que vous demandiez leur suppression. « Ne plus afficher » n'envoie rien.

### Compte Microsoft

La connexion à votre compte Microsoft se fait directement entre le launcher et Microsoft. Le site n'en reçoit rien.

## Mist ID (id.mistly.cc)

Le Mist ID est le compte Mistly, **facultatif**. Il sert surtout à donner le réseau Mistly (amis, messages, statut en ligne) aux comptes Minecraft hors ligne, et à pouvoir bannir un tricheur ou un harceleur pour de bon. Il est géré par un service à part du site, sur `id.mistly.cc`.

- Vous vous connectez avec **Google** (autorisation `openid` : seulement un identifiant de compte) ou **Discord** (autorisation `identify` : identifiant et pseudo). Nous ne recevons ni votre mot de passe, ni votre adresse email, ni votre nom réel ; aucun jeton Google ou Discord n'est gardé.
- **Captcha** : à la connexion, pour autoriser une application et avant certains changements (nom, pseudo hors ligne, compte lié, avis), `id.mistly.cc` charge **Cloudflare Turnstile** pour bloquer les robots. Cloudflare reçoit alors votre adresse IP et des données techniques de votre navigateur, selon sa [politique de confidentialité](https://www.cloudflare.com/privacypolicy/). Le formulaire « Report bug » de `mistly.cc` le charge aussi, une fois connecté. Il n'est chargé sur aucune autre page.
- Nous gardons : l'identifiant du Mist ID, le nom affiché et le nom d'utilisateur (modifiables), l'identifiant du compte Google ou Discord lié, les pseudos Minecraft hors ligne que vous y liez (3 au plus) et, si vous vous connectez au Mist ID dans le launcher avec un compte Microsoft, ce compte Minecraft premium (pseudo et UUID, vérifiés auprès de Mojang ; 3 au plus).
- **Signalement de bugs** (`mistly.cc/report-bug`) : vous vous connectez avec votre Mist ID. Le site ne garde, avec chaque rapport, que l'identifiant et le nom affiché du Mist ID (et le pseudo de votre compte Minecraft premium, pour afficher sa tête) ; le jeton Mist ID est vérifié puis oublié. Un cookie de session vous garde connecté 7 jours. Depuis `id.mistly.cc`, vous pouvez aussi équiper ou retirer vos cosmétiques : la tenue est gardée par `mistly.cc`, comme celle choisie dans le launcher.
- Synchronisation du launcher (seulement si vous l'activez) : les réglages et la liste des profils du launcher (sans mot de passe ni jeton), 40 Kio au plus, pour les retrouver sur un autre ordinateur. Effacés dès que vous coupez la synchronisation ou supprimez le Mist ID. Votre choix pour les statistiques anonymes du launcher est aussi gardé.
- L'avis donné à la première visite de id.mistly.cc (note et texte, facultatifs) est transmis à mistly.cc, comme les avis du launcher.
- Sur votre profil, id.mistly.cc affiche votre skin et vos cosmétiques Mistly : il les demande à mistly.cc pour vous, seulement quand vous ouvrez la page.
- Le launcher garde son jeton de connexion dans le coffre de votre système (Gestionnaire d'identifiants Windows, trousseau Linux) ; côté Mist ID, seule son empreinte est gardée.
- Depuis `id.mistly.cc`, vous pouvez télécharger vos données, déconnecter tous vos appareils et **supprimer votre Mist ID**. Si un Mist ID est banni, une empreinte de ses identifiants Google et Discord est gardée, même après suppression, pour empêcher d'en recréer un.
- Pour vérifier qu'un pseudo hors ligne n'est pas celui d'un compte premium, il est envoyé à Mojang.

## Vérification Discord (Mistly Bot)

Sur les serveurs Discord qui utilisent Mistly Bot, la vérification des nouveaux membres passe par le site :

- le lien de vérification contient les **identifiants Discord** du serveur, du membre et du rôle à donner ;
- depuis Discord (Activité), le site demande à Discord qui vous êtes (autorisation `identify` : identifiant et pseudo Discord) ;
- une fois le captcha réussi, le site vous donne le rôle et peut noter la vérification dans le salon de logs choisi par le serveur.

Le captcha et son état restent en mémoire 10 minutes au plus. Le site garde seulement, pour chaque serveur, sa configuration (rôle à donner, salon de logs, langue).

## Bases légales

- **Intérêt légitime** : faire fonctionner le site, le launcher, Mistly Client et le réseau Mistly (amis, statut en ligne, cosmétiques), et les protéger contre les abus.
- **Consentement** : la télémétrie, que vous pouvez retirer à tout moment dans les options.
- **Votre demande** : les rapports de logs que vous envoyez et la vérification Discord.

## Combien de temps

| Donnée | Durée |
| --- | --- |
| Adresse IP (limitation des requêtes) | 1 minute à 1 heure, en mémoire |
| Signe de vie anonyme du launcher | 3 minutes, en mémoire (seulement des nombres par jour sur le disque) |
| Mistly Client | 3 minutes à 1 heure, en mémoire |
| Réseau Mistly : statut en ligne | 3 minutes, en mémoire |
| Réseau Mistly : profil (UUID, pseudo, dates de connexion) | tant que vous utilisez Mistly, ou jusqu'à votre demande de suppression |
| Amis | tant que l'amitié existe (demandes : 30 jours) |
| Messages privés | 30 jours |
| Succès (progrès obtenus, version, date, lieu) | tant que vous utilisez Mistly, ou jusqu'à votre demande de suppression |
| Profils de la boutique | 10 minutes environ, en mémoire |
| Mist ID (compte, comptes liés, pseudos hors ligne) | tant que vous le gardez ; supprimé dès que vous le supprimez |
| Connexion du launcher au Mist ID | 60 jours sans utilisation |
| Captcha de vérification | 10 minutes, en mémoire |
| Télémétrie et rapports de logs | 90 jours |
| Configuration des serveurs Discord | tant que le serveur utilise Mistly Bot |
| Cookies | 10 minutes à 1 an (voir « Cookies ») |

## Partage des données

Nous ne vendons ni ne louons aucune donnée. Elles ne passent que par les services nécessaires au fonctionnement : l'hébergeur (netcup, en Allemagne), Cloudflare, Mojang (vérification des comptes et skins), mc-heads.net (skins, en secours), GitHub (fichiers du launcher), Discord (vérification, connexion au Mist ID, salon privé de l'équipe) et Google (connexion au Mist ID). Certains de ces services sont situés aux États-Unis.

## Vos droits

Vous pouvez demander l'accès à vos données, leur rectification ou leur suppression, et vous opposer à leur traitement, en nous écrivant à [hi@mistly.cc](mailto:hi@mistly.cc) ou sur [Discord](https://discord.mistly.cc). Pour votre profil du réseau Mistly, donnez-nous votre pseudo ou votre UUID. Comme la télémétrie et les rapports ne sont reliés à aucun compte, donnez-nous l'identifiant d'installation ou le code du rapport pour que nous les retrouvions.

Vous pouvez aussi adresser une réclamation à la [CNIL](https://www.cnil.fr/fr/plaintes) ou à l'autorité de protection des données de votre pays.

## Modifications

Cette page peut évoluer avec Mistly. La date de dernière mise à jour figure en haut de la page.
