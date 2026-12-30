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
//! Squelette commun : <head>, barre de navigation et pied de page.

use super::icons;
use crate::i18n::{Lang, Tr};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use std::sync::LazyLock;

/// « MISTLY » en lettres de blocs ASCII, en bas de chaque page (site.js y fait passer une vague de
/// lumière). Affiché en JetBrains Mono, qui a tous ces caractères (█, ╗, ═…) avec la même largeur :
/// sans elle, le navigateur en prend une autre et les lettres se décalent.
pub const BANNER: &str = "\
███╗   ███╗ ██╗ ███████╗ ████████╗ ██╗      ██╗   ██╗
████╗ ████║ ██║ ██╔════╝ ╚══██╔══╝ ██║      ╚██╗ ██╔╝
██╔████╔██║ ██║ ███████╗    ██║    ██║       ╚████╔╝
██║╚██╔╝██║ ██║ ╚════██║    ██║    ██║        ╚██╔╝
██║ ╚═╝ ██║ ██║ ███████║    ██║    ███████╗    ██║
╚═╝     ╚═╝ ╚═╝ ╚══════╝    ╚═╝    ╚══════╝    ╚═╝";

/// Codes de vérification des outils pour webmasters : Google, Bing, Yandex.
static VERIFS: LazyLock<(Option<String>, Option<String>, Option<String>)> = LazyLock::new(|| {
    let lire = |k: &str| std::env::var(k).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
    (lire("GOOGLE_SITE_VERIFICATION"), lire("BING_SITE_VERIFICATION"), lire("YANDEX_VERIFICATION"))
});

/// Serveur Discord de Mistly.
/// Lien Discord affiché partout (site, launcher, mod) : le sous-domaine `discord.` renvoie vers
/// l'invitation du moment (`DISCORD_INVITE`), qu'on peut changer sans toucher aux liens.
/// Script en ligne du <head> (thème et saison avant le premier affichage, sans flash). Autorisé
/// par la CSP grâce à son empreinte (`main::csp`) : le modifier ne demande rien d'autre.
pub const SCRIPT_TETE: &str = "document.documentElement.classList.add('js');try{var m=document.cookie.match(/(?:^|; )mistly-theme=(light|dark)/),t=m?m[1]:localStorage.getItem('theme');if(t==='light'||t==='dark')document.documentElement.dataset.theme=t}catch(e){}try{var q=new URLSearchParams(location.search).get('season'),mo=new Date().getMonth(),s=q||(mo===11?'xmas':mo===9?'halloween':'');if(!q&&s&&localStorage.getItem('season-off')===s){document.documentElement.dataset.seasonOff=s;s=''}if(s==='xmas'||s==='halloween')document.documentElement.dataset.season=s}catch(e){}";

pub const DISCORD_URL: &str = "https://discord.mistly.cc";
/// Lien « Jobs » du bas de page.
pub const JOBS_URL: &str = "https://www.youtube.com/watch?v=xvFZjo5PgG0";
/// Adresse e-mail de contact de Mistly.
pub const CONTACT_EMAIL: &str = "hi@mistly.cc";
/// L'invitation Discord vers laquelle renvoie `discord.mistly.cc`.
pub const DISCORD_INVITE: &str = "https://discord.gg/D2ZfcYMxUm";

/// Page de dons (Buy Me a Coffee). `DONATE_URL` la remplace ; vide, le bouton disparaît.
pub static DONATE_URL: LazyLock<Option<String>> = LazyLock::new(|| match std::env::var("DONATE_URL") {
    Ok(v) => Some(v.trim().to_string()).filter(|v| !v.is_empty()),
    Err(_) => Some("https://buymeacoffee.com/EnderMythex".to_string()),
});

/// Page de statut (repo Mistly-Status, hors du serveur du site). Les liens « Statut » y mènent et
/// `/status` y redirige. `STATUS_URL` la remplace.
pub static STATUS_URL: LazyLock<String> = LazyLock::new(|| {
    std::env::var("STATUS_URL")
        .ok()
        .map(|v| v.trim().trim_end_matches('/').to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "https://status.mistly.cc".to_string())
});

/// Adresse de la boutique sur son sous-domaine (`SHOP_URL`, ex. `https://shop.mistly.cc`).
/// Réglée, les liens de la boutique y mènent et `/shop` y redirige ; sinon elle reste sur `/shop`.
pub static SHOP_URL: LazyLock<Option<String>> = LazyLock::new(|| {
    std::env::var("SHOP_URL").ok().map(|v| v.trim().trim_end_matches('/').to_string()).filter(|v| !v.is_empty())
});

