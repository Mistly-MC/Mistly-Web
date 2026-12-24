+++
title = "Compiler Mistly"
description = "Compiler le launcher, lancer ses tests et s'y retrouver dans le code."
section = "dev"
+++

Le code de Mistly est public, sous la [licence Misty](https://github.com/Mistly-MC/Mistly-Launcher/blob/main/LICENSE.txt) : libre de l'utiliser, de le modifier, de le partager et d'y contribuer, mais il ne peut pas être vendu. Il est réparti dans plusieurs dépôts :

| Dépôt | Contenu |
|---|---|
| [Mistly-Launcher](https://github.com/Mistly-MC/Mistly-Launcher) | Le launcher (Rust + Slint) |
| [Mistly-Client](https://github.com/Mistly-MC/Mistly-Client) | Le mod en jeu (Java) |
| [Mistly-Installer](https://github.com/Mistly-MC/Mistly-Installer) | L'installeur Windows, macOS et Linux (Rust + Slint) |
| [Mistly-Web](https://github.com/Mistly-MC/Mistly-Web) | Ce site et sa documentation |

## Prérequis

- **Windows 10 ou 11** : [Rust](https://rustup.rs) (toolchain stable, cible MSVC) avec les outils de build C++ de Visual Studio.
- **Linux x86_64** : Rust, et les paquets listés en haut de `scripts/build-linux.sh`.
- **macOS 11 ou plus récent** : Rust avec les deux cibles (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`) et les outils en ligne de commande de Xcode (`xcode-select --install`). `scripts/build-macos.sh` produit l'application universelle.

## Clé API CurseForge

L'API CurseForge exige une clé personnelle, gratuite sur [console.curseforge.com](https://console.curseforge.com). Elle doit rester **privée** :

1. Colle-la dans `curseforge.key`, à la racine du dépôt (fichier ignoré par git).
2. Recompile : la clé est intégrée au programme au build.

Sans clé, l'onglet CurseForge explique comment la configurer ; Modrinth fonctionne normalement.

## Compiler et lancer

```powershell
git clone --recursive https://github.com/Mistly-MC/Mistly-Launcher.git
cd Mistly-Launcher
cargo run              # version de développement
cargo build --release  # programme final : target\release\Misty.exe
```

## Tests

```powershell
cargo test                            # tests hors ligne
cargo test -- --ignored --nocapture   # tests qui utilisent Internet et ton dossier Mistly
```

La CI lance aussi `cargo fmt --all --check` et `cargo clippy --workspace --all-targets -- -D warnings`.

## Compiler Mistly Client

Il faut le JDK 25. Dans le dépôt Mistly-Client :

```bash
./gradlew build      # le jar est dans build/libs/
./gradlew runClient  # lance le jeu avec le mod
```

Pour utiliser ton build avec le launcher, démarre le launcher avec la variable d'environnement `MISTY_CLIENT_DIR` réglée sur le dossier du mod.

## S'y retrouver

| Dossier de Mistly-Launcher | Rôle |
|---|---|
| `crates/misty-core/` | Toute la logique, sans interface : comptes, installation et lancement du jeu, contenu, amis, réglages, mises à jour |
| `crates/misty-core/lang/` | Traductions, un fichier JSON par langue (15), intégrées au programme |
| `crates/misty-ui/` | L'interface Slint : un fichier par page |
| `crates/misty-app/` | L'application : démarrage et code derrière chaque page. Produit `Misty.exe` |
| `scripts/` | Scripts de build pour Windows, macOS et Linux |
| `misty-client/`, `mistly-installer/` | Sous-modules, pour les tests et pour la lecture |

## Releases

Une release part d'un tag égal à la version du `Cargo.toml` à la racine (sans `v`). Le workflow compile Windows, macOS et Linux, signe les archives et les publie. Le launcher refuse une mise à jour dont la signature ou le SHA-256 ne correspond pas. L'installeur est publié depuis son propre dépôt.

## Contribuer

Les signalements de bugs et les pull requests sont les bienvenus sur [GitHub](https://github.com/Mistly-MC). Pour améliorer cette documentation, utilise le lien **Modifier cette page sur GitHub** en bas de chaque page : la doc se trouve dans [Mistly-Web](https://github.com/Mistly-MC/Mistly-Web), dans `docs/<langue>/`.
