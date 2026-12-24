//  ███╗   ███╗██╗███████╗████████╗██╗     ██╗   ██╗
//  ████╗ ████║██║██╔════╝╚══██╔══╝██║     ╚██╗ ██╔╝
//  ██╔████╔██║██║███████╗   ██║   ██║      ╚████╔╝
//  ██║╚██╔╝██║██║╚════██║   ██║   ██║       ╚██╔╝
//  ██║ ╚═╝ ██║██║███████║   ██║   ███████╗   ██║
//  ╚═╝     ╚═╝╚═╝╚══════╝   ╚═╝   ╚══════╝   ╚═╝
//
//  Mistly Web · https://mistly.cc
//  Code : https://github.com/Mistly-MC/Mistly-Web
//  Discord : https://discord.mistly.cc
//  Contact : hi@mistly.cc
//  Misty License 1.0 : free to use, modify and share, not to sell (LICENSE.txt)
//
//! Page d'accueil.

use super::icons;
use super::layout::{self, Head, Page};
use crate::format;
use crate::github::{Asset, Kind, Release};
use maud::{Markup, html};

/// Mod loaders proposés par le launcher.
const LOADERS: [&str; 6] = ["Forge", "NeoForge", "Fabric", "Quilt", "OptiFine", "LiteLoader"];

/// Partenaires de Mistly : nom, logo (public/assets/partners/<logo>.webp, carré) et lien, facultatif.
const PARTENAIRES: [(&str, &str, &str); 4] = [
    ("Lua Studio", "lua-studio", "https://discord.gg/nkk3VEBpzD"),
    ("CyberCookie", "cybercookie", "https://cybercookie.party"),
    ("Orion Studios", "orion-studio", "https://discord.gg/uwhPWkupbK"),
    ("Shattered SMP", "shattered-smp", "https://discord.gg/MVcdjxbhqV"),
];

/// `linux` : le visiteur est sous Linux, la version Linux passe devant (bouton blanc, carte
/// recommandée) ; sinon Windows.
/// `installateurs` : ce que téléchargent les boutons Installer (Windows) et Linux, avec le tag de
/// leur release (Linux : l'installateur, ou l'archive du launcher s'il n'est pas publié), puis le
/// paquet MSI de l'installateur Windows et la version macOS, s'ils sont publiés.
pub fn render(p: &Page, latest: Option<&Release>, installateurs: [Option<&(String, Asset)>; 4], downloads: u64, linux: bool) -> Markup {
    let tr = p.tr;
    let msi = installateurs[2].is_some();
    let main = html! {
        (hero(p, linux, msi, installateurs[3].is_some()))
        (chiffres(p, latest, downloads))
        (rayures())
        section.blk #features {
            div.col {
                (titre(&tr.feat_label, Some(6)))
                div.cells.c3 {
                    (cellule(icons::bolt(), &tr.c1_t, &tr.c1_p))
                    (cellule(icons::grid(), &tr.c2_t, &tr.c2_p))
                    (cellule(icons::user(), &tr.c3_t, &tr.c3_p))
                    (cellule(icons::refresh(), &tr.c4_t, &tr.c4_p))
                    (cellule(icons::globe(), &tr.c5_t, &tr.c5_p))
                    (cellule(icons::layers(), &tr.c6_t, &tr.c6_p))
                }
            }
        }
        (rayures())
        (pile(p))
        (rayures())
        (horizon(p))
        (rayures())
        (download(p, latest, installateurs, linux))
        (rayures())
        (partenaires(p))
        (rayures())
        (faq(p))
        (appel(p, linux, msi))
    };
    layout::render(
        p,
        Head {
            title: &tr.title,
            description: &tr.description,
            jsonld: Some(crate::seo::home_jsonld(p.site_url, tr, p.repo, latest)),
            css: &["home"],
            scripts: &["/js/sim.js"],
            body_class: "home",
        },
        main,
    )
}

/// Titre de section, avec un compteur en exposant (« Fonctionnalités ⁶ »).
fn titre(texte: &str, compte: Option<usize>) -> Markup {
    html! {
        h2.blk-title { (texte) @if let Some(n) = compte { sup { "(" (n) ")" } } }
    }
}

