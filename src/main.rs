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
//! Site de Mistly : serveur web en Rust (axum).
//!
//! Variables d'environnement :
//! - `PORT` (3000 par défaut)
//! - `GITHUB_TOKEN` (facultatif) : évite la limite de l'API GitHub
//! - `MISTY_REPO` (`Mistly-MC/Mistly-Launcher` par défaut) : dépôt dont on affiche les releases
//! - `CLIENT_REPO` (`Mistly-MC/Mistly-Client` par défaut) : dépôt des releases de Mistly Client
//! - `GOOGLE_SITE_VERIFICATION`, `BING_SITE_VERIFICATION`, `YANDEX_VERIFICATION` (facultatifs) :
//!   codes de vérification de la Search Console de Google, des Webmaster Tools de Bing et de Yandex
//! - `INDEXNOW_KEY` (facultatif, 8 à 128 caractères) : annonce les pages à Bing, Yandex… (IndexNow)
//! - `MISTY_PUBLIC_DIR` (`public` par défaut) : fichiers statiques (CSS, JS, images, polices)
//! - `SITE_URL` (`https://mistly.cc` par défaut) : adresse publique, pour le référencement
//! - `STATUS_URL` (`https://status.mistly.cc` par défaut) : la page de statut (repo Mistly-Status) ;
//!   les liens « Statut » y mènent et `/status` y redirige.
//!   Si `status.<domaine>` pointe vers ce serveur, il y sert la page interne à sa racine
//! - Le tableau de bord (`a0.<domaine>`) est servi par Mistly ID, pas par ce serveur : le site ne
//!   lui donne que des données (`/api/staff/…`), sur des requêtes signées (voir `admin.rs`)
//! - `DOCS_URL` (facultatif, ex. `https://docs.mistly.cc`) : la documentation sur son sous-domaine ;
//!   ses liens y mènent et `/docs` y redirige. Le sous-domaine `docs.<domaine>` sert la doc à sa
//!   racine (`/`, `/installation`…), réglée ou non
//! - `SHOP_URL` (facultatif, ex. `https://shop.mistly.cc`) : la boutique sur son sous-domaine ;
//!   ses liens y mènent et `/shop` y redirige. Le sous-domaine `shop.<domaine>` sert la boutique à
//!   sa racine (`/`, `/capes`…), réglée ou non
//! - `DONATE_URL` (Buy Me a Coffee d'EnderMythex par défaut ; vide : pas de bouton) : page de dons
//! - `SHOP_OPEN` (facultatif) : `1` ouvre la boutique. Sinon `/shop` montre la page « Bientôt » et
//!   les autres pages de la boutique y renvoient ;
//! - `SKIN_API` (`https://mc-heads.net` par défaut) : service qui fournit les skins (boutique)
//! - `GITHUB_API` (`https://api.github.com` par défaut) : utile pour tester avec une fausse API
//! - `GITHUB_WEB` (`https://github.com` par défaut) : flux Atom et fichiers des releases
//! - `MISTY_CACHE_DIR` (dossier temporaire par défaut) : caches, statut, copie des versions, télémétrie
//! - `EARLY_BEFORE` (AAAA-MM-JJ, facultatif) : la cape early player de Mistly Client est réservée aux
//!   comptes connectés avant cette date ; sans elle, tous les comptes y ont droit (une date réglée
//!   depuis le tableau de bord passe avant)
//! - `DISCORD_WEBHOOK` (facultatif) : webhook d'un salon privé de l'équipe, qui reçoit les rapports
//!   de logs et le résumé quotidien de la télémétrie (pas les bugs)
//! - `DISCORD_BUGS_WEBHOOK` (facultatif) : webhook d'un salon que tout le monde voit, qui reçoit
//!   chaque bug signalé sur le bug tracker
//! - `INSTALLER_REPO` (`Mistly-MC/Mistly-Installer`) et `ID_REPO` (`Mistly-MC/Mistly-ID`) : dépôts où
//!   s'ouvrent les issues des bugs « Mistly Installer » et « Mist ID » (comme `MISTY_REPO`,
//!   `CLIENT_REPO` et `WEB_REPO` pour les autres)
//! - le bug tracker (`/report-bug`) se connecte par Mist ID (`MISTID_PUBLIC_KEY`, `MISTID_ISSUER`,
//!   retour sur `<SITE_URL>/bugs/auth/callback`). Sans la clé, on voit les bugs mais on ne peut pas en signaler
//! - `TURNSTILE_SITE_KEY` et `TURNSTILE_SECRET_KEY` (facultatifs, les deux ou aucune) : captcha Cloudflare
//!   Turnstile du formulaire `/report-bug` (voir `captcha.rs`)
//! - `GITHUB_APP_ID` et `GITHUB_APP_PRIVATE_KEY` (facultatifs) : Mistly Bot, la GitHub App qui ouvre les
//!   issues des rapports de bug à son nom (voir `bot.rs`)
//! - `GITHUB_ISSUES_TOKEN` (facultatif, sinon `GITHUB_TOKEN`) : jeton qui peut écrire les issues des
//!   dépôts ; chaque bug signalé ouvre une issue dans le dépôt de sa partie
//! - Sous-domaines raccourcis : `donate.<domaine>` redirige vers `DONATE_URL`, `discord.<domaine>`
//!   vers le serveur Discord
//! - `MISTID_PUBLIC_KEY` (facultatif) : clé publique de Mistly ID (id.mistly.cc), pour le réseau
//!   des comptes hors ligne rattachés à un Mist ID (`mistid.rs`) ; `MISTID_ISSUER` si l'adresse
//!   de Mistly ID n'est pas `https://id.mistly.cc`
//! - `RELAY_SIGNING_KEY` (facultatif) : clé privée des tickets des mondes hébergés (`mondes.rs`), dont
//!   le relais (relay.mistly.cc) a la clé publique ; `RELAY_URL` s'il est ailleurs
//! - `TELEMETRY_TOKEN` (facultatif, 16 caractères ou plus) : ouvre la lecture de la télémétrie
//!   (`/api/telemetry/summary`, `/api/telemetry/report/{code}`) avec `Authorization: Bearer …`