/// La boutique est-elle ouverte ? `SHOP_OPEN=1` la montre ; sinon toutes ses pages mènent à la page
/// d'attente (views/bientot.rs).
pub static SHOP_OUVERTE: LazyLock<bool> = LazyLock::new(|| std::env::var("SHOP_OPEN").is_ok_and(|v| matches!(v.trim(), "1" | "true" | "yes")));

/// Adresse de la documentation sur son sous-domaine (`DOCS_URL`, ex. `https://docs.mistly.cc`).
/// Réglée, les liens de la doc y mènent et `/docs` y redirige ; sinon elle reste sur `/docs`.
pub static DOCS_URL: LazyLock<Option<String>> = LazyLock::new(|| {
    std::env::var("DOCS_URL").ok().map(|v| v.trim().trim_end_matches('/').to_string()).filter(|v| !v.is_empty())
});

/// L'organisation GitHub de Mistly (launcher, client, site).
pub const GITHUB_ORG_URL: &str = "https://github.com/Mistly-MC";

/// Le projet Horizon, crédité dans le bas de page.
const HORIZON_URL: &str = "https://github.com/horizon-rust/horizon";

/// Le mod Hotwire, proposé par le launcher : son accord demande le crédit avec ces liens.
const HOTWIRE_URL: &str = "https://modrinth.com/mod/irenehotwire";
const HOTWIRE_GITHUB_URL: &str = "https://github.com/dearIrene/hotwire-public";

/// Ajouté aux adresses des CSS et du JS (`?v=`) : change à chaque démarrage du serveur,
/// donc à chaque déploiement, pour que les navigateurs ne gardent pas d'anciennes versions en cache.
pub static ASSET_VERSION: LazyLock<String> = LazyLock::new(|| {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_default()
});

/// Ce dont toutes les pages ont besoin.
pub struct Page<'a> {
    pub lang: Lang,
    pub tr: &'static Tr,
    /// Chemin courant (sans paramètres), pour les liens de changement de langue.
    pub path: &'a str,
    /// Nombre de versions publiées, affiché à côté de « Patch notes ».
    pub release_count: Option<usize>,
    /// `owner/repo` du launcher sur GitHub.
    pub repo: &'a str,
    /// Paysage de fond (SVG en pixel art, le même que dans le launcher).
    pub scene: &'a str,
    /// Adresse publique du site, sans `/` final (balises canoniques, Open Graph, sitemap).
    pub site_url: &'a str,
    /// Préfixe des liens internes de la navigation et du pied de page : vide sur le site, l'adresse
    /// du site principal sur le sous-domaine de statut (où `/#features` mènerait au statut).
    pub base: &'a str,
    /// La page est servie sur le sous-domaine de la boutique (`shop.<domaine>`) : ses liens
    /// internes se passent de `/shop`.
    pub boutique: bool,
    /// La page est servie sur le sous-domaine de la documentation (`docs.<domaine>`).
    pub docs: bool,
}

impl Page<'_> {
    /// Un lien interne (`/docs`…), absolu sur le sous-domaine de statut ; une adresse complète est
    /// gardée telle quelle.
    /// Un lien vers la boutique : `""` (l'accueil) ou une catégorie (`capes`…). À la racine du
    /// sous-domaine quand on y est, sur `SHOP_URL` quand elle est réglée, sinon sur `/shop`.
    pub fn boutique(&self, page: &str) -> String {
        let page = page.trim_matches('/');
        let suite = if page.is_empty() { String::new() } else { format!("/{page}") };
        if self.boutique {
            if suite.is_empty() { "/".into() } else { suite }
        } else if let Some(url) = SHOP_URL.as_deref() {
            format!("{url}{}", if suite.is_empty() { "/" } else { &suite })
        } else {
            format!("{}/shop{suite}", self.base)
        }
    }

    /// Un lien vers la documentation : `""` (l'accueil) ou une page (`installation`, avec une
    /// ancre éventuelle). Comme pour la boutique : à la racine du sous-domaine quand on y est, sur
    /// `DOCS_URL` quand elle est réglée, sinon sur `/docs`.
    pub fn doc(&self, page: &str) -> String {
        let page = page.trim_start_matches('/');
        let suite = if page.is_empty() { String::new() } else { format!("/{page}") };
        if self.docs {
            if suite.is_empty() { "/".into() } else { suite }
        } else if let Some(url) = DOCS_URL.as_deref() {
            format!("{url}{}", if suite.is_empty() { "/" } else { &suite })
        } else {
            format!("{}/docs{suite}", self.base)
        }
    }

    /// Un lien interne (`/docs`…). La doc et la boutique suivent leur sous-domaine ; le reste est
    /// absolu sur les sous-domaines (où `/#features` mènerait ailleurs). Une adresse complète
    /// est gardée telle quelle.
    pub fn lien(&self, chemin: &str) -> String {
        for (prefixe, docs) in [("/docs", true), ("/shop", false)] {
            if let Some(reste) = chemin.strip_prefix(prefixe)
                && (reste.is_empty() || reste.starts_with('/') || reste.starts_with('?') || reste.starts_with('#'))
            {
                let reste = reste.trim_start_matches('/');
                return if docs { self.doc(reste) } else { self.boutique(reste) };
            }
        }
        if chemin.starts_with('/') { format!("{}{chemin}", self.base) } else { chemin.to_string() }
    }
    pub fn github_url(&self) -> String {
        format!("https://github.com/{}", self.repo)
    }
    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/releases", self.repo)
    }
}