/// Bande hachurée entre deux sections.
fn rayures() -> Markup {
    html! { div.col.hatch aria-hidden="true" {} }
}

/// Le bouton principal (blanc) pour le système du visiteur. Sous Windows, avec un MSI publié, une
/// flèche au bout du bouton ouvre le choix du format (.exe ou .msi).
fn bouton_principal(p: &Page, linux: bool, msi: bool) -> Markup {
    let tr = p.tr;
    html! {
        @if linux {
            a.btn.play href="/download/linux" { (icons::linux()) (tr.hero_download_linux) }
        } @else if msi {
            div.btn-split {
                a.btn.play href="/download/setup" { (icons::windows()) (tr.hero_download_win) }
                details.dlfmt {
                    summary.btn.play aria-label=(tr.dl_format) title=(tr.dl_format) { (icons::chevron()) }
                    div.dlfmt-pop {
                        a href="/download/setup" { strong { ".exe" } span { (tr.dl_exe_t) } }
                        a href="/download/msi" { strong { ".msi" } span { (tr.dl_msi_t) } }
                    }
                }
            }
        } @else {
            a.btn.play href="/download/setup" { (icons::windows()) (tr.hero_download_win) }
        }
    }
}

fn hero(p: &Page, linux: bool, msi: bool, macos: bool) -> Markup {
    let tr = p.tr;
    html! {
        section.hero {
            div.col.hero-in {
                div.hero-logo {
                    img src="/assets/icone.png" alt="Mistly Launcher" width="84" height="84";
                    span.hero-word aria-hidden="true" { "MISTLY" sup.beta { "BETA" } }
                }
                h1 { (tr.hero_title_1) " " span.soft { (tr.hero_title_2) } }
                div.actions {
                    // le système du visiteur en blanc, l'autre au milieu, macOS toujours à droite
                    (bouton_principal(p, linux, msi))
                    @if linux {
                        a.btn href="/download/setup" { (icons::windows()) "Windows" }
                    } @else {
                        a.btn href="/download/linux" title=(tr.os_linux_p) { (icons::linux()) "Linux" }
                    }
                    @if macos {
                        a.btn href="/download/macos" title=(tr.os_macos_ok) { (icons::apple()) "macOS" }
                    } @else {
                        span.btn.os-soon aria-disabled="true" title=(tr.os_macos_p) { (icons::apple()) "macOS" span.badge { (tr.os_soon) } }
                    }
                }
            }
            // Le launcher, dans un cadre posé sur le paysage : on peut cliquer ses onglets
            (apercu(p))
        }
    }
}

/// Dernier appel à télécharger, sur un fond de caractères ASCII qui ondulent.
fn appel(p: &Page, linux: bool, msi: bool) -> Markup {
    let tr = p.tr;
    html! {
        section.blk.final-cta {
            div.col {
                div.cta-box {
                    pre.ascii-noise aria-hidden="true" {}
                    div.cta-body {
                        img src="/assets/icone.png" alt="" width="56" height="56";
                        h2 { (tr.cta_title) }
                        p { (tr.cta_text) }
                        div.actions {
                            (bouton_principal(p, linux, msi))
                            a.btn href=(p.lien("/docs")) { (tr.nav_docs) (icons::arrow_right()) }
                        }
                    }
                }
            }
        }
    }
}

/// Chiffres clés, en grandes cellules (téléchargements, versions, mod loaders, langues).
fn chiffres(p: &Page, latest: Option<&Release>, downloads: u64) -> Markup {
    let tr = p.tr;
    let mut cases: Vec<(String, &str)> = Vec::new();
    if downloads > 0 {
        cases.push((milliers(p, downloads), &tr.stat_downloads));
    }
    if let Some(n) = p.release_count {
        cases.push((n.to_string(), &tr.stat_releases));
    }
    cases.push((LOADERS.len().to_string(), &tr.stat_loaders));
    cases.push((crate::i18n::Lang::ALL.len().to_string(), &tr.stat_langs));
    if let Some(t) = latest.and_then(|r| r.asset(Kind::Setup)).map(|a| format::size(tr, a.size)) {
        cases.push((t, &tr.stat_size));
    }
    cases.truncate(4);
    html! {
        section.blk.numbers {
            div.col {
                p.caption { (tr.stat_title) }
                dl.cells.big-stats style=(format!("--n:{}", cases.len())) {
                    @for (v, k) in &cases {
                        div { dd { (v) } dt { (majuscule(k)) } }
                    }
                }
            }
        }
    }
}

