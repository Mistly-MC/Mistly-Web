<div align="center">

<img src="public/assets/icone.png" alt="Mistly" width="110" />

# Mistly Web

**The website of Mistly, the Minecraft launcher light as the mist.**

Rendered server-side in Rust: pages, translations, patch notes and the pixel-art night scene.

[![Website](https://img.shields.io/badge/website-mistly.cc-8ab4f8?style=flat-square)](https://mistly.cc/)
[![Deployment](https://img.shields.io/github/deployments/Mistly-MC/Mistly-Web/production?label=deploy&style=flat-square)](https://github.com/Mistly-MC/Mistly-Web/deployments)
[![Rust](https://img.shields.io/badge/written%20in-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![axum](https://img.shields.io/badge/server-axum-6f9cff?style=flat-square)](https://github.com/tokio-rs/axum)
[![Docker](https://img.shields.io/badge/deploy-Docker-2496ED?style=flat-square&logo=docker&logoColor=white)](Dockerfile)
[![License](https://img.shields.io/badge/license-Misty%20License%201.0-success?style=flat-square)](LICENSE.txt)

[**Website**](https://mistly.cc/) · [**Docs**](https://mistly.cc/docs) · [**Patch notes**](https://mistly.cc/patch-notes) · [**Launcher**](https://github.com/Mistly-MC/Mistly-Launcher) · [**Releases**](https://github.com/Mistly-MC/Mistly-Launcher/releases)

**Live status**

[![Status](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FMistly-MC%2FMistly-Status%2Fmain%2Fbadges/status.json&style=flat-square)](https://status.mistly.cc)
[![Website](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FMistly-MC%2FMistly-Status%2Fmain%2Fbadges/website.json&style=flat-square)](https://status.mistly.cc/history/website)
[![Docs](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FMistly-MC%2FMistly-Status%2Fmain%2Fbadges/docs.json&style=flat-square)](https://status.mistly.cc/history/docs)
[![Shop](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FMistly-MC%2FMistly-Status%2Fmain%2Fbadges/shop.json&style=flat-square)](https://status.mistly.cc/history/shop)
[![Bug tracker](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FMistly-MC%2FMistly-Status%2Fmain%2Fbadges/bug-tracker.json&style=flat-square)](https://status.mistly.cc/history/bug-tracker)

<img src="public/assets/readme/home.png" alt="Mistly home screen" width="800" />

<img src="public/assets/readme/versions.png" alt="Choose a version" width="395" /> <img src="public/assets/readme/discover.png" alt="Discover, with version and loader filters" width="395" />
<img src="public/assets/readme/profile.png" alt="The Profiles tab" width="395" /> <img src="public/assets/readme/servers.png" alt="The Servers tab" width="395" />

</div>

## 🖼️ Launcher screenshots

The screenshots shown on the site live in `public/assets/screens/<lang>/` (`en` and `fr`, 1180 × 720, night theme) and `public/assets/screens/<lang>/light/` (mist theme, shown when the site is in light mode): `home`, `discover`, `skin`, `profiles`, `gallery`, `servers`, `friends`, `versions`, `horizon` and `settings`. They make up the clickable launcher at the top of the home page (it starts on `home`); `home` is also the link preview image. The home page shows a WebP copy of each one (about 6 times lighter): after changing a PNG, run `python3 -c "from PIL import Image; import glob; [Image.open(p).convert('RGB').save(p[:-4] + '.webp', quality=92, method=6) for p in glob.glob('public/assets/screens/**/*.png', recursive=True)]"` (a test checks that every PNG has its WebP). The mist theme only keeps its WebP files: nothing serves its PNGs.
They are taken by the launcher itself (`MISTY_CAPTURE`, debug build), on a demo data folder (`MISTY_DATA_DIR`).

The README pictures are in `public/assets/readme/` (launcher 0.5: `home`, `versions`, `discover`, `profile`, `servers`, night theme, 1180 × 720); the launcher's README shows them too.

## 🗂️ Project structure

```
src/
├── main.rs            startup, routes, static files
├── routes.rs          pages, /docs, /shop, /api/latest, /download/*, /skin, /cape, /player
├── skins.rs           Minecraft profiles for the shop (Mojang API, mc-heads.net fallback)
├── seo.rs             JSON-LD, robots.txt, sitemap.xml
├── docs.rs            documentation pages (docs/<lang>/NN-slug.md)
├── legal.rs           legal notice, privacy policy, terms of use (legal/<fr|en>/*.md)
├── github.rs          GitHub releases + cache
├── i18n.rs            language negotiation and translations
├── markdown.rs        Markdown → safe HTML (release notes and docs)
├── format.rs          localized dates and sizes
├── scene.rs           pixel-art night scene and fog (SVG)
└── views/             HTML pages (maud)
    ├── layout.rs      <head>, navigation, footer
    ├── home.rs        home page
    ├── patch_notes.rs patch notes
    ├── shop.rs        the shop, shown when `SHOP_OPEN=1`
    ├── bientot.rs     the "Coming soon" page shown until then
    ├── docs.rs        documentation
    ├── not_found.rs   404
    └── icons.rs       SVG icons
locales/               one TOML file per language
docs/                  documentation, one folder per language (en is the reference)
legal/                 legal pages, in French and English (other languages show English)
public/
├── css/               base, layout, home, patch-notes, docs
├── js/site.js         smooth scrolling, navigation, animations
└── assets/            icon, Silkscreen font, screenshots
```

## 📄 License

The code is released under the [Misty License 1.0](LICENSE.txt), the same as the launcher and Mistly Client: free to use, modify and share, but not to sell. Versions published before it remain under the MIT License.
Contributing: see [CONTRIBUTING.md](CONTRIBUTING.md) and the [Code of Conduct](CODE_OF_CONDUCT.md).
The Silkscreen, Geist and Geist Mono fonts are distributed under the SIL Open Font License (see [public/assets/FONTS.md](public/assets/FONTS.md)).
[skinview3d](https://github.com/bs-community/skinview3d) (3D skin preview in the shop) is bundled under the [MIT License](public/vendor/skinview3d/LICENSE).

---

<div align="center">
<sub>
Mistly is an independent launcher and is not affiliated with Mojang Studios or Microsoft.<br/>
Minecraft is a trademark of Mojang AB.
</sub>
</div>