pub struct Head<'a> {
    pub title: &'a str,
    /// Description de la page pour les moteurs de recherche et les aperçus de liens.
    pub description: &'a str,
    /// Données structurées JSON-LD (déjà sérialisées), pour les moteurs de recherche.
    pub jsonld: Option<String>,
    /// Feuilles de style propres à la page, en plus de base.css et layout.css.
    pub css: &'a [&'a str],
    /// Scripts propres à la page, chargés avant site.js.
    pub scripts: &'a [&'a str],
    pub body_class: &'a str,
}

pub fn render(p: &Page, head: Head, main: Markup) -> Markup {
    let tr = p.tr;
    html! {
        (DOCTYPE)
        html lang=(p.lang.code()) {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (head.title) }
                meta name="description" content=(head.description);
                meta name="keywords" content=(crate::seo::KEYWORDS);
                meta name="author" content="Mistly";
                meta name="theme-color" content="#09090b" media="(prefers-color-scheme: dark)";
                meta name="theme-color" content="#f6f7fb" media="(prefers-color-scheme: light)";
                meta name="color-scheme" content="dark light";
                meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1, max-video-preview:-1";
                meta name="application-name" content="Mistly Launcher";
                meta name="apple-mobile-web-app-title" content="Mistly";
                // Codes de vérification des outils pour webmasters (Google, Bing, Yandex), s'ils sont réglés
                @if let Some(c) = &VERIFS.0 { meta name="google-site-verification" content=(c); }
                @if let Some(c) = &VERIFS.1 { meta name="msvalidate.01" content=(c); }
                @if let Some(c) = &VERIFS.2 { meta name="yandex-verification" content=(c); }
                link rel="manifest" href=(format!("/site.webmanifest?lang={}", p.lang.code()));
                // Une URL par langue (?lang=xx) : la canonique pointe sur la langue affichée,
                // et les variantes hreflang annoncent les autres à Google.
                @let base = format!("{}{}", p.site_url, p.path);
                @let canonical = format!("{base}?lang={}", p.lang.code());
                link rel="canonical" href=(canonical);
                @for l in Lang::ALL {
                    link rel="alternate" hreflang=(l.code()) href=(format!("{base}?lang={}", l.code()));
                }
                link rel="alternate" hreflang="x-default" href=(base);
                // Aperçus de liens (Discord, réseaux sociaux…)
                @let image = format!("{}/assets/og/{}.jpg?v={}", p.site_url, p.lang.code(), ASSET_VERSION.as_str());
                meta property="og:type" content="website";
                meta property="og:site_name" content="Mistly Launcher";
                meta property="og:title" content=(head.title);
                meta property="og:description" content=(head.description);
                meta property="og:url" content=(canonical);
                meta property="og:image" content=(image);
                meta property="og:image:width" content="1200";
                meta property="og:image:height" content="630";
                meta property="og:image:type" content="image/jpeg";
                meta property="og:image:alt" content=(format!("Mistly Launcher – {}{}", tr.hero_title_1, tr.hero_title_2));
                meta property="og:locale" content=(tr.og_locale);
                meta name="twitter:card" content="summary_large_image";
                meta name="twitter:title" content=(head.title);
                meta name="twitter:description" content=(head.description);
                meta name="twitter:image" content=(image);
                link rel="icon" href="/assets/icone.png";
                link rel="apple-touch-icon" href="/assets/icone.png";
                @if let Some(json) = &head.jsonld {
                    script type="application/ld+json" { (PreEscaped(json)) }
                }
                link rel="preload" href="/assets/Geist-latin.woff2" as="font" type="font/woff2" crossorigin;
                @let v = ASSET_VERSION.as_str();
                link rel="stylesheet" href=(format!("/css/base.css?v={v}"));
                link rel="stylesheet" href=(format!("/css/layout.css?v={v}"));
                @for css in head.css { link rel="stylesheet" href=(format!("/css/{css}.css?v={v}")); }
                // Le thème choisi (clair ou sombre) est posé avant l'affichage, sans clignotement ;
                // la saison aussi (tout décembre : Noël, tout octobre : Halloween, à la date du
                // visiteur ; `?season=xmas|halloween|none` pour essayer)
                script { (PreEscaped(SCRIPT_TETE)) }
                @for js in head.scripts { script src=(format!("{js}?v={v}")) defer {} }
                script src=(format!("/js/site.js?v={v}")) defer {}
            }
            body class=(head.body_class) {
                // Le paysage du launcher (pixel art), et par-dessus une brume en caractères ASCII qui
                // dérive (dessinée par site.js).
                div.page-sky aria-hidden="true" { (PreEscaped(p.scene)) canvas.ascii-bg {} }
                // Les deux traits verticaux qui bordent la colonne du site
                div.rails aria-hidden="true" {}
                (telechargement(p))
                (nav(p))
                main #main { (main) }
                (footer(p))
                (cookies(p))
            }
        }
    }
}

