+++
title = "Versions et mod loaders"
description = "Le sélecteur de version, les versions de Minecraft que Mistly affiche, et les mod loaders proposés pour chacune."
section = "play"
+++

## Le sélecteur de version

Sur l'**accueil**, choisis **Java** en haut à gauche, puis clique sur la version à côté de **Jouer**.

- **Versions** affiche une ligne par mise à jour (26.x, 1.21, 1.20…) avec ses versions en pastilles. Un champ de recherche retrouve une version, et des filtres affichent les **versions** publiées, les **snapshots** (versions de test de la prochaine), les **bêtas** et les **alphas** (les toutes premières versions du jeu).
- Choisis une version pour voir les **mod loaders** qui existent pour elle.
- **Profils** choisit plutôt un de tes [profils](/docs/profiles), qui a sa propre version.
- Le bouton du bas dit ce que tu t'apprêtes à choisir. Rien ne change tant que tu n'as pas cliqué dessus.

[Mistly Client](/docs/mistly-client) et [Horizon](/docs/horizon) ont leur propre liste : choisis-les d'abord en haut à gauche de l'accueil.

## Mod loaders

Un mod loader est ce qui permet à Minecraft de charger des mods. Quand tu choisis une version, Mistly demande à chaque loader s'il existe pour cette version, et n'affiche que ceux qui existent. *Vanilla* (sans loader) est toujours disponible.

| Loader | Versions de Minecraft | Remarques |
|---|---|---|
| Forge | 1.7.10 et suivantes | Le loader historique, une immense bibliothèque de mods. |
| NeoForge | 1.20.1 et suivantes | Fork de Forge pour les versions récentes. |
| Fabric | 1.14 et suivantes | Léger et vite mis à jour. |
| Quilt | 1.14 et suivantes | Fork de Fabric ; les profils Quilt chargent aussi les mods Fabric. |
| OptiFine | 1.7.2 et suivantes | Performances et shaders. N'installe pas d'autres mods. |
| LiteLoader | 1.5.2 à 1.12.2 | Pour les anciennes versions. |

Ces plages sont un premier filtre : un loader peut quand même manquer pour une version précise s'il n'a jamais été publié pour elle. Pour Quilt, Mistly prend le dernier loader stable et ignore les versions bêta.

> [!NOTE]
> Les mods ne s'installent que sur un profil avec un mod loader (Forge, NeoForge, Fabric, Quilt ou LiteLoader). Les profils Vanilla et OptiFine acceptent les packs de ressources, les datapacks et, pour OptiFine, les shaders.

## Shaders

Minecraft ne sait pas charger de shaders tout seul. Mistly t'indique ce qu'il faut quand tu installes un shader :

- **OptiFine** charge les shaders directement ;
- avec **Fabric** ou **NeoForge**, il faut le mod **Iris** ;
- avec **Forge**, il faut le mod **Oculus**.

Quand le mod nécessaire manque, Mistly propose de l'installer avec le shader.

## Ce qui est téléchargé

Le premier lancement d'une version télécharge le jeu, ses bibliothèques et ses ressources, ainsi que la version de Java qu'il lui faut. Le loader s'installe par-dessus. Tout est partagé entre les profils : chaque version n'est téléchargée qu'une fois. **Annuler** arrête un téléchargement en cours. Si le disque est plein, Mistly le dit et supprime le fichier incomplet.
