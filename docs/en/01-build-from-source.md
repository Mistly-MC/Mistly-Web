+++
title = "Build from source"
description = "Compile the launcher, run its tests and find your way around the code."
section = "dev"
+++

Mistly's code is public under the [Misty License](https://github.com/Mistly-MC/Mistly-Launcher/blob/main/LICENSE.txt): free to use, modify, share and contribute to, but it may not be sold. It lives in several repositories:

| Repository | Content |
|---|---|
| [Mistly-Launcher](https://github.com/Mistly-MC/Mistly-Launcher) | The launcher (Rust + Slint) |
| [Mistly-Client](https://github.com/Mistly-MC/Mistly-Client) | The in-game mod (Java) |
| [Mistly-Installer](https://github.com/Mistly-MC/Mistly-Installer) | The Windows, macOS and Linux installer (Rust + Slint) |
| [Mistly-Web](https://github.com/Mistly-MC/Mistly-Web) | This website and its docs |

## Requirements

- **Windows 10 or 11**: [Rust](https://rustup.rs) (stable toolchain, MSVC target) with the Visual Studio C++ build tools.
- **Linux x86_64**: Rust, and the packages listed at the top of `scripts/build-linux.sh`.
- **macOS 11 or newer**: Rust with both targets (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`) and the Xcode command line tools (`xcode-select --install`). `scripts/build-macos.sh` makes the universal app.

## CurseForge API key

The CurseForge API needs a personal key, free on [console.curseforge.com](https://console.curseforge.com). It must stay **private**:

1. Paste it into `curseforge.key`, at the root of the repository (the file is ignored by git).
2. Rebuild: the key is embedded in the program at build time.

Without a key, the CurseForge tab explains how to set one up; Modrinth works normally.

## Build and run

```powershell
git clone --recursive https://github.com/Mistly-MC/Mistly-Launcher.git
cd Mistly-Launcher
cargo run              # development build
cargo build --release  # final program: target\release\Misty.exe
```

## Tests

```powershell
cargo test                            # offline tests
cargo test -- --ignored --nocapture   # tests that use the Internet and your Mistly folder
```

The CI also runs `cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings`.

## Build Mistly Client

You need JDK 25. In the Mistly-Client repository:

```bash
./gradlew build      # the jar is in build/libs/
./gradlew runClient  # starts the game with the mod
```

To use your build with the launcher, start the launcher with the `MISTY_CLIENT_DIR` environment variable set to the mod's folder.

## Find your way around

| Folder of Mistly-Launcher | Role |
|---|---|
| `crates/misty-core/` | All the logic, without any interface: accounts, game install and launch, content, friends, settings, updates |
| `crates/misty-core/lang/` | Translations, one JSON file per language (15), embedded in the program |
| `crates/misty-ui/` | The Slint interface: one file per page |
| `crates/misty-app/` | The app: startup and the code behind each page. Builds `Misty.exe` |
| `scripts/` | Build scripts for Windows, macOS and Linux |
| `misty-client/`, `mistly-installer/` | Submodules, for the tests and for reference |

## Releases

A release starts from a tag equal to the version in the root `Cargo.toml` (without a `v`). The workflow builds Windows, macOS and Linux, signs the archives and publishes them. The launcher refuses an update whose signature or SHA-256 does not match. The installer is released from its own repository.

## Contribute

Bug reports and pull requests are welcome on [GitHub](https://github.com/Mistly-MC). To improve this documentation, use the **Edit this page on GitHub** link at the bottom of each page: the docs live in [Mistly-Web](https://github.com/Mistly-MC/Mistly-Web), in `docs/<language>/`.