/// Le message sur les cookies, petit et dans un coin : caché par défaut, montré par site.js tant
/// qu'il n'a pas été accepté (sans script, il ne s'affiche pas et ne pourrait pas se fermer). Le
/// site n'a que des cookies de fonctionnement : rien à refuser, il informe seulement.
fn cookies(p: &Page) -> Markup {
    let tr = p.tr;
    html! {
        aside.cookies #cookies aria-label="Cookies" hidden {
            p { (tr.cookies_p) " " a href=(p.lien("/privacy")) { (tr.cookies_more) } }
            button.btn.play.sm type="button" data-cookies-ok { (tr.cookies_ok) }
        }
    }
}

/// L'écran plein qui s'ouvre quand on télécharge le launcher : un nuage qui se forme en caractères
/// ASCII, une barre de progression, puis les trois étapes pour installer (site.js l'anime).
fn telechargement(p: &Page) -> Markup {
    let tr = p.tr;
    html! {
        div.dlx #dlx role="dialog" aria-modal="true" aria-labelledby="dlx-title" hidden {
            canvas.dlx-art aria-hidden="true" {}
            div.dlx-panel {
                h2 #dlx-title { (tr.dlx_title) }
                p.dlx-sub { (tr.dlx_sub) }
                div.dlx-bar aria-hidden="true" {
                    span.dlx-label data-preparing=(tr.dlx_preparing) data-started=(tr.dlx_started) { (tr.dlx_preparing) }
                    code.dlx-track {}
                    span.dlx-pct { "0%" }
                }
                // Windows : l'exe n'est pas signé, SmartScreen peut le bloquer (masqué pour Linux, site.js)
                p.dlx-warn #dlx-warn role="note" {
                    (icons::alert())
                    span { strong { (tr.dlx_unsigned) } " " (tr.dlx_smartscreen) }
                }
                ol.dlx-steps {
                    li { span.n { "01" } (tr.dlx_s1) }
                    li { span.n { "02" } span.s2 data-setup=(tr.dlx_s2_setup) data-portable=(tr.dlx_s2_port) data-linux=(tr.dlx_s2_linux) { (tr.dlx_s2_setup) } }
                    li { span.n { "03" } (tr.dlx_s3) }
                }
                div.dlx-actions {
                    span.dlx-retry { (tr.dlx_retry) " " a #dlx-again href=(p.lien("/download/setup")) { (tr.dlx_retry_link) } }
                    a.dlx-guide href=(p.lien("/docs/installation")) { (tr.dlx_guide) (icons::arrow_right()) }
                }
                button.btn.dlx-close type="button" data-dlx-close { (tr.dlx_close) " " kbd { "Esc" } }
            }
        }
    }
}