fn majuscule(t: &str) -> String {
    let mut c = t.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// 2267 → « 2 267 » en français, « 2,267 » en anglais.
fn milliers(p: &Page, n: u64) -> String {
    let sep = match p.lang.code() {
        "en" | "zh" | "ja" | "ko" => ",",
        "es" | "it" | "pt" | "de" | "nl" | "tr" | "id" => ".",
        _ => "\u{202f}",
    };
    let chiffres = n.to_string();
    let mut out = String::new();
    for (i, c) in chiffres.chars().enumerate() {
        if i > 0 && (chiffres.len() - i).is_multiple_of(3) {
            out.push_str(sep);
        }
        out.push(c);
    }
    out
}

/// Une capture du launcher, en thème sombre et en thème clair : le CSS montre celle du thème du
/// site (`.th-dark` / `.th-light`), et le navigateur ne charge que celle qui s'affiche.
fn capture(p: &Page, nom: &str, alt: &str, chargement: &str) -> Markup {
    let dir = p.lang.screens_dir();
    let v = layout::ASSET_VERSION.as_str();
    html! {
        img.th-dark src=(format!("/assets/screens/{dir}/{nom}.webp?v={v}")) alt=(alt) width="1180" height="720" loading=(chargement) fetchpriority=[(chargement == "eager").then_some("high")];
        img.th-light src=(format!("/assets/screens/{dir}/light/{nom}.webp?v={v}")) alt=(alt) width="1180" height="720" loading="lazy";
    }
}

/// Zone cliquable posée sur la capture, en pixels de la capture (1180 × 720) : `x0, y0, x1, y1`,
/// l'écran qu'elle ouvre, et les écrans où elle existe (vide : tous).
struct Zone {
    r: (u32, u32, u32, u32),
    va: &'static str,
    sur: &'static [&'static str],
}