mod admin;
mod amis;
mod avis;
mod messages;
mod succes;
mod mistid;
mod mondes;
mod todo;
mod boutique;
mod bot;
mod captcha;
mod bugs;
mod contenu;
mod contributeurs;
mod client;
mod discord;
mod docs;
mod format;
mod github;
mod miroir;
mod packs;
mod presence;
mod registre;
mod i18n;
mod legal;
mod markdown;
mod routes;
mod scene;
mod seo;
mod serveurs;
mod skins;
mod telemetrie;
mod tri;
mod views;

use axum::Router;
use axum::http::{Extensions, HeaderMap, HeaderValue, StatusCode, Version, header};
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post};
use std::sync::Arc;
use std::time::Duration;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{NotForContentType, Predicate};
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

pub struct AppState {
    pub github: Arc<github::GitHub>,
    /// Releases de Mistly Client, le mod en jeu (dépôt à part depuis la 0.3.8).
    pub client_releases: Arc<github::GitHub>,
    /// Releases de l'installateur (Mistly-Installer) : patch notes et téléchargements
    pub installer_releases: Arc<github::GitHub>,
    /// Dernières exécutions GitHub Actions du launcher, du client et du site (page de statut).
    /// Page de statut : vérifications des services, faites en arrière-plan.
    /// Paysage de fond (le même que dans le launcher), le même sur toutes les pages.
    pub scene: String,
    /// Adresse publique du site, sans `/` final.
    pub site_url: String,
    /// Relais des skins pour l'aperçu 3D de la boutique.
    pub skins: skins::Skins,
    /// Télémétrie du launcher et rapports de logs.
    pub telemetrie: Arc<telemetrie::Telemetrie>,
    /// Launchers ouverts en ce moment (/api/online).
    pub presence: Arc<presence::Presence>,
    pub packs: Arc<packs::Packs>,
    /// Joueurs en jeu avec Mistly Client, et leurs cosmétiques Mistly (/api/client/…).
    pub client: client::Client,
    /// Demandes d'ami entre joueurs Mistly (amis.json).
    pub amis: amis::Amis,
    /// Messages privés entre amis (messages.json).
    pub messages: messages::Messages,
    /// Succès obtenus par chaque joueur, toutes versions confondues (succes.json).
    pub succes: succes::Succes,
    /// Registre des joueurs : cosmétiques donnés ou retirés, bannissements, notes (joueurs.json).
    pub registre: Arc<registre::Registre>,
    /// Données du tableau de bord de l'équipe (/api/staff), servi par Mistly ID.
    pub admin: admin::Admin,
    /// Salon Discord de l'équipe (rapports, résumé du jour).
    pub discord: Arc<discord::Discord>,
    /// Bug tracker (/bugs, /report-bug), avec connexion Discord.
    pub bugs: bugs::Bugs,
    /// Vérification des jetons Mist ID (comptes hors ligne sur le réseau Mistly).
    pub mistid: mistid::MistId,
    /// Tickets des mondes hébergés, pour le relais (/api/client/world).
    pub mondes: mondes::Tickets,
}