/// Le menu de la documentation, ouvert au survol du lien « Docs » (ou au clavier) : deux pages à
/// la une en cartes, les pages les plus lues, puis les liens vers le reste du site.
fn docs_menu(p: &Page) -> Markup {
    let tr = p.tr;
    let docs = crate::docs::get(p.lang);
    let titre = |slug: &str| docs.find(slug).map_or(slug.to_string(), |i| docs.pages[i].title.clone());
    let pages: [(&str, Markup); 7] = [
        ("installation", icons::download()),
        ("first-launch", icons::bolt()),
        ("profiles", icons::layers()),
        ("mods-and-content", icons::package()),
        ("modpacks", icons::archive()),
        ("skins", icons::shirt()),
        ("troubleshooting", icons::alert()),
    ];
    html! {
        div.navdd {
            a.navdd-btn href=(p.lien("/docs")) aria-current=[p.path.starts_with("/docs").then_some("page")] aria-haspopup="true" {
                (tr.nav_docs) (icons::chevron())
            }
            div.mega {
                div.mega-feat {
                    a.feat.f-client href=(p.lien("/docs/mistly-client")) {
                        span.k { (tr.mega_new) }
                        strong { "Mistly Client" }
                        span.d { (tr.mega_client_p) }
                        i aria-hidden="true" {}
                    }
                    a.feat.f-horizon href=(p.lien("/docs/horizon")) {
                        span.k { (tr.mega_new) }
                        strong { "Horizon" }
                        span.d { (tr.mega_horizon_p) }
                        i aria-hidden="true" {}
                    }
                }
                div.mega-col {
                    span.mega-t { (tr.docs_label) }
                    @for (slug, ic) in pages {
                        a href=(p.lien(&format!("/docs/{slug}"))) { (ic) span { (titre(slug)) } }
                    }
                    a.mega-all href=(p.lien("/docs")) { (tr.mega_all) (icons::arrow_right()) }
                }
                div.mega-col {
                    span.mega-t { "Mistly" }
                    a href=(p.lien("/patch-notes")) { (icons::notes()) span { (tr.nav_patch_notes) } }
                    a href=(STATUS_URL.as_str()) { (icons::globe()) span { (tr.nav_status) } }
                    a href=(p.boutique("")) { (icons::bag()) span { (tr.nav_shop) } }
                    a href=(p.lien("/roadmap")) { (icons::layers()) span { (tr.nav_roadmap) } }
                    a href=(p.lien("/articles")) { (icons::notes()) span { (tr.nav_blog) } }
                    a href=(p.lien("/brand")) { (icons::palette()) span { (tr.nav_brand) } }
                    @if let Some(url) = DONATE_URL.as_deref() {
                        a href=(url) target="_blank" rel="noopener" { (icons::heart()) span { (tr.nav_donate) } }
                    }
                    a href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) span { "Discord" } }
                    a href=(GITHUB_ORG_URL) target="_blank" rel="noopener" { (icons::github()) span { "GitHub" } }
                }
            }
        }
    }
}

/// Le menu de la boutique, ouvert au survol du lien « Boutique » : la nouveauté en grand, puis les
/// catégories en vignettes avec leurs cosmétiques (images de public/assets/presentation).
fn shop_menu(p: &Page) -> Markup {
    let tr = p.tr;
    let image = |nom: &str| format!("/assets/presentation/{nom}.jpg?v={}", ASSET_VERSION.as_str());
    // la dernière valeur : la hauteur de l'image qui reste au centre de la vignette
    let tuiles: [(&str, &str, &str, &str); 4] = [
        ("capes", &tr.shop_cat_capes, "cape-mistly", "66%"),
        ("hats", &tr.shop_cat_hats, "cloudly", "30%"),
        ("emotes", &tr.shop_cat_emotes, "salut", "16%"),
        ("pets", &tr.shop_cat_pets, "minime", "62%"),
    ];
    html! {
        div.navdd.shopdd {
            a.navdd-btn href=(p.boutique("")) aria-current=[p.path.starts_with("/shop").then_some("page")] aria-haspopup="true" {
                (tr.nav_shop) (icons::chevron())
            }
            div.mega.mega-shop {
                a.shop-feat href=(p.boutique("item/hug")) {
                    img src=(image("calin")) alt="" width="600" height="475" loading="lazy";
                    span.shop-feat-txt {
                        span.k { (tr.shop_new) }
                        strong { (tr.shop_anim_hug) }
                        span.d { (tr.shop_emote_hug_p) }
                    }
                }
                div.shop-side {
                    span.mega-t { (tr.nav_shop) }
                    p.shop-mega-p { (tr.shop_mega_p) }
                    div.shop-tiles {
                        @for (slug, nom, img, y) in tuiles {
                            a.shop-tile href=(p.boutique(slug)) {
                                img src=(image(img)) alt="" width="600" height="475" loading="lazy" style=(format!("object-position:center {y}"));
                                span { (nom) }
                            }
                        }
                    }
                    div.shop-mega-links {
                        a href=(p.boutique("")) { (icons::bag()) span { (tr.shop_mega_all) } (icons::arrow_right()) }
                        a href=(p.boutique("capes")) { (icons::user()) span { (tr.shop_mega_try) } (icons::arrow_right()) }
                    }
                }
            }
        }
    }
}