const fn z(x0: u32, y0: u32, x1: u32, y1: u32, va: &'static str, sur: &'static [&'static str]) -> Zone {
    Zone { r: (x0, y0, x1, y1), va, sur }
}

/// Zones cliquables des captures (launcher 0.5, 1180 × 720) : le logo et les icônes de la barre
/// du haut sur tous les écrans, et sur l'accueil le choix de version, l'onglet Horizon et les
/// cartes (amis, profils récents). Les icônes sont les mêmes dans toutes les
/// langues ; `dir` reste pour des captures qui en dépendraient.
fn zones(_dir: &str) -> Vec<Zone> {
    let icones: [(u32, &'static str); 8] = [
        (550, "home"),
        (602, "discover"),
        (654, "skin"),
        (706, "profiles"),
        (758, "servers"),
        (810, "friends"),
        (862, "gallery"),
        (914, "settings"),
    ];
    let mut v = vec![
        z(24, 18, 64, 58, "home", &[]),
        // accueil : choix de la version, Horizon, cartes
        z(295, 363, 571, 431, "versions", &["home"]),
        z(380, 20, 456, 56, "horizon", &["home"]),
        z(800, 172, 1140, 315, "friends", &["home"]),
        z(40, 598, 1140, 694, "profiles", &["home"]),
        // fenêtre de choix (versions, Horizon) : la croix ramène à l'accueil
        z(1096, 96, 1140, 140, "home", &["versions", "horizon"]),
    ];
    v.extend(icones.iter().map(|&(x0, va)| z(x0, 16, x0 + 44, 60, va, &[])));
    v
}

/// Le launcher en haut de la page, dont on peut cliquer les onglets (une capture par écran, rien
/// ne marche vraiment). Les pastilles en dessous font la même chose, et suffisent sur téléphone.
fn apercu(p: &Page) -> Markup {
    let tr = p.tr;
    let ecrans: [(&str, &str, &str); 10] = [
        ("home", &tr.gal_home_t, &tr.gal_home_p),
        ("discover", &tr.gal_discover_t, &tr.gal_discover_p),
        ("skin", &tr.gal_skin_t, &tr.gal_skin_p),
        ("profiles", &tr.gal_profiles_t, &tr.gal_profiles_p),
        ("gallery", &tr.gal_gallery_t, &tr.gal_gallery_p),
        ("servers", &tr.gal_servers_t, &tr.gal_servers_p),
        ("friends", &tr.gal_friends_t, &tr.gal_friends_p),
        ("versions", &tr.gal_versions_t, &tr.gal_versions_p),
        ("settings", &tr.gal_settings_t, &tr.gal_settings_p),
        ("horizon", &tr.hz_label, &tr.alt_horizon),
    ];
    let pct = |v: u32, total: u32| format!("{:.3}%", v as f64 * 100.0 / total as f64);
    html! {
        div.col.hero-shot-wrap #preview data-sim {
            figure.hero-shot {
                // les zones se placent sur la capture elle-même, pas sur le cadre (qui a une marge)
                div.sim-screen role="group" aria-label=(tr.prev_hint) {
                    @for (i, (nom, t, d)) in ecrans.iter().enumerate() {
                        div.sim-view data-view=(nom) data-t=(t) data-p=(d) hidden[i > 0] {
                            (capture(p, nom, t, if i == 0 { "eager" } else { "lazy" }))
                        }
                    }
                    // transition : un nuage en pixels traverse l'écran (dessiné par sim.js)
                    canvas.sim-nuage aria-hidden="true" {}
                    @for zone in zones(p.lang.screens_dir()) {
                        @let (x0, y0, x1, y1) = zone.r;
                        @let t = ecrans.iter().find(|e| e.0 == zone.va).map(|e| e.1).unwrap_or_default();
                        button.sim-hot type="button" data-go=(zone.va) data-on=(zone.sur.join(" ")) aria-label=(t) title=(t)
                            hidden[!zone.sur.is_empty() && !zone.sur.contains(&ecrans[0].0)]
                            style=(format!("left:{};top:{};width:{};height:{}", pct(x0, 1180), pct(y0, 720), pct(x1 - x0, 1180), pct(y1 - y0, 720))) {}
                    }
                }
            }
            div.sim-bar {
                div.sim-tabs role="tablist" {
                    @for (i, (nom, t, _)) in ecrans.iter().take(9).enumerate() {
                        button.chip type="button" role="tab" data-go=(nom) aria-selected=(if i == 0 { "true" } else { "false" }) { (t) }
                    }
                }
                p.sim-cap aria-live="polite" { strong { (ecrans[0].1) } " " span { (ecrans[0].2) } }
            }
        }
    }
}

fn cellule(icon: Markup, title: &str, text: &str) -> Markup {
    html! {
        div.cell.reveal {
            span.ico { (icon) }
            h3 { (title) }
            p { (text) }
        }
    }
}

/// Pastille de la pile : texte et couleur facultative
type Pastille<'a> = (&'a str, Option<&'a str>);

/// Compatibilité, présentée comme une liste de technologies : une ligne par sujet, des pastilles.
fn pile(p: &Page) -> Markup {
    let tr = p.tr;
    let langues: Vec<&str> = crate::i18n::Lang::ALL.iter().map(|l| l.tr().lang_name.as_str()).collect();
    let lignes: [(&str, Vec<Pastille>); 4] = [
        (&tr.stack_loaders, LOADERS.iter().map(|l| (*l, None)).collect()),
        (&tr.load_sources, vec![("Modrinth", Some("#1bd96a")), ("CurseForge", Some("#f16436"))]),
        (&tr.stack_system, vec![("Windows 10", None), ("Windows 11", None), ("Linux x86_64", None), ("Java auto", None)]),
        (&tr.stack_langs, langues.iter().map(|l| (*l, None)).collect()),
    ];
    html! {
        section.blk #loaders {
            div.col {
                (titre(&tr.load_label, None))
                p.blk-lead { (tr.load_title) }
                div.stack {
                    @for (i, (nom, puces)) in lignes.iter().enumerate() {
                        div.row {
                            span.k { span.n { (format!("{:02}", i + 1)) } (nom) }
                            div.chips {
                                @for (t, c) in puces {
                                    span.chip { @if let Some(c) = c { i.sw style=(format!("--c:{c}")) {} } (t) }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Horizon : Minecraft réécrit en Rust, jouable depuis le launcher.
fn horizon(p: &Page) -> Markup {
    let tr = p.tr;
    html! {
        section.blk #horizon {
            div.col {
                (titre(&tr.hz_label, None))
                div.cells.hz {
                    figure.shot.reveal { div.frame { (capture(p, "horizon", &tr.alt_horizon, "lazy")) } }
                    div.cell.hz-copy {
                        h3 { (tr.hz_title) }
                        ul.hz-points {
                            li { (icons::check()) (tr.hz_p1) }
                            li { (icons::check()) (tr.hz_p2) }
                            li { (icons::check()) (tr.hz_p3) }
                        }
                        a.more href="https://playhorizon.dev" target="_blank" rel="noopener" { (tr.hz_site) (icons::external()) }
                        p.hz-note { (tr.hz_note) }
                    }
                }
            }
        }
    }
}

fn download(p: &Page, latest: Option<&Release>, [installateur, installateur_linux, msi, macos]: [Option<&(String, Asset)>; 4], linux: bool) -> Markup {
    let tr = p.tr;
    let meta = |kind: Kind| -> Option<String> {
        let r = latest?;
        let a = r.asset(kind)?;
        Some(format!("{} · {}", r.tag_name, format::size(tr, a.size)))
    };
    // la carte Linux : en tête et recommandée pour un visiteur sous Linux, après macOS sinon
    let carte_linux = html! {
        a.dl-card.main[linux] href="/download/linux" {
            span.top { (icons::linux()) "Linux" @if linux { span.pill { (tr.recommended) } } }
            span.txt { (tr.os_linux_p) }
            @if let Some((tag, a)) = installateur_linux { span.m { (tag) " · " (format::size(tr, a.size)) " · .tar.gz" } }
        }
    };
    html! {
        section.blk #download {
            div.col {
                (titre(&tr.dl_label, None))
                p.blk-lead { (tr.dl_text) }
                div.cells.c3.dl {
                    @if linux { (carte_linux) }
                    // la carte entière télécharge le .exe ; avec un MSI publié, on choisit le format en bas
                    div.dl-card.dl-pair.main[!linux] {
                        a.dl-stretch href="/download/setup" {
                            span.top { (icons::download()) (tr.inst_t) @if !linux { span.pill { (tr.recommended) } } }
                            span.txt { (tr.inst_p) }
                        }
                        @if let Some((tag, a)) = installateur {
                            span.m {
                                (tag) " · " (format::size(tr, a.size)) " · "
                                @if msi.is_some() {
                                    a.dl-fmt href="/download/setup" title=(tr.dl_exe_t) { ".exe" }
                                    " "
                                    a.dl-fmt href="/download/msi" title=(tr.dl_msi_t) { ".msi" }
                                } @else { ".exe" }
                            }
                        }
                    }
                    a.dl-card href="/download/portable" {
                        span.top { (icons::archive()) (tr.port_t) }
                        span.txt { (tr.port_p) }
                        @if let Some(m) = meta(Kind::Portable) { span.m { (m) " · .zip" } }
                    }
                    @if !linux { (carte_linux) }
                    @if let Some((tag, a)) = macos {
                        a.dl-card href="/download/macos" {
                            span.top { (icons::apple()) "macOS" }
                            span.txt { (tr.os_macos_ok) }
                            span.m { (tag) " · " (format::size(tr, a.size)) " · .dmg" }
                        }
                    } @else {
                        div.dl-card.soon aria-disabled="true" {
                            span.top { (icons::apple()) "macOS" span.badge { (tr.os_soon) } }
                            span.txt { (tr.os_macos_p) }
                        }
                    }
                    a.dl-card href="/patch-notes" {
                        span.top { (icons::notes()) (tr.notes_t) }
                        span.txt { (tr.notes_p) }
                    }
                    a.dl-card href=(p.releases_url()) target="_blank" rel="noopener" {
                        span.top { (icons::github()) (tr.github_t) (icons::external()) }
                        span.txt { (tr.github_p) }
                    }
                }
                (installation_cli(p, linux))
            }
        }
    }
}

/// Installation en une commande : `/install.sh` (Linux) et `/install.ps1` (Windows, PowerShell).
fn installation_cli(p: &Page, linux: bool) -> Markup {
    let tr = p.tr;
    let site = p.site_url.trim_end_matches('/');
    let commande = |icone: Markup, os: &str, cmd: String| html! {
        div.cli-cmd {
            span.top { (icone) (os) }
            div.cli-ligne {
                code { (cmd) }
                button.cli-copier type="button" data-copy=(cmd) data-copied=(tr.cli_copied) aria-label=(tr.cli_copy) title=(tr.cli_copy) { (icons::copy()) }
            }
        }
    };
    let linux_cmd = commande(icons::linux(), "Linux", format!("curl -fsSL {site}/install.sh | sh"));
    let windows_cmd = commande(icons::windows(), "Windows (PowerShell)", format!("irm {site}/install.ps1 | iex"));
    html! {
        div.cli #install {
            h3 { (tr.cli_title) }
            p.muted { (tr.cli_text) }
            div.cells.c2 {
                @if linux { (linux_cmd) (windows_cmd) } @else { (windows_cmd) (linux_cmd) }
            }
        }
    }
}

/// Les partenaires de Mistly, une case par logo (cliquable si on a leur lien).
fn partenaires(p: &Page) -> Markup {
    html! {
        section.blk #partners {
            div.col {
                (titre(&p.tr.partners_title, Some(PARTENAIRES.len())))
                div.cells.c4.partners {
                    @for (nom, logo, lien) in PARTENAIRES {
                        a.cell href=(lien) target="_blank" rel="noopener" {
                            img src=(format!("/assets/partners/{logo}.webp?v={}", *layout::ASSET_VERSION)) alt="" width="64" height="64" loading="lazy";
                            h3 { (nom) }
                            (icons::external())
                        }
                    }
                }
            }
        }
    }
}

fn faq(p: &Page) -> Markup {
    let tr = p.tr;
    let qa = [
        (&tr.q1, &tr.a1),
        (&tr.q2, &tr.a2),
        (&tr.q3, &tr.a3),
        (&tr.q4, &tr.a4),
        (&tr.q5, &tr.a5),
    ];
    html! {
        section.blk #faq {
            div.col {
                (titre(&tr.faq_title, Some(qa.len())))
                div.qa {
                    @for (q, a) in qa {
                        // name : une seule question ouverte à la fois (ouvrir l'une ferme l'autre)
                        details name="faq" { summary { span { (q) } (icons::chevron()) } p { (a) } }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Chaque partenaire a son logo.
    #[test]
    fn logos_partenaires() {
        for (nom, logo, _) in super::PARTENAIRES {
            let f = format!("{}/public/assets/partners/{logo}.webp", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&f).exists(), "logo manquant pour {nom}");
        }
    }

    /// Chaque capture PNG a sa copie WebP (celle que montre l'accueil) : voir le README.
    #[test]
    fn captures_webp() {
        fn parcourir(dossier: &std::path::Path) {
            for entree in std::fs::read_dir(dossier).unwrap().flatten() {
                let chemin = entree.path();
                if chemin.is_dir() {
                    parcourir(&chemin);
                } else if chemin.extension().is_some_and(|e| e == "png") {
                    assert!(chemin.with_extension("webp").exists(), "WebP manquant pour {}", chemin.display());
                }
            }
        }
        parcourir(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/public/assets/screens")));
    }
}