/// Content-Security-Policy de toutes les pages (une route peut mettre la sienne, plus stricte) :
/// scripts du site seulement (le script en ligne du <head> par son empreinte, aucun eval), pas
/// d'objet ni de <base> changé, formulaires vers le site. Une injection HTML ne peut donc rien
/// exécuter. Les images restent ouvertes en https (têtes Minecraft, avatars Discord).
///
/// `captcha` : le script et le cadre de Cloudflare Turnstile, sur le formulaire « Report bug ».
pub fn csp(captcha: bool) -> HeaderValue {
    use base64::Engine;
    let empreinte = ring::digest::digest(&ring::digest::SHA256, views::layout::SCRIPT_TETE.as_bytes());
    let empreinte = base64::engine::general_purpose::STANDARD.encode(empreinte.as_ref());
    let turnstile = if captcha { format!(" {}", captcha::ORIGINE) } else { String::new() };
    HeaderValue::from_str(&format!(
        "default-src 'self'; script-src 'self' 'sha256-{empreinte}'{turnstile}; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data: blob: https:; font-src 'self'; connect-src 'self'; frame-src 'self'{turnstile}; \
         worker-src 'self' blob:; object-src 'none'; base-uri 'self'; \
         form-action 'self' https://mistly.cc https://*.mistly.cc; frame-ancestors 'self'"
    ))
    .expect("CSP")
}

/// Durée de cache des fichiers statiques. Une adresse avec `?v=` (CSS, JS, WebAssembly : voir
/// `views::layout::ASSET_VERSION`) change à chaque déploiement, son contenu ne change donc jamais :
/// le navigateur peut la garder un an sans redemander. Les autres gardent une heure.
async fn cache_statique(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let versionnee = req.uri().query().is_some_and(|q| q.starts_with("v=") || q.contains("&v="));
    // les polices ne changent pas (une nouvelle version prendrait un autre nom) : 30 jours
    let police = req.uri().path().ends_with(".woff2");
    let mut res = next.run(req).await;
    if versionnee && res.status().is_success() {
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"));
    } else if police && res.status().is_success() {
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=2592000"));
    }
    res
}