fn nav(p: &Page) -> Markup {
    let tr = p.tr;
    let on_notes = p.path.starts_with("/patch-notes");
    html! {
        header.nav #top {
            div.col.nav-in {
                a.brand href=(p.lien("/")) { img src="/assets/icone.png" alt="" width="30" height="30"; span { "Mistly" } }
                nav.links aria-label="Navigation" {
                    a href=(p.lien("/#features")) { (tr.nav_features) }
                    a href=(p.lien("/#loaders")) { (tr.nav_loaders) }
                    a href=(p.lien("/#faq")) { (tr.nav_faq) }
                    (docs_menu(p))
                    @if *SHOP_OUVERTE {
                        (shop_menu(p))
                    } @else {
                        a href=(p.boutique("")) aria-current=[p.path.starts_with("/shop").then_some("page")] { (tr.nav_shop) span.nav-soon { (tr.shop_badge) } }
                    }
                    a href=(p.lien("/patch-notes")) aria-current=[on_notes.then_some("page")] {
                        (tr.nav_patch_notes)
                        @if let Some(n) = p.release_count { span.count { (n) } }
                    }
                    a href=(p.lien("/bugs")) aria-current=[(p.path.starts_with("/bugs") || p.path == "/report-bug").then_some("page")] { (tr.nav_bugs) }
                }
                div.nav-right {
                    @if let Some(url) = DONATE_URL.as_deref() {
                        a.gh.donate href=(url) target="_blank" rel="noopener" aria-label=(tr.nav_donate) title=(tr.nav_donate) { (icons::heart()) span { (tr.nav_donate) } }
                    }
                    a.gh.dc href=(DISCORD_URL) target="_blank" rel="noopener" aria-label="Discord" title="Discord" { (icons::discord()) }
                    a.gh href=(GITHUB_ORG_URL) target="_blank" rel="noopener" aria-label="GitHub" { (icons::github()) span { "GitHub" } }
                    button.season-toggle type="button" data-season-toggle aria-label=(tr.nav_season) title=(tr.nav_season) { (icons::snowflake()) }
                    button.theme-toggle type="button" data-theme-toggle aria-label=(tr.nav_theme) title=(tr.nav_theme) {
                        span.moon { (icons::moon()) } span.sun { (icons::sun()) }
                    }
                    (lang_menu(p))
                    a.btn.play.sm href=(p.lien("/#download")) aria-label=(tr.nav_download) { (icons::download()) span { (tr.nav_download) } }
                    (mobile_menu(p))
                }
            }
        }
    }
}

/// Menu de langue sans JavaScript : un <details> dont les liens rechargent la page avec `?lang=`.
/// Menu des pages pour les petits écrans (la barre de liens y est masquée).
fn mobile_menu(p: &Page) -> Markup {
    let tr = p.tr;
    let here = |path: &str| {
        (p.path == path || (path != "/" && p.path.starts_with(path))).then_some("page")
    };
    html! {
        details.burger {
            summary aria-label="Menu" { (icons::menu()) }
            nav.menu aria-label="Navigation" {
                a href=(p.lien("/#features")) { (tr.nav_features) }
                a href=(p.lien("/#loaders")) { (tr.nav_loaders) }
                a href=(p.lien("/#faq")) { (tr.nav_faq) }
                a href=(p.lien("/docs")) aria-current=[here("/docs")] { (tr.nav_docs) }
                a href=(p.boutique("")) aria-current=[here("/shop")] { (tr.nav_shop) }
                a href=(p.lien("/patch-notes")) aria-current=[here("/patch-notes")] {
                    (tr.nav_patch_notes)
                    @if let Some(n) = p.release_count { span.count { (n) } }
                }
                a href=(STATUS_URL.as_str()) { (tr.nav_status) }
                a href=(p.lien("/roadmap")) aria-current=[here("/roadmap")] { (tr.nav_roadmap) }
                a href=(p.lien("/bugs")) aria-current=[here("/bugs")] { (tr.nav_bugs) }
                a href=(p.lien("/articles")) aria-current=[here("/articles")] { (tr.nav_blog) }
                a href=(p.lien("/brand")) aria-current=[here("/brand")] { (tr.nav_brand) }
                @if let Some(url) = DONATE_URL.as_deref() {
                    a href=(url) target="_blank" rel="noopener" { (tr.nav_donate) (icons::external()) }
                }
                a href=(DISCORD_URL) target="_blank" rel="noopener" { "Discord" (icons::external()) }
                a href=(p.github_url()) target="_blank" rel="noopener" { "GitHub" (icons::external()) }
            }
        }
    }
}

fn lang_menu(p: &Page) -> Markup {
    html! {
        details.langdd {
            summary aria-label=(format!("{} : {}", p.tr.nav_language, p.tr.lang_name)) title=(p.tr.lang_name) { (icons::flag(p.lang.code())) }
            div.menu {
                span.mega-t { (p.tr.nav_language) }
                @for l in Lang::ALL {
                    // le drapeau seul (3 par ligne) ; le nom de la langue en info-bulle et pour les lecteurs d'écran
                    a href=(format!("{}?lang={}", p.path, l.code())) hreflang=(l.code()) aria-current=[(l == p.lang).then_some("true")]
                        aria-label=(l.tr().lang_name) title=(l.tr().lang_name) {
                        (icons::flag(l.code()))
                    }
                }
            }
        }
    }
}

