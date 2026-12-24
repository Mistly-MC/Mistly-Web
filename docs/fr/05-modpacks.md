+++
title = "Modpacks"
description = "Installe, importe, mets à jour et exporte des modpacks Modrinth ou CurseForge sous forme de profils prêts à jouer."
section = "play"
+++

Un modpack est un ensemble de mods et de réglages préparé par son auteur. Mistly en fait un nouveau [profil](/docs/profiles), avec la bonne version de Minecraft et le bon mod loader (Forge, NeoForge, Fabric ou Quilt).

## Installer un modpack

1. Ouvre l'onglet **Profils**, puis clique sur **Installer un modpack**.
2. Choisis la plateforme, **Modrinth** ou **CurseForge**, et cherche.
3. Choisis la **version** du modpack que tu veux.
4. Vérifie le résumé. Coche **Ajouter Mistly Client à ce modpack** si tu le veux (quand la version et le loader du modpack le permettent).
5. Valide : un nouveau profil est créé et ses fichiers sont téléchargés.

Mistly installe la version du mod loader demandée par le modpack, copie ses fichiers de configuration et télécharge tous les mods.

## Importer un fichier de modpack

Tu as déjà un fichier de modpack ? Clique sur **Importer un modpack** dans l'onglet Profils, choisis l'import depuis un fichier, puis un `.mrpack` Modrinth ou un `.zip` CurseForge. Mistly crée un profil avec le nom écrit dans le modpack, ses mods, ses configs et le bon mod loader.

Si le fichier n'est pas un modpack, Mistly te le dit, et un profil à moitié créé est supprimé quand l'import échoue.

### Avec un code de partage

Un ami t'a donné un code ? Clique sur **Importer un modpack → Avec un code de partage** et tape-le. Mistly installe la même version de Minecraft, le même loader et les mêmes mods.

### Mods inconnus

Quand un modpack contient des mods qui ne sont ni sur Modrinth ni sur CurseForge, Mistly les liste : rien ne dit d'où ils viennent, et ils pourraient contenir un virus. **Les supprimer** est conseillé ; ne les garde que si tu fais confiance à la personne qui a fait le pack. Les fichiers hébergés ailleurs que sur Modrinth, GitHub, GitLab et CurseForge sont ignorés.

## Mettre à jour un modpack

Un profil de modpack a un bouton qui liste les versions du modpack (celle installée est indiquée) et passe à celle que tu choisis. Les mods et les configs du modpack sont remplacés ; **tes mondes, tes options et les mods que tu as ajoutés toi-même sont gardés**.

Un fichier importé est reconnu quand le modpack est publié sur Modrinth ou CurseForge : il peut donc être mis à jour aussi.

## Exporter un profil

**Exporter le modpack**, sur la page d'un profil, l'enregistre en fichier `.mrpack` : mods, configs, packs de ressources, shaders et options, sans les mondes. Mistly, l'app Modrinth et Prism peuvent l'importer. Mistly Client est inclus quand sa case est cochée.

**Code de partage (24 h)** donne plutôt un code de 8 caractères, copié pour toi, valable 24 heures. Seule la liste des mods est envoyée à Mistly, jamais les fichiers : un mod qui n'est ni sur Modrinth ni sur CurseForge doit être envoyé à ton ami autrement.

> [!NOTE]
> Lance le profil une fois avant de l'exporter : avant cela, la version du mod loader n'est pas connue.

## Téléchargements manuels

Ils sont devenus rares. Quand un auteur CurseForge bloque les autres applications, Mistly prend le fichier sur **Modrinth** s'il y est, sinon directement sur le serveur de fichiers de CurseForge, et le vérifie.

Si ce serveur est injoignable, Mistly ouvre les pages de téléchargement une par une dans ton navigateur : chaque téléchargement démarre tout seul, et Mistly range chaque fichier dans le profil dès qu'il arrive.

## Erreurs courantes

| Message | Signification |
|---|---|
| *Ce modpack n'a aucune version publiée* | L'auteur n'a pas encore publié de fichier. |
| *Le modpack n'indique pas sa version de Minecraft* | Le modpack est incomplet ; essaie une autre de ses versions. |
| *Mod loader non pris en charge* | Le modpack utilise un loader que Mistly n'installe pas. |