/// Compresse les réponses. Les téléchargements (zip, exe), les vidéos et les polices woff2 le sont
/// déjà : sans recompression, leur taille reste annoncée (barre de progression du navigateur et de la
/// mise à jour du launcher) et ils peuvent reprendre. Un fichier à enregistrer (`/download/…`) n'est
/// donc jamais recompressé, quel que soit son type : GitHub en donne un différent à chaque système.
fn compression() -> CompressionLayer<impl Predicate> {
    CompressionLayer::new().compress_when(
        tower_http::compression::DefaultPredicate::new()
            .and(|_: StatusCode, _: Version, entetes: &HeaderMap, _: &Extensions| !entetes.contains_key(header::CONTENT_DISPOSITION))
            .and(NotForContentType::const_new("font/woff2"))
            .and(NotForContentType::const_new("video/"))
            .and(NotForContentType::const_new("application/zip"))
            .and(NotForContentType::const_new("application/gzip"))
            .and(NotForContentType::const_new("application/x-gzip"))
            .and(NotForContentType::const_new("application/octet-stream"))
            .and(NotForContentType::const_new("application/vnd.microsoft.portable-executable"))
            .and(NotForContentType::const_new("application/x-msdownload")),
    )
}

/// Client HTTP (GitHub, Mojang, Discord…), avec rustls et ring comme fournisseur de chiffrement
/// (installé une fois ; aws-lc, le fournisseur par défaut, est long à compiler).
pub fn http() -> reqwest::ClientBuilder {
    static TLS: std::sync::Once = std::sync::Once::new();
    TLS.call_once(|| {
        // ring n'a pas les échanges de clés post-quantiques (rustls 0.23.48 le signale) : les
        // appels sortants (GitHub, Mojang, Discord) restent en TLS 1.3 classique, sans risque connu
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
    reqwest::Client::builder()
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string())
}

#[tokio::main]
async fn main() {
    i18n::init();
    docs::init();
    legal::init();
    contenu::init();
    boutique::init();
    todo::init();
    avis::init();

    let state = Arc::new(AppState {
        github: Arc::new(github::GitHub::new(
            env_or("GITHUB_API", "https://api.github.com"),
            env_or("GITHUB_WEB", "https://github.com"),
            env_or("MISTY_REPO", "Mistly-MC/Mistly-Launcher"),
            std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty()),
        )),
        client_releases: Arc::new(github::GitHub::client(
            env_or("GITHUB_API", "https://api.github.com"),
            env_or("GITHUB_WEB", "https://github.com"),
            env_or("CLIENT_REPO", "Mistly-MC/Mistly-Client"),
            std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty()),
        )),
        installer_releases: Arc::new(github::GitHub::installateur(
            env_or("GITHUB_API", "https://api.github.com"),
            env_or("GITHUB_WEB", "https://github.com"),
            env_or("INSTALLER_REPO", "Mistly-MC/Mistly-Installer"),
            std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty()),
        )),
        telemetrie: Arc::new(telemetrie::Telemetrie::new()),
        presence: Arc::new(presence::Presence::new()),
        packs: Arc::new(packs::Packs::new()),
        client: client::Client::new(),
        mistid: mistid::MistId::new(),
        mondes: mondes::Tickets::new(),
        amis: amis::Amis::new(),
        messages: messages::Messages::new(),
        succes: succes::Succes::new(),
        registre: Arc::new(registre::Registre::new()),
        admin: admin::Admin::new(),
        discord: Arc::new(discord::Discord::new()),
        bugs: bugs::Bugs::new(env_or("SITE_URL", "https://mistly.cc").trim_end_matches('/')),
        skins: skins::Skins::new(env_or("SKIN_API", "https://mc-heads.net"), &views::layout::AUTEURS),
        scene: scene::render(&scene::SceneOptions {
            seed: 7,
            moon_x: 0.7,
            moon_r: 44,
        }),
        site_url: env_or("SITE_URL", "https://mistly.cc")
            .trim_end_matches('/')
            .to_string(),
    });

    // Tâches de fond : releases GitHub (les pages ne lisent que le cache)
    tokio::spawn(state.github.clone().rafraichir_en_boucle());
    tokio::spawn(state.client_releases.clone().rafraichir_en_boucle());
    tokio::spawn(state.installer_releases.clone().rafraichir_en_boucle());
    if let Some(cle) = std::env::var("INDEXNOW_KEY").ok().filter(|k| (8..=128).contains(&k.len())) {
        tokio::spawn(seo::indexnow(state.site_url.clone(), cle, state.github.http().clone()));
    }
    tokio::spawn(state.registre.clone().ecrire_en_boucle());
    tokio::spawn(state.presence.clone().historique_en_boucle());
    tokio::spawn(state.packs.clone().menage_en_boucle());
    tokio::spawn(contributeurs::rafraichir_en_boucle(
        env_or("GITHUB_API", "https://api.github.com"),
        std::env::var("GITHUB_TOKEN").ok().filter(|t| !t.is_empty()),
        [
            env_or("MISTY_REPO", "Mistly-MC/Mistly-Launcher"),
            env_or("CLIENT_REPO", "Mistly-MC/Mistly-Client"),
            env_or("WEB_REPO", "Mistly-MC/Mistly-Web"),
        ],
    ));
    tokio::spawn(state.telemetrie.clone().menage_en_boucle());
    tokio::spawn(state.discord.clone().resume_en_boucle(state.telemetrie.dossier()));

    // Fichiers statiques. Les versions .br et .gz préparées par le Dockerfile sont servies telles
    // quelles quand le navigateur les accepte : rien n'est compressé à chaque requête.
    let static_files = ServeDir::new(env_or("MISTY_PUBLIC_DIR", "public"))
        .precompressed_br()
        .precompressed_gzip()
        .not_found_service(get(routes::not_found).with_state(state.clone()));
    let static_files = tower::ServiceBuilder::new()
        .layer(axum::middleware::from_fn(cache_statique))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=3600"),
        ))
        .service(static_files);

    let registre = state.registre.clone();
    let app = Router::new()
        .route("/", get(routes::index))
        .route("/patch-notes", get(routes::patch_notes))
        .route("/patch-notes/{tag}", get(routes::patch_notes_version))
        .route("/shop", get(routes::shop))
        .route("/shop/{cat}", get(routes::shop_catalogue))
        .route("/shop/item/{cle}", get(routes::shop_item))
        .route("/shop/wishlist", get(routes::shop_wishlist))
        .route("/skin/{name}", get(routes::skin))
        .route("/cape/{name}", get(routes::cape))
        .route("/head/{name}", get(routes::head))
        .route("/player/{name}", get(routes::player))
        .route("/robots.txt", get(routes::robots))
        .route("/install.sh", get(routes::installer_linux))
        .route("/install.ps1", get(routes::installer_windows))
        .route("/site.webmanifest", get(routes::manifest))
        .route("/indexnow.txt", get(routes::indexnow_cle))
        .route("/sitemap.xml", get(routes::sitemap))
        .route("/docs", get(routes::docs_index))
        .route("/docs/search.json", get(routes::docs_search_index))
        .route("/docs/{slug}", get(routes::docs_page))
        .route("/brand", get(routes::brand))
        .route("/roadmap", get(routes::roadmap))
        .route("/articles", get(routes::articles))
        .route("/articles/{slug}", get(routes::article))
        .route("/media-kit", get(routes::brand_alias))
        // Les outils ont été retirés du site : les anciens liens mènent à l'accueil
        .route("/tools", get(routes::outils_retires))
        .route("/tools/{*reste}", get(routes::outils_retires))
        .route("/legal", get(routes::legal_notice))
        .route("/privacy", get(routes::privacy))
        .route("/terms", get(routes::terms))
        .route("/license", get(routes::license))
        .route("/bugs", get(bugs::liste))
        .route("/bugs/{id}", get(bugs::detail))
        .route("/bugs/img/{nom}", get(bugs::image))
        .route("/bugs/login", get(bugs::connexion))
        .route("/bugs/auth/callback", get(bugs::rappel))
        .route("/bugs/logout", post(bugs::deconnexion))
        .route("/report-bug", get(bugs::formulaire).post(bugs::envoyer).layer(DefaultBodyLimit::max(bugs::MAX_CORPS)))
        .route("/api/latest", get(routes::api_latest))
        .route("/api/launcher/channels", get(routes::api_canaux))
        .route("/download/{kind}", get(routes::download))
        .route("/download/client/{file}", get(routes::download_client))
        .route("/api/client/release", get(routes::api_client_release))
        .route(
            "/api/presence",
            post(presence::signe).layer(DefaultBodyLimit::max(2 * 1024)),
        )
        .route("/api/online", get(presence::en_ligne))
        .route("/api/online/history", get(presence::historique))
        .route("/api/packs", post(packs::creer).layer(DefaultBodyLimit::max(packs::TAILLE_MAX)))
        .route("/api/packs/{code}", get(packs::lire))
        .route("/api/client/login", post(client::login).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/login/mistid", post(client::login_mistid).layer(DefaultBodyLimit::max(1024)))
        .route("/api/mistid/cosmetics", get(client::cosmetiques_mistid))
        .route("/api/mistid/signout", post(client::deconnecter_mistid))
        .route("/api/mistid/outfit", post(client::equiper_mistid).layer(DefaultBodyLimit::max(1024)))
        .route("/api/mistid/feedback", get(avis::donne_mistid).post(avis::envoyer_mistid).layer(DefaultBodyLimit::max(16 * 1024)))
        .route("/api/client/world", post(mondes::ticket).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/presence", post(client::presence).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/players", post(client::joueurs).layer(DefaultBodyLimit::max(8 * 1024)))
        .route("/api/client/emote", post(client::emote).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/emotes", post(client::emotes).layer(DefaultBodyLimit::max(8 * 1024)))
        .route("/api/client/early/{uuid}", get(client::early))
        .route("/api/client/cosmetics/{uuid}", get(client::cosmetiques))
        .route("/api/server/mistly/{uuid}", get(client::serveur_mistly))
        .route("/api/client/outfit", get(client::tenue).post(client::changer_tenue).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/servers", get(serveurs::liste))
        .route("/api/feedback", post(avis::envoyer).layer(DefaultBodyLimit::max(16 * 1024)))
        .route("/api/client/friends", get(amis::liste))
        .route("/api/client/nearby", get(amis::proches))
        .route("/api/client/profile/{uuid}", get(amis::profil))
        .route("/api/client/friends/request", post(amis::demander).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/friends/respond", post(amis::repondre).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/friends/remove", post(amis::retirer).layer(DefaultBodyLimit::max(1024)))
        .route("/api/client/messages/{uuid}", get(messages::lire).post(messages::envoyer).layer(DefaultBodyLimit::max(4 * 1024)))
        .route("/api/client/messages/{uuid}/{id}", delete(messages::supprimer))
        .route("/api/client/messages/{uuid}/typing", post(messages::ecrit))
        .route("/api/client/achievements", get(succes::liste).post(succes::envoyer).layer(DefaultBodyLimit::max(64 * 1024)))
        // les données du tableau de bord, pour Mistly ID seulement (requêtes signées)
        .merge(admin::routes(state.clone()))
        .route(
            "/api/telemetry",
            post(telemetrie::evenement).layer(DefaultBodyLimit::max(32 * 1024)),
        )
        .route(
            "/api/telemetry/report",
            post(telemetrie::rapport).layer(DefaultBodyLimit::max(1024 * 1024)),
        )
        .route("/api/telemetry/summary", get(telemetrie::resume))
        .route("/api/telemetry/report/{code}", get(telemetrie::lire_rapport))
        .fallback_service(static_files)
        .layer(axum::middleware::from_fn_with_state(state.clone(), routes::domaine_principal))
        .layer(compression())
        // en-têtes de sécurité de base, sur toutes les réponses (une route peut en mettre d'autres) :
        // pas de page du site dans le cadre d'un autre site (clic piégé sur l'admin), pas de type
        // deviné par le navigateur, pas d'adresse complète envoyée aux autres sites, HTTPS seulement
        .layer(SetResponseHeaderLayer::if_not_present(header::X_FRAME_OPTIONS, HeaderValue::from_static("SAMEORIGIN")))
        .layer(SetResponseHeaderLayer::if_not_present(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff")))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::REFERRER_POLICY,
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(header::CONTENT_SECURITY_POLICY, csp(false)))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(), microphone=(), geolocation=(), payment=()"),
        ))
        .with_state(state);

    let port = env_or("PORT", "3000");
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("port déjà utilisé ?");
    println!("Mistly-site sur http://localhost:{port}");
    servir(listener, app, arret()).await;
    // Coolify arrête le conteneur (SIGTERM) à chaque déploiement : on écrit ce qui reste à écrire
    registre.sauver();
    println!("Mistly-site arrêté, registre enregistré");
}

/// Temps laissé aux requêtes en cours quand le serveur s'arrête.
const DELAI_ARRET: Duration = Duration::from_secs(2);

/// Sert jusqu'à `arret`, puis laisse au plus `DELAI_ARRET` aux requêtes en cours. Une seule requête
/// inachevée (un téléchargement lent) retiendrait sinon le processus 30 secondes : son port est déjà
/// fermé, mais le proxy lui envoie des visiteurs tant que son conteneur existe (erreurs 502 à chaque
/// déploiement).
async fn servir(ecoute: tokio::net::TcpListener, app: Router, arret: impl Future<Output = ()> + Send + 'static) {
    let (prevenir, prevenu) = tokio::sync::oneshot::channel::<()>();
    let serveur = axum::serve(ecoute, app).with_graceful_shutdown(async move {
        arret.await;
        let _ = prevenir.send(());
    });
    tokio::select! {
        r = serveur.into_future() => r.expect("serveur"),
        () = async {
            let _ = prevenu.await;
            tokio::time::sleep(DELAI_ARRET).await;
        } => {}
    }
}

/// Attend Ctrl+C ou SIGTERM (arrêt du conteneur).
async fn arret() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let term = async {
        if let Ok(mut s) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            s.recv().await;
        }
    };
    #[cfg(not(unix))]
    let term = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {}
        _ = term => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// Un visiteur demande une page qui met `duree` à se préparer, et le serveur doit s'arrêter
    /// pendant ce temps. Rend ce que le visiteur a reçu, une fois le programme terminé.
    fn arreter_pendant_une_page(duree: Duration) -> String {
        let demandee = Arc::new(tokio::sync::Notify::new());
        let arret = demandee.clone();
        let page = get(move || async move {
            demandee.notify_one();
            tokio::time::sleep(duree).await;
            "page complète"
        });
        let programme = tokio::runtime::Runtime::new().unwrap();
        let mut visiteur = programme.block_on(async {
            let ecoute = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
            let mut visiteur = std::net::TcpStream::connect(ecoute.local_addr().unwrap()).unwrap();
            visiteur.write_all(b"GET / HTTP/1.1\r\nHost: mistly\r\n\r\n").unwrap();
            let fin = servir(ecoute, Router::new().route("/", page), async move { arret.notified().await });
            tokio::time::timeout(Duration::from_secs(10), fin).await.expect("le serveur attend toujours");
            visiteur
        });
        // comme à la fin de `main` : ce qui tourne encore est coupé
        drop(programme);
        let mut recu = String::new();
        let _ = visiteur.read_to_string(&mut recu);
        recu
    }

    #[test]
    fn requete_sans_fin_ne_retient_pas_l_arret() {
        assert_eq!(arreter_pendant_une_page(Duration::from_secs(3600)), "");
    }

    #[test]
    fn requete_en_cours_recoit_sa_reponse() {
        let recu = arreter_pendant_une_page(Duration::from_millis(300));
        assert!(recu.ends_with("page complète"), "reçu : {recu:?}");
    }
}