/// Les auteurs du site, avec la tête de leur skin Minecraft (découpée par le CSS dans le skin
/// servi par `/skin/<pseudo>`, donc toujours à jour).
/// Les auteurs, dans les crédits en bas de chaque page (leurs skins sont gardés 6 jours).
pub const AUTEURS: [&str; 2] = ["EnderMythex", "xtheox_x"];

/// « 67343 » → « 67 343 ».
fn milliers(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// La bulle d'un auteur : ses commits sur les trois dépôts et un petit graphique des dernières
/// semaines (rien tant que les statistiques de GitHub ne sont pas lues).
fn bulle(nom: &str, avatar: Markup) -> Markup {
    let Some(c) = crate::contributeurs::de(nom) else { return html! {} };
    let max = crate::contributeurs::maximum() as f64;
    html! {
        span.ctip role="tooltip" {
            span.ctip-head {
                (avatar)
                strong { (nom) }
                span.ctip-rank { "#" (c.rang) }
            }
            span.ctip-nums {
                span { (milliers(c.commits)) " commits" }
                span.add { (milliers(c.ajouts)) " ++" }
                span.del { (milliers(c.retraits)) " --" }
            }
            span.ctip-bars aria-hidden="true" {
                @for n in &c.semaines {
                    i style=(format!("--h:{:.0}%", (*n as f64 / max * 100.0).max(if *n > 0 { 4.0 } else { 0.0 }))) {}
                }
            }
            span.ctip-foot { "Launcher · Client · Web" }
        }
    }
}

fn credits(p: &Page) -> Markup {
    let tete = |nom: &str| html! { span.mc-head style=(format!("--skin:url({})", p.lien(&format!("/skin/{nom}")))) aria-hidden="true" {} };
    let auteur = |nom: &str| {
        html! {
            span.author tabindex="0" {
                (tete(nom))
                span { (nom) }
                (bulle(nom, tete(nom)))
            }
        }
    };
    let marque = || html! { span.anthropic-mark { (icons::anthropic()) } };
    // « Made in France by {0} and {1} with {Claude} » : l'ordre des mots dépend de la langue
    let texte = &p.tr.ft_credit;
    let (avant, reste) = texte.split_once("{0}").unwrap_or((texte, ""));
    let (milieu, apres) = reste.split_once("{1}").unwrap_or((reste, ""));
    let (c_avant, c_apres) = p.tr.ft_credit_claude.split_once("{0}").unwrap_or((&p.tr.ft_credit_claude, ""));
    html! {
        div.fcredit {
            (icons::flag("fr"))
            // (un texte vide ne doit pas compter comme un élément : il doublerait l'espace)
            @if !avant.is_empty() { span { (avant) } }
            (auteur(AUTEURS[0]))
            @if !milieu.is_empty() { span { (milieu) } }
            (auteur(AUTEURS[1]))
            @if !apres.trim().is_empty() { span { (apres) } }
            @if !c_avant.trim().is_empty() { span { (c_avant.trim()) } }
            a.author.claude href="https://www.anthropic.com/claude" target="_blank" rel="noopener" {
                (marque())
                span { "Claude" }
                (bulle("Claude", marque()))
            }
            @if !c_apres.trim().is_empty() { span { (c_apres.trim()) } }
        }
    }
}

/// Horizon, que le launcher installe et lance : ses auteurs et sa licence, avec les liens.
fn credit_horizon(p: &Page) -> Markup {
    let texte = &p.tr.ft_horizon;
    let (avant, reste) = texte.split_once("{0}").unwrap_or((texte, ""));
    let (milieu, apres) = reste.split_once("{1}").unwrap_or((reste, ""));
    html! {
        p.horizon {
            (avant)
            a href=(HORIZON_URL) target="_blank" rel="noopener" { "Horizon" }
            (milieu)
            a href=(format!("{HORIZON_URL}/blob/main/LICENSE")) target="_blank" rel="noopener" { "LGPL-3.0" }
            (apres)
        }
    }
}

/// Hotwire, que le launcher propose en option : son auteur, et l'accord publié dans la doc.
fn credit_hotwire(p: &Page) -> Markup {
    let texte = &p.tr.ft_hotwire;
    let (avant, reste) = texte.split_once("{0}").unwrap_or((texte, ""));
    let (milieu, reste) = reste.split_once("{1}").unwrap_or((reste, ""));
    let (suite, reste) = reste.split_once('[').unwrap_or((reste, ""));
    let (accord, apres) = reste.split_once(']').unwrap_or((reste, ""));
    html! {
        p.horizon {
            (avant)
            a href=(HOTWIRE_URL) target="_blank" rel="noopener" { "Hotwire" }
            (milieu)
            a href=(HOTWIRE_GITHUB_URL) target="_blank" rel="noopener" { "Irene (Moonshee)" }
            (suite)
            a href=(p.lien("/docs/mods-and-content#hotwire")) { (accord) }
            (apres)
        }
    }
}

fn footer(p: &Page) -> Markup {
    let tr = p.tr;
    html! {
        footer.foot {
            div.col {
                div.ftop {
                    div {
                        a.brand href=(p.lien("/")) { img src="/assets/icone.png" alt="" width="30" height="30"; span { "Mistly" } }
                        p.tag { (tr.ft_tag) }
                    }
                    p.disclaimer { (tr.ft_disclaimer) }
                }
                div.fcols {
                    div {
                        h2 { (tr.ft_nav) }
                        ul {
                            li { a href=(p.lien("/#features")) { (tr.nav_features) } }
                            li { a href=(p.lien("/#loaders")) { (tr.nav_loaders) } }
                            li { a href=(p.lien("/#faq")) { (tr.nav_faq) } }
                            li { a href=(p.lien("/docs")) { (tr.docs_label) } }
                            li { a href=(p.boutique("")) { (tr.nav_shop) } }
                            li { a href=(p.lien("/patch-notes")) { (tr.nav_patch_notes) } }
                            li { a href=(STATUS_URL.as_str()) { (tr.nav_status) } }
                            li { a href=(p.lien("/roadmap")) { (tr.nav_roadmap) } }
                            li { a href=(p.lien("/bugs")) { (tr.nav_bugs) } }
                            li { a href=(p.lien("/report-bug")) { (if p.lang == Lang::Fr { "Signaler un bug" } else { "Report a bug" }) } }
                            li { a href=(p.lien("/articles")) { (tr.nav_blog) } }
                            li { a href=(p.lien("/brand")) { (tr.nav_brand) } }
                            li { a href=(JOBS_URL) target="_blank" rel="noopener" { "Jobs" (icons::external()) } }
                        }
                    }
                    div {
                        h2 { (tr.nav_download) }
                        ul {
                            li { a href=(p.lien("/download/setup")) { (tr.inst_t) } }
                            li { a href=(p.lien("/download/portable")) { (tr.port_t) } }
                            li { a href=(p.lien("/patch-notes?project=client")) { "Mistly Client" } }
                            li { a href=(p.releases_url()) target="_blank" rel="noopener" { (tr.github_t) (icons::external()) } }
                            li { a href=(p.github_url()) target="_blank" rel="noopener" { "GitHub" (icons::external()) } }
                        }
                    }
                    div {
                        h2 { (tr.nav_language) }
                        div.flangs {
                            @for l in Lang::ALL {
                                a href=(format!("{}?lang={}", p.path, l.code())) hreflang=(l.code()) aria-current=[(l == p.lang).then_some("true")] aria-label=(l.tr().lang_name) title=(l.tr().lang_name) { (icons::flag(l.code())) }
                            }
                        }
                    }
                    div {
                        h2 { (tr.ft_legal_t) }
                        ul {
                            @for k in crate::legal::Kind::ALL {
                                li { a href=(p.lien(k.path())) { (k.label(tr)) } }
                            }
                        }
                    }
                    div.about {
                        h2 { (tr.ft_about_t) }
                        p { (tr.ft_about_p) }
                        (credit_horizon(p))
                        (credit_hotwire(p))
                        a.discord-cta href=(DISCORD_URL) target="_blank" rel="noopener" {
                            (icons::discord())
                            span { strong { (tr.discord_join) } small { (tr.discord_sub) } }
                            (icons::external())
                        }
                        @if let Some(url) = DONATE_URL.as_deref() {
                            a.donate-cta href=(url) target="_blank" rel="noopener" {
                                (icons::coffee())
                                span { strong { (tr.nav_donate) } small { "Buy Me a Coffee" } }
                                (icons::external())
                            }
                        }
                    }
                }
                (credits(p))
                div.fbottom {
                    span.made { (icons::rust()) (tr.ft_made) }
                    span.fb-right {
                        a href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) "Discord" }
                        a href=(format!("mailto:{CONTACT_EMAIL}")) { (icons::mail()) (CONTACT_EMAIL) }
                        a href=(GITHUB_ORG_URL) target="_blank" rel="noopener" { (icons::github()) "Mistly-MC" }
                        a.totop href="#top" { (tr.ft_top) (icons::arrow_up()) }
                    }
                }
            }
            pre.ascii-name aria-hidden="true" { (BANNER) }
        }
    }
}
