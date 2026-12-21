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
//! Routes HTTP : pages, API JSON et téléchargements.

use crate::AppState;
use crate::docs;
use crate::github::{self, Kind};
use crate::i18n::{self, Lang};
use crate::skins;
use crate::views::docs as docs_view;
use crate::views::shop;
use crate::views::status as status_view;
use crate::views::{home, layout::Page, not_found, patch_notes};
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::{IntoResponse, Json, Response};
use maud::Markup;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Deserialize, Default)]
pub struct PageQuery {
    lang: Option<String>,
    filter: Option<String>,
    /// Boutique : pseudo Minecraft saisi.
    player: Option<String>,
    /// Patch notes : `client` pour les versions de Mistly Client, `installer` pour l'installateur.
    project: Option<String>,
}

/// Réponse HTML : pose le cookie de langue si elle vient d'être choisie avec `?lang=`.
fn html_response(status: StatusCode, markup: Markup, lang: Lang, remember: bool) -> Response {
    let mut res = (status, markup).into_response();
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    h.insert(
        header::VARY,
        HeaderValue::from_static("Cookie, Accept-Language"),
    );
    if remember {
        // partagé avec shop., docs. et status. (même domaine)
        let cookie = format!(
            "{}={}; Path=/; Max-Age=31536000; SameSite=Lax{}",
            i18n::COOKIE,
            lang.code(),
            i18n::domaine_cookie()
        );
        if let Ok(v) = HeaderValue::from_str(&cookie) {
            h.append(header::SET_COOKIE, v);
        }
        // l'ancien cookie, propre à ce sous-domaine ou au domaine : effacé
        let domaine = i18n::domaine_cookie();
        for d in ["", domaine] {
            let efface = format!("{}=; Path=/; Max-Age=0; SameSite=Lax{d}", i18n::ANCIEN_COOKIE);
            if let Ok(v) = HeaderValue::from_str(&efface) {
                h.append(header::SET_COOKIE, v);
            }
        }
    }
    res
}

fn page<'a>(state: &'a AppState, lang: Lang, path: &'a str, count: Option<usize>) -> Page<'a> {
    Page {
        lang,
        tr: lang.tr(),
        path,
        release_count: count,
        repo: state.github.repo(),
        scene: &state.scene,
        site_url: &state.site_url,
        base: "",
        boutique: false,
        docs: false,
    }
}

pub async fn index(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let releases = state.github.releases().await;
    let latest = releases.as_deref().and_then(|l| github::latest(l));
    let p = page(&state, lang, "/", releases.as_ref().map(|l| l.len()));
    let downloads = releases.as_deref().map_or(0, |l| github::total_downloads(l, |nom| state.github.miroir.copies(nom)));
    let linux = visiteur_linux(&headers);
    let installateur = fichier_a_telecharger(&state, Kind::Setup).await;
    let installateur_linux = fichier_a_telecharger(&state, Kind::SetupLinux).await;
    // le MSI seulement s'il est publié (sinon /download/msi donnerait le .exe)
    let msi = fichier_a_telecharger(&state, Kind::SetupMsi).await.filter(|(_, a)| Kind::SetupMsi.matches(&a.name));
    let mut res = html_response(
        StatusCode::OK,
        home::render(&p, latest, [installateur.as_ref(), installateur_linux.as_ref(), msi.as_ref()], downloads, linux),
        lang,
        remember,
    );
    // la page change selon le système du visiteur (bouton Linux mis en avant)
    res.headers_mut().insert(
        header::VARY,
        HeaderValue::from_static("Cookie, Accept-Language, User-Agent, Sec-CH-UA-Platform"),
    );
    res
}

/// Le visiteur est-il sur un Linux de bureau ? D'après `Sec-CH-UA-Platform` quand le navigateur
/// l'envoie (Chrome, Edge), sinon d'après le User-Agent. Android et ChromeOS n'en font pas partie :
/// la version Linux ne s'y installe pas.
fn visiteur_linux(headers: &HeaderMap) -> bool {
    if let Some(p) = headers.get("sec-ch-ua-platform").and_then(|v| v.to_str().ok()) {
        return p.trim().trim_matches('"').eq_ignore_ascii_case("linux");
    }
    let ua = headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or("");
    ua.contains("Linux") && !ua.contains("Android") && !ua.contains("CrOS")
}


pub async fn patch_notes(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let launcher = state.github.releases().await;
    let p = page(&state, lang, "/patch-notes", launcher.as_ref().map(|l| l.len()));
    let filter = patch_notes::Filter::from_query(q.filter.as_deref());
    let (projet, releases) = projet(&state, q.project.as_deref(), launcher).await;
    let markup = patch_notes::render(&p, releases.as_deref().map(|v| v.as_slice()), filter, &projet);
    html_response(StatusCode::OK, markup, lang, remember)
}

/// Le projet demandé (`?project=`), le nombre de versions de chacun, et les versions du projet.
async fn projet<'a>(
    state: &'a AppState,
    q: Option<&str>,
    launcher: Option<Arc<Vec<crate::github::Release>>>,
) -> (patch_notes::Projet<'a>, Option<Arc<Vec<crate::github::Release>>>) {
    let client = state.client_releases.releases().await;
    let installer = state.installer_releases.releases().await;
    let sorte = patch_notes::Sorte::depuis(q);
    let projet = patch_notes::Projet {
        sorte,
        repo: match sorte {
            patch_notes::Sorte::Launcher => state.github.repo(),
            patch_notes::Sorte::Client => state.client_releases.repo(),
            patch_notes::Sorte::Installer => state.installer_releases.repo(),
        },
        launcher: launcher.as_ref().map(|l| l.len()),
        mod_client: client.as_ref().map(|l| l.len()),
        installer: installer.as_ref().map(|l| l.len()),
    };
    let releases = match sorte {
        patch_notes::Sorte::Launcher => launcher,
        patch_notes::Sorte::Client => client,
        patch_notes::Sorte::Installer => installer,
    };
    (projet, releases)
}

/// `/patch-notes/<tag>` : la page d'une version (`?project=client` pour Mistly Client).
pub async fn patch_notes_version(
    State(state): State<Arc<AppState>>,
    Path(tag): Path<String>,
    Query(q): Query<PageQuery>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let launcher = state.github.releases().await;
    let (projet, releases) = projet(&state, q.project.as_deref(), launcher.clone()).await;
    let chemin = uri.path().to_string();
    let p = page(&state, lang, &chemin, launcher.as_ref().map(|l| l.len()));
    let Some(list) = releases.as_deref() else {
        return redirection("/patch-notes");
    };
    match list.iter().position(|r| r.tag_name == tag) {
        Some(i) => html_response(StatusCode::OK, patch_notes::render_version(&p, list, i, &projet), lang, remember),
        None => html_response(StatusCode::NOT_FOUND, not_found::render(&p), lang, false),
    }
}

pub async fn docs_index(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let mut p = page(&state, lang, "/docs", count);
    if sous_domaine_docs(&headers) {
        p.base = &state.site_url;
        p.docs = true;
    }
    html_response(
        StatusCode::OK,
        docs_view::index(&p, docs::get(lang)),
        lang,
        remember,
    )
}

pub async fn docs_page(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    Query(q): Query<PageQuery>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let set = docs::get(lang);
    let Some(idx) = set.find(&slug) else {
        return not_found(State(state), uri, headers).await;
    };
    let count = state.github.releases().await.map(|l| l.len());
    let path = format!("/docs/{slug}");
    let mut p = page(&state, lang, &path, count);
    if sous_domaine_docs(&headers) {
        p.base = &state.site_url;
        p.docs = true;
    }
    html_response(
        StatusCode::OK,
        docs_view::page(&p, set, idx),
        lang,
        remember,
    )
}

/// Page légale (`/legal`, `/privacy`, `/terms`) : en français pour le français, sinon en anglais.
async fn legal_page(state: &AppState, q: PageQuery, headers: &HeaderMap, kind: crate::legal::Kind) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), headers);
    let count = state.github.releases().await.map(|l| l.len());
    let p = page(state, lang, kind.path(), count);
    let markup = crate::views::legal::render(&p, crate::legal::get(lang, kind));
    html_response(StatusCode::OK, markup, lang, remember)
}

pub async fn legal_notice(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    legal_page(&state, q, &headers, crate::legal::Kind::Notice).await
}

pub async fn privacy(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    legal_page(&state, q, &headers, crate::legal::Kind::Privacy).await
}

pub async fn terms(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    legal_page(&state, q, &headers, crate::legal::Kind::Terms).await
}

pub async fn license(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    legal_page(&state, q, &headers, crate::legal::Kind::License).await
}

/// `/brand` : kit média et charte graphique.
pub async fn brand(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let p = page(&state, lang, "/brand", count);
    html_response(StatusCode::OK, crate::views::brand::render(&p), lang, remember)
}

/// `/roadmap` : ce qui est en cours, prévu et terminé.
pub async fn roadmap(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let p = page(&state, lang, "/roadmap", count);
    html_response(StatusCode::OK, crate::views::contenu::roadmap(&p), lang, remember)
}

/// `/articles` : la liste des articles.
pub async fn articles(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let p = page(&state, lang, "/articles", count);
    html_response(StatusCode::OK, crate::views::contenu::articles(&p), lang, remember)
}

/// `/articles/<slug>` : un article (404 s'il n'existe pas).
pub async fn article(State(state): State<Arc<AppState>>, Path(slug): Path<String>, Query(q): Query<PageQuery>, uri: Uri, headers: HeaderMap) -> Response {
    let Some(a) = crate::contenu::article(i18n::negotiate(q.lang.as_deref(), &headers).0, &slug) else {
        return not_found(State(state), uri, headers).await;
    };
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let chemin = format!("/articles/{}", a.slug);
    let p = page(&state, lang, &chemin, count);
    html_response(StatusCode::OK, crate::views::contenu::article(&p, a), lang, remember)
}

/// `/media-kit` : l'autre nom courant de la page, redirigé vers `/brand`.
pub async fn brand_alias() -> Response {
    let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
    res.headers_mut().insert(header::LOCATION, HeaderValue::from_static("/brand"));
    res
}

/// `/tools` et `/tools/…` : les outils ont été retirés, redirection permanente vers l'accueil.
pub async fn outils_retires() -> Response {
    let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
    res.headers_mut().insert(header::LOCATION, HeaderValue::from_static("/"));
    res
}

const PLAYER_COOKIE: &str = "misty-player";

fn read_cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}

/// Boutique : formulaire du pseudo, puis « bientôt disponible ».
/// Le pseudo saisi (`?player=`), le dernier retenu (cookie) et ce qu'il faut afficher :
/// `(joueur de l'aperçu, texte de la case, saisie refusée, pseudo à retenir)`.
fn joueur_boutique<'a>(headers: &'a HeaderMap, q: &'a PageQuery) -> (Option<&'a str>, &'a str, bool, Option<&'a str>) {
    let saved = read_cookie(headers, PLAYER_COOKIE).filter(|n| shop::valid_username(n));
    match q.player.as_deref().map(str::trim) {
        Some(name) if shop::valid_username(name) => (Some(name), name, false, Some(name)),
        Some(name) => (saved, name, !name.is_empty(), None),
        None => (saved, saved.unwrap_or(""), false, None),
    }
}

/// Une page de la boutique, avec le pseudo à retenir s'il vient d'être saisi.
fn reponse_boutique(markup: Markup, lang: Lang, remember: bool, nouveau: Option<&str>) -> Response {
    let mut res = html_response(StatusCode::OK, markup, lang, remember);
    if let Some(name) = nouveau {
        let cookie = format!("{PLAYER_COOKIE}={name}; Path=/; Max-Age=31536000; SameSite=Lax{}", i18n::domaine_cookie());
        if let Ok(v) = HeaderValue::from_str(&cookie) {
            res.headers_mut().append(header::SET_COOKIE, v);
        }
    }
    res
}

/// La page de la boutique (sur `shop.<domaine>`, ses liens et sa navigation s'y adaptent).
async fn page_boutique<'a>(state: &'a AppState, lang: Lang, chemin: &'a str, headers: &HeaderMap) -> Page<'a> {
    let count = state.github.releases().await.map(|l| l.len());
    let mut p = page(state, lang, chemin, count);
    if sous_domaine_boutique(headers) {
        p.base = &state.site_url;
        p.boutique = true;
    }
    p
}

/// `/shop` : l'accueil de la boutique.
pub async fn shop(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let p = page_boutique(&state, lang, "/shop", &headers).await;
    let (_, _, _, nouveau) = joueur_boutique(&headers, &q);
    reponse_boutique(shop::render(&p), lang, remember, nouveau)
}

/// `/shop/<catégorie>` : une catégorie de la boutique.
pub async fn shop_catalogue(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    Query(q): Query<PageQuery>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let Some(cat) = shop::Catalogue::from_slug(&slug) else {
        return not_found(State(state), uri, headers).await;
    };
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let chemin = format!("/shop/{}", cat.slug());
    let p = page_boutique(&state, lang, &chemin, &headers).await;
    let (_, _, _, nouveau) = joueur_boutique(&headers, &q);
    reponse_boutique(shop::render_catalogue(&p, cat), lang, remember, nouveau)
}

/// `/shop/wishlist` : les articles gardés (la liste est dans le navigateur).
pub async fn shop_wishlist(State(state): State<Arc<AppState>>, Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let p = page_boutique(&state, lang, "/shop/wishlist", &headers).await;
    reponse_boutique(shop::render_wishlist(&p), lang, remember, None)
}

/// `/shop/item/<article>` : la page d'un article, essayé en 3D sur le pseudo saisi ou retenu.
pub async fn shop_item(
    State(state): State<Arc<AppState>>,
    Path(cle): Path<String>,
    Query(q): Query<PageQuery>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let Some(o) = shop::objet(&cle) else {
        return not_found(State(state), uri, headers).await;
    };
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let chemin = format!("/shop/item/{}", o.cle);
    let p = page_boutique(&state, lang, &chemin, &headers).await;
    let (joueur, valeur, refuse, nouveau) = joueur_boutique(&headers, &q);
    reponse_boutique(shop::render_objet(&p, &o, joueur, valeur, refuse), lang, remember, nouveau)
}

/// Texture PNG, gardée par le navigateur (et Cloudflare) aussi longtemps que par le site.
fn texture_response(png: axum::body::Bytes, ttl: std::time::Duration) -> Response {
    let mut res = Body::from(png).into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    if let Ok(v) = HeaderValue::from_str(&format!("public, max-age={}", ttl.as_secs())) {
        h.insert(header::CACHE_CONTROL, v);
    }
    res
}

async fn lookup_player(
    state: &AppState,
    name: &str,
    fresh: bool,
    entetes: &HeaderMap,
) -> Result<Arc<skins::Profile>, Response> {
    let name = name.strip_suffix(".png").unwrap_or(name);
    if !shop::valid_username(name) {
        return Err((StatusCode::NOT_FOUND, "Pseudo invalide").into_response());
    }
    let adresse = crate::presence::adresse(entetes);
    match state.skins.lookup(state.github.http(), name, fresh, Some(&adresse)).await {
        skins::Lookup::Found(p) => Ok(p),
        skins::Lookup::NotFound => {
            Err((StatusCode::NOT_FOUND, "Joueur introuvable").into_response())
        }
        skins::Lookup::Unavailable => {
            Err((StatusCode::BAD_GATEWAY, "Skin indisponible").into_response())
        }
        skins::Lookup::Limited => {
            Err((StatusCode::TOO_MANY_REQUESTS, "Trop de recherches, réessayez dans une minute").into_response())
        }
    }
}

/// `/skin/<pseudo>` (ou `/skin/<pseudo>.png`) : le skin du joueur, relayé depuis le site
/// pour que l'aperçu 3D puisse le lire.
pub async fn skin(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(name): Path<String>) -> Response {
    match lookup_player(&state, &name, false, &entetes).await {
        Ok(p) => texture_response(p.skin.clone(), state.skins.ttl(&name)),
        Err(res) => res,
    }
}

/// `/head/<pseudo>` (ou `.png`) : la tête du joueur (visage et chapeau), 128 px, opaque. Utilisée
/// par le Rich Presence Discord du launcher (Discord télécharge l'image lui-même).
pub async fn head(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(name): Path<String>) -> Response {
    match lookup_player(&state, &name, false, &entetes).await {
        Ok(p) => match skins::tete_png(&p.skin, 128) {
            Some(png) => texture_response(png.into(), state.skins.ttl(&name)),
            None => (StatusCode::BAD_GATEWAY, "Skin illisible").into_response(),
        },
        Err(res) => res,
    }
}

/// `/cape/<pseudo>` : la cape Mojang du joueur, s'il en a une.
pub async fn cape(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(name): Path<String>) -> Response {
    match lookup_player(&state, &name, false, &entetes).await {
        Ok(p) => match &p.cape {
            Some(cape) => texture_response(cape.clone(), state.skins.ttl(&name)),
            None => (StatusCode::NOT_FOUND, "Pas de cape").into_response(),
        },
        Err(res) => res,
    }
}

#[derive(Deserialize)]
pub struct PlayerQuery {
    /// `?fresh=1` : recharge le profil chez Mojang au lieu d'utiliser le cache.
    fresh: Option<String>,
}

/// `/player/<pseudo>` : pseudo exact, UUID, modèle de bras et présence d'une cape (JSON).
pub async fn player(
    State(state): State<Arc<AppState>>,
    entetes: HeaderMap,
    Path(name): Path<String>,
    Query(q): Query<PlayerQuery>,
) -> Response {
    let fresh = q.fresh.is_some();
    match lookup_player(&state, &name, fresh, &entetes).await {
        Ok(p) => {
            let mut res = Json(serde_json::json!({
                "name": p.name,
                "uuid": p.uuid.as_deref().map(skins::dashed_uuid),
                "slim": p.slim,
                "cape": p.cape.is_some(),
            }))
            .into_response();
            res.headers_mut().insert(
                header::CACHE_CONTROL,
                HeaderValue::from_static("public, max-age=600"),
            );
            res
        }
        Err(res) => res,
    }
}

/// Le fichier à télécharger pour `kind`, avec le tag de sa release. Les installateurs viennent du
/// repo Mistly-Installer (`Mistly-Setup-<version>.exe`, `Mistly-Setup-<version>-linux-x86_64.tar.gz`,
/// publiés à part) ; s'ils sont indisponibles, l'installateur Windows joint aux releases du
/// launcher, ou (Linux) l'archive du launcher. Le MSI (`Mistly-Setup-<version>.msi`) vient seulement
/// du repo Mistly-Installer ; sans lui, l'installateur .exe. Le reste vient des releases du launcher.
pub async fn fichier_a_telecharger(state: &AppState, kind: Kind) -> Option<(String, github::Asset)> {
    if matches!(kind, Kind::Setup | Kind::SetupLinux | Kind::SetupMsi) {
        let installateurs = state.installer_releases.releases().await;
        if let Some(t) = installateurs
            .as_deref()
            .and_then(|l| github::latest(l))
            .and_then(|r| Some((r.tag_name.clone(), r.asset(kind)?.clone())))
        {
            return Some(t);
        }
    }
    let kind = match kind {
        Kind::SetupLinux => Kind::Linux,
        Kind::SetupMsi => return Box::pin(fichier_a_telecharger(state, Kind::Setup)).await,
        k => k,
    };
    let releases = state.github.releases().await;
    releases
        .as_deref()
        .and_then(|l| github::latest(l))
        .and_then(|r| Some((r.tag_name.clone(), r.asset(kind)?.clone())))
}

/// `/install.sh` et `/install.ps1` : installation en une commande (`curl -fsSL …/install.sh | sh`,
/// `irm …/install.ps1 | iex`). Le script est rempli avec la dernière release au moment de la demande.
pub async fn installer_linux(State(state): State<Arc<AppState>>) -> Response {
    script_installation(&state, include_str!("../content/install/install.sh"), Kind::Linux).await
}

pub async fn installer_windows(State(state): State<Arc<AppState>>) -> Response {
    script_installation(&state, include_str!("../content/install/install.ps1"), Kind::Setup).await
}

async fn script_installation(state: &AppState, modele: &str, kind: Kind) -> Response {
    let trouve = fichier_a_telecharger(state, kind).await;
    let corps = match trouve {
        Some((tag, asset)) => remplir_script(modele, &state.site_url, &tag, &asset.name, &asset.browser_download_url),
        None => {
            let page = format!("https://github.com/{}/releases/latest", state.github.repo());
            if kind == Kind::Setup {
                format!("Write-Host 'Mistly: the latest version is unavailable, download it from {page}' -ForegroundColor Red\n")
            } else {
                format!("#!/bin/sh\necho 'Mistly: the latest version is unavailable, download it from {page}' >&2\nexit 1\n")
            }
        }
    };
    let mut res = corps.into_response();
    res.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/plain; charset=utf-8"));
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=300"));
    res
}

/// Remplace les `{{…}}` du modèle. Les valeurs viennent de GitHub : on écarte tout ce qui pourrait
/// sortir des guillemets simples du script.
fn remplir_script(modele: &str, site: &str, tag: &str, archive: &str, url: &str) -> String {
    let sur = |v: &str| v.chars().filter(|c| !matches!(c, '\'' | '"' | '`' | '$' | '\\' | '\n' | '\r')).collect::<String>();
    modele
        .replace("{{SITE}}", &sur(site))
        .replace("{{TAG}}", &sur(tag))
        .replace("{{ARCHIVE}}", &sur(archive))
        .replace("{{URL}}", &sur(url))
}

pub async fn robots(State(state): State<Arc<AppState>>) -> Response {
    let mut res = crate::seo::robots_txt(&state.site_url).into_response();
    res.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    res
}

pub async fn sitemap(State(state): State<Arc<AppState>>) -> Response {
    let mut res = crate::seo::sitemap_xml(&state.site_url).into_response();
    let h = res.headers_mut();
    h.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    h.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );
    res
}

/// Index de recherche plein texte de la doc, chargé par site.js à la première recherche.
pub async fn docs_search_index(Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, _) = i18n::negotiate(q.lang.as_deref(), &headers);
    let entries: Vec<_> = docs::get(lang)
        .pages
        .iter()
        .map(|p| serde_json::json!({ "slug": p.slug, "text": p.text }))
        .collect();
    let mut res = Json(entries).into_response();
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    );
    res
}

pub async fn not_found(
    State(state): State<Arc<AppState>>,
    uri: Uri,
    headers: HeaderMap,
) -> Response {
    let (lang, _) = i18n::negotiate(None, &headers);
    let path = uri.path().to_string();
    let p = page(&state, lang, &path, None);
    html_response(StatusCode::NOT_FOUND, not_found::render(&p), lang, false)
}

/// Infos de la dernière version (même format que l'ancienne fonction Cloudflare).
pub async fn api_latest(State(state): State<Arc<AppState>>) -> Response {
    let releases = state.github.releases().await;
    let Some(r) = releases.as_deref().and_then(|l| github::latest(l)) else {
        let mut res = (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({ "error": "unavailable" })),
        )
            .into_response();
        res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
        return res;
    };
    let mut res = Json(serde_json::json!({
        "version": r.tag_name,
        "date": r.published_at,
        "notes": r.notes(),
        "setupSize": r.asset(Kind::Setup).map(|a| a.size),
        "portableSize": r.asset(Kind::Portable).map(|a| a.size),
        "linuxSize": r.asset(Kind::Linux).map(|a| a.size),
    }))
    .into_response();
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=120"),
    );
    res
}

/// `/api/launcher/channels` : la dernière version de chaque canal du launcher, pour l'installateur
/// Windows (Mistly-Setup) qui la télécharge. Les URL sont celles des fichiers de la release ; leur
/// empreinte et leur signature sont à côté (`<url>.sha256`, `<url>.minisig`).
/// `{ "release": { "version", "tag", "windows": { "url", "size" }, "linux": … }, "beta": …, "dev": … }`
/// (le canal bêta reprend la version principale si elle est plus récente, le canal dev la bêta s'il
/// n'y a pas de build de développement).
pub async fn api_canaux(State(state): State<Arc<AppState>>) -> Response {
    let releases = state.github.releases().await;
    let corps = canaux(releases.as_deref().map(Vec::as_slice).unwrap_or_default());
    let disponible = !corps["release"].is_null();
    let mut res = Json(corps).into_response();
    if !disponible {
        *res.status_mut() = StatusCode::SERVICE_UNAVAILABLE;
        res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
    }
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=120"));
    res
}

/// Tag des builds de développement du launcher (`.github/workflows/dev-build.yml`).
const TAG_DEV: &str = "dev-latest";

fn canaux(liste: &[github::Release]) -> serde_json::Value {
    // version d'une release : son tag, ou pour « dev-latest » celle de son archive Windows
    let version = |r: &github::Release| -> Option<String> {
        if r.tag_name != TAG_DEV {
            return Some(r.tag_name.trim_start_matches('v').to_string());
        }
        let nom = &r.asset(Kind::Portable)?.name;
        Some(nom.strip_prefix("Misty-")?.strip_suffix(".zip")?.to_string())
    };
    let decrire = |r: &github::Release| -> Option<serde_json::Value> {
        let fichier = |k: Kind| r.asset(k).map(|a| serde_json::json!({ "url": a.browser_download_url, "size": a.size }));
        Some(serde_json::json!({
            "version": version(r)?,
            "tag": r.tag_name,
            "date": r.published_at,
            "windows": fichier(Kind::Portable),
            "linux": fichier(Kind::Linux),
        }))
    };
    let publiees = || liste.iter().filter(|r| !r.draft);
    let principale = publiees().find(|r| !r.prerelease);
    let beta = publiees()
        .filter(|r| r.prerelease && r.tag_name != TAG_DEV)
        .filter(|r| match (version(r), principale.and_then(version)) {
            (Some(b), Some(p)) => version_plus_recente(&b, &p),
            _ => true,
        })
        .max_by(|a, b| {
            let (va, vb) = (version(a).unwrap_or_default(), version(b).unwrap_or_default());
            if version_plus_recente(&va, &vb) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Less }
        })
        .or(principale);
    let dev = publiees().find(|r| r.tag_name == TAG_DEV).or(beta);
    serde_json::json!({
        "release": principale.and_then(decrire),
        "beta": beta.and_then(decrire),
        "dev": dev.and_then(decrire),
    })
}

/// « 0.5.2-beta.1 » plus récente que « 0.5.1 » ? (une pré-release passe avant sa version finale)
fn version_plus_recente(a: &str, b: &str) -> bool {
    fn cle(v: &str) -> (Vec<u64>, bool, Vec<u64>) {
        let (base, pre) = v.split_once('-').unwrap_or((v, ""));
        let nombres = |t: &str| -> Vec<u64> {
            t.split(|c: char| !c.is_ascii_digit()).filter(|x| !x.is_empty()).filter_map(|x| x.parse().ok()).collect()
        };
        (nombres(base), pre.is_empty(), nombres(pre))
    }
    cle(a) > cle(b)
}

/// `/download/setup`, `/download/msi`, `/download/portable` et `/download/linux` : le fichier de la dernière version, dans l'ordre
/// 1. la copie sur le serveur (voir `miroir`) ;
/// 2. sinon, le fichier relayé depuis GitHub (l'utilisateur reste sur le domaine du site) ;
/// 3. sinon, une redirection vers GitHub : un téléchargement ne finit jamais sur une erreur.
pub async fn download(
    State(state): State<Arc<AppState>>,
    Path(kind): Path<String>,
    req: axum::extract::Request,
) -> Response {
    let Some(kind) = Kind::from_slug(&kind) else {
        return (StatusCode::NOT_FOUND, "Type inconnu").into_response();
    };
    // Linux : l'installateur (comme sous Windows), sinon l'archive du launcher. Le script
    // install.sh, lui, extrait toujours l'archive du launcher.
    let kind = if kind == Kind::Linux { Kind::SetupLinux } else { kind };
    let page_github = format!("https://github.com/{}/releases/latest", state.github.repo());
    let Some((_, asset)) = fichier_a_telecharger(&state, kind).await else {
        return redirection(&page_github);
    };
    let disposition = format!("attachment; filename=\"{}\"", asset.name.replace('"', ""));
    let content_type = asset
        .content_type
        .clone()
        .filter(|t| !t.is_empty())
        .unwrap_or_else(|| "application/octet-stream".into());

    // 1. copie locale (reprise des téléchargements interrompus gérée par ServeFile)
    if let Some(chemin) = state.github.miroir.fichier(&asset) {
        use tower::ServiceExt;
        let Ok(res) = tower_http::services::ServeFile::new(chemin).oneshot(req).await;
        let mut res = res.map(Body::new);
        for (name, value) in [(header::CONTENT_DISPOSITION, &disposition), (header::CONTENT_TYPE, &content_type)] {
            if let Ok(v) = HeaderValue::from_str(value) {
                res.headers_mut().insert(name, v);
            }
        }
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=300"));
        return res;
    }

    // 2. relais depuis GitHub
    let upstream = match state.github.miroir.http().get(&asset.browser_download_url).send().await {
        Ok(r) if r.status().is_success() => r,
        // 3. dernier recours : GitHub directement
        _ => return redirection(&asset.browser_download_url),
    };
    let longueur = upstream.content_length().unwrap_or(asset.size);
    let mut res = Response::new(Body::from_stream(upstream.bytes_stream()));
    let h = res.headers_mut();
    for (name, value) in [
        (header::CONTENT_TYPE, content_type),
        (header::CONTENT_LENGTH, longueur.to_string()),
        (header::CONTENT_DISPOSITION, disposition),
        (header::CACHE_CONTROL, "public, max-age=300".to_string()),
    ] {
        if let Ok(v) = HeaderValue::from_str(&value) {
            h.insert(name, v);
        }
    }
    res
}

/// `/api/client/release` (`?pre=true` : les pré-releases aussi, `?channel=dev` : le build de
/// développement) : la dernière release de Mistly
/// Client pour le launcher, lue dans le cache du site (GitHub n'est lu que toutes les 5 minutes, par
/// le site, quel que soit le nombre de launchers) :
/// `{ "tag", "prerelease", "manifest": <misty-client.json>, "files": { "<nom>": { "url", "size" } } }`.
/// Les fichiers déjà copiés sur le serveur y sont téléchargés (`/download/client/<nom>`), les autres
/// chez GitHub.
pub async fn api_client_release(
    State(state): State<Arc<AppState>>,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let pre = q.get("pre").is_some_and(|v| v == "true" || v == "1");
    // `?channel=dev` : le build de développement (release « dev-latest », refaite à chaque push
    // sur main) ; jamais proposé aux autres canaux
    let dev = q.get("channel").is_some_and(|v| v == "dev");
    let releases = state.client_releases.releases().await;
    // la plus récente qui a déjà sa liste de jars : juste après une publication, le workflow de la
    // release met une dizaine de minutes à les joindre, et la précédente sert encore
    let release = releases.as_deref().and_then(|l| {
        l.iter()
            .filter(|r| !r.draft && (pre || dev || !r.prerelease))
            .filter(|r| (r.tag_name == TAG_DEV) == dev)
            .find(|r| r.assets.iter().any(|a| a.name == MANIFESTE_CLIENT))
    });
    let Some(r) = release else {
        return indisponible();
    };
    let Some(manifeste) = manifeste_client(&state, r).await else {
        return indisponible();
    };
    let fichiers: serde_json::Map<String, serde_json::Value> = r
        .assets
        .iter()
        .map(|a| {
            let url = if state.client_releases.miroir.fichier(a).is_some() {
                format!("{}/download/client/{}", state.site_url, a.name)
            } else {
                a.browser_download_url.clone()
            };
            (a.name.clone(), serde_json::json!({ "url": url, "size": a.size }))
        })
        .collect();
    let mut res = Json(serde_json::json!({
        "tag": r.tag_name,
        "prerelease": r.prerelease,
        "manifest": manifeste,
        "files": fichiers,
    }))
    .into_response();
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=60"));
    res
}

/// La liste des jars publiée avec chaque release de Mistly Client.
const MANIFESTE_CLIENT: &str = "misty-client.json";

/// `misty-client.json` de cette release : la copie du serveur, sinon lu une fois chez GitHub et
/// gardé en mémoire (une release publiée ne change plus ; « dev-latest » est refaite à chaque build,
/// d'où sa date de publication dans la clé).
async fn manifeste_client(state: &AppState, r: &github::Release) -> Option<serde_json::Value> {
    static LUS: std::sync::LazyLock<std::sync::Mutex<HashMap<String, serde_json::Value>>> =
        std::sync::LazyLock::new(Default::default);
    let cle = format!("{} {}", r.tag_name, r.published_at.as_deref().unwrap_or(""));
    if let Some(m) = LUS.lock().unwrap().get(&cle) {
        return Some(m.clone());
    }
    let asset = r.assets.iter().find(|a| a.name == MANIFESTE_CLIENT)?;
    let octets = match state.client_releases.miroir.fichier(asset) {
        Some(chemin) => tokio::fs::read(chemin).await.ok()?,
        None => {
            let rep = state.client_releases.miroir.http().get(&asset.browser_download_url).send().await.ok()?;
            rep.error_for_status().ok()?.bytes().await.ok()?.to_vec()
        }
    };
    let m: serde_json::Value = serde_json::from_slice(&octets).ok()?;
    // la liste d'une autre release (copie périmée) : jamais servie, les jars n'y correspondraient pas
    if !version_du_tag(m["version"].as_str(), &r.tag_name) {
        eprintln!("Mistly Client : {MANIFESTE_CLIENT} de la release {} ne correspond pas à son tag", r.tag_name);
        return None;
    }
    let mut lus = LUS.lock().unwrap();
    // les listes des builds de dev précédents ne resservent plus
    lus.retain(|k, _| !k.starts_with(&format!("{} ", r.tag_name)));
    lus.insert(cle, m.clone());
    Some(m)
}

/// La version de `misty-client.json` va avec ce tag : la même (sans `v`), ou une version
/// `x.y.z-dev.n` pour « dev-latest ». Sans version, la liste est acceptée.
fn version_du_tag(version: Option<&str>, tag: &str) -> bool {
    match version {
        None => true,
        Some(v) if tag == TAG_DEV => v.contains("-dev."),
        Some(v) => v == tag.trim_start_matches('v'),
    }
}

fn indisponible() -> Response {
    let mut res = (StatusCode::SERVICE_UNAVAILABLE, Json(serde_json::json!({ "error": "unavailable" }))).into_response();
    res.headers_mut().insert(header::RETRY_AFTER, HeaderValue::from_static("60"));
    res
}

/// `/download/client/<nom>` : un fichier d'une release de Mistly Client (un jar), depuis la copie du
/// serveur, sinon une redirection vers GitHub.
pub async fn download_client(
    State(state): State<Arc<AppState>>,
    Path(nom): Path<String>,
    req: axum::extract::Request,
) -> Response {
    let releases = state.client_releases.releases().await;
    let Some(asset) = releases.as_deref().into_iter().flatten().flat_map(|r| r.assets.iter()).find(|a| a.name == nom) else {
        return (StatusCode::NOT_FOUND, "Fichier inconnu").into_response();
    };
    if let Some(chemin) = state.client_releases.miroir.fichier(asset) {
        use tower::ServiceExt;
        let Ok(res) = tower_http::services::ServeFile::new(chemin).oneshot(req).await;
        let mut res = res.map(Body::new);
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400, immutable"));
        return res;
    }
    redirection(&asset.browser_download_url)
}

fn redirection(url: &str) -> Response {
    let mut res = StatusCode::FOUND.into_response();
    if let Ok(v) = HeaderValue::from_str(url) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// `/status` : état des services dont Mistly a besoin (vérifiés par le site toutes les minutes).
pub async fn status_page(
    State(state): State<Arc<AppState>>,
    Query(q): Query<PageQuery>,
    headers: HeaderMap,
) -> Response {
    let (lang, remember) = i18n::negotiate(q.lang.as_deref(), &headers);
    let count = state.github.releases().await.map(|l| l.len());
    let mut p = page(&state, lang, "/status", count);
    // Sur status.<domaine>, les liens de la navigation et du pied de page mènent au site principal
    if sous_domaine_statut(&headers) {
        p.base = &state.site_url;
    }
    let markup = status_view::render(&p, &state.status.lignes(), &state.status.incidents(), state.status.dispo_globale(), state.status.age(), &state.deploiements.liste());
    let mut res = html_response(StatusCode::OK, markup, lang, remember);
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// `/status.json` : la même chose pour les robots (et les curieux).
pub async fn status_json(State(state): State<Arc<AppState>>) -> Response {
    let services: Vec<_> = state
        .status
        .lignes()
        .iter()
        .map(|l| {
            let s = &crate::status::SERVICES[l.index];
            serde_json::json!({
                "name": s.nom,
                "url": s.url,
                "state": l.actuel.map(|m| m.etat.slug()),
                "latency_ms": l.actuel.and_then(|m| m.latence).map(|d| d.as_millis() as u64),
                "uptime_30d_percent": l.dispo,
                "days": l.jours.iter().map(|(d, j)| serde_json::json!({
                    "date": d.to_string(),
                    "state": j.map(|j| j.etat().slug()),
                    "uptime_percent": j.map(|j| j.dispo()),
                    "checks": j.map(|j| j.total()).unwrap_or(0),
                })).collect::<Vec<_>>(),
                "minutes": l.minutes.iter().map(|(t, m)| serde_json::json!({
                    "start": t,
                    "state": m.map(|m| m.etat.slug()),
                    "latency_ms": m.and_then(|m| m.ms),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let mut res = Json(serde_json::json!({
        "checked_seconds_ago": state.status.age(),
        "uptime_30d_percent": state.status.dispo_globale(),
        "incidents": state.status.incidents().iter().map(|i| serde_json::json!({
            "service": i.service,
            "kind": if i.panne { "outage" } else { "slowdown" },
            "start": i.debut,
            "end": i.fin,
        })).collect::<Vec<_>>(),
        "services": services,
    }))
    .into_response();
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// `/site.webmanifest`
pub async fn manifest(Query(q): Query<PageQuery>, headers: HeaderMap) -> Response {
    let (lang, _) = i18n::negotiate(q.lang.as_deref(), &headers);
    let mut res = ([(header::CONTENT_TYPE, "application/manifest+json")], crate::seo::manifest(lang.tr())).into_response();
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    res
}

/// `/indexnow.txt` : la clé IndexNow (`INDEXNOW_KEY`), pour prouver que les annonces viennent du site.
pub async fn indexnow_cle() -> Response {
    match std::env::var("INDEXNOW_KEY").ok().filter(|k| (8..=128).contains(&k.len())) {
        Some(k) => ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], k).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

/// Redirection permanente (301).
fn redirection_permanente(cible: &str) -> Response {
    let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
    if let Ok(v) = HeaderValue::from_str(cible) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    res
}

/// Le tableau de bord sur son sous-domaine (`a0.<domaine>`), avant le routage : `/` devient
/// `/admin`, et les chemins hors de `/admin` y sont rangés (`/players` → `/admin/players`). Les
/// fichiers statiques et les têtes des joueurs (`/skin/…`) restent servis tels quels.
pub fn sous_domaine_admin(mut req: axum::extract::Request) -> axum::extract::Request {
    let sur_a0 = req
        .headers()
        .get("x-forwarded-host")
        .or_else(|| req.headers().get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| h.to_ascii_lowercase().starts_with("a0."));
    if !sur_a0 {
        return req;
    }
    let chemin = req.uri().path();
    let garde = ["/admin", "/css/", "/js/", "/assets/", "/vendor/", "/skin/", "/robots.txt", "/site.webmanifest"]
        .iter()
        .any(|p| chemin.starts_with(p));
    if !garde {
        let nouveau = format!(
            "/admin{}{}",
            if chemin == "/" { "" } else { chemin },
            req.uri().query().map(|q| format!("?{q}")).unwrap_or_default()
        );
        if let Ok(uri) = nouveau.parse() {
            *req.uri_mut() = uri;
        }
    }
    req
}

/// La requête arrive-t-elle sur le sous-domaine de la documentation (`docs.<domaine>`) ?
fn sous_domaine_docs(entetes: &HeaderMap) -> bool {
    entetes
        .get("x-forwarded-host")
        .or_else(|| entetes.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| h.to_ascii_lowercase().starts_with("docs."))
}

/// La requête arrive-t-elle sur le sous-domaine de la boutique (`shop.<domaine>`) ?
fn sous_domaine_boutique(entetes: &HeaderMap) -> bool {
    entetes
        .get("x-forwarded-host")
        .or_else(|| entetes.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| h.to_ascii_lowercase().starts_with("shop."))
}

/// La requête arrive-t-elle sur le sous-domaine de statut (`status.<domaine>`) ?
fn sous_domaine_statut(entetes: &HeaderMap) -> bool {
    entetes
        .get("x-forwarded-host")
        .or_else(|| entetes.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .is_some_and(|h| h.to_ascii_lowercase().starts_with("status."))
}

/// Adresse vers laquelle renvoie un sous-domaine raccourci (`donate.`, `discord.`), sinon None.
/// Sans page de dons (`DONATE_URL` vide), `donate.` mène à l'accueil.
fn raccourci(hote: &str) -> Option<String> {
    if hote.starts_with("donate.") {
        let accueil = format!("https://{}", hote.trim_start_matches("donate."));
        return Some(crate::views::layout::DONATE_URL.clone().unwrap_or(accueil));
    }
    if hote.starts_with("discord.") {
        // l'invitation elle-même (DISCORD_URL est ce sous-domaine : il bouclerait)
        return Some(crate::views::layout::DISCORD_INVITE.to_string());
    }
    None
}

/// Anciennes adresses (misty-launcher.online, www.) : les pages redirigent pour de bon vers le
/// domaine principal, pour que les moteurs de recherche n'en gardent qu'une. L'API, les
/// téléchargements restent servis sur toutes les adresses (le launcher les appelle).
///
/// Le sous-domaine `status.<domaine>` sert la page de statut à sa racine (`/`), avec les
/// fichiers statiques et `/status.json` ; ses autres pages renvoient vers le domaine principal.
pub async fn domaine_principal(
    State(state): State<Arc<AppState>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let hote = req
        .headers()
        .get("x-forwarded-host")
        .or_else(|| req.headers().get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .map(|h| h.split(':').next().unwrap_or(h).to_ascii_lowercase());
    let principal = state.site_url.split("://").nth(1).unwrap_or("").trim_end_matches('/').to_ascii_lowercase();
    let chemin = req.uri().path();
    let page = req.method() == axum::http::Method::GET
        && !["/api/", "/download/", "/skin/", "/cape/", "/player/", "/admin", "/status.json", "/indexnow"]
            .iter()
            .any(|p| chemin.starts_with(p));
    // Raccourcis : donate.<domaine> → la page de dons, discord.<domaine> → le serveur Discord
    // (redirection temporaire : la cible peut changer sans rester dans le cache des navigateurs)
    if let Some(cible) = hote.as_deref().and_then(raccourci) {
        let mut res = StatusCode::FOUND.into_response();
        if let Ok(v) = HeaderValue::from_str(&cible) {
            res.headers_mut().insert(header::LOCATION, v);
        }
        res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        return res;
    }
    if let Some(h) = &hote
        && h.starts_with("docs.")
        && req.method() == axum::http::Method::GET
    {
        let utile = ["/css/", "/js/", "/assets/", "/vendor/", "/skin/", "/site.webmanifest", "/robots.txt"]
            .iter()
            .any(|p| chemin.starts_with(p));
        if utile {
            return next.run(req).await;
        }
        let q = Query::<PageQuery>::try_from_uri(req.uri()).unwrap_or(Query(PageQuery::default()));
        let entetes = req.headers().clone();
        let uri = req.uri().clone();
        // (le routage est déjà fait quand ce middleware tourne : on appelle les pages directement)
        match chemin {
            "/" => return docs_index(State(state.clone()), q, entetes).await,
            "/search.json" => return docs_search_index(q, entetes).await,
            _ => {}
        }
        let requete = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        if let Some(reste) = chemin.strip_prefix("/docs")
            && (reste.is_empty() || reste.starts_with('/'))
        {
            return redirection_permanente(&format!("/{}{requete}", reste.trim_start_matches('/')));
        }
        let slug = chemin.trim_start_matches('/');
        if !slug.contains('/') && docs::get(Lang::En).find(slug).is_some() {
            return docs_page(State(state.clone()), Path(slug.to_string()), q, uri, entetes).await;
        }
        return redirection_permanente(&format!("{}{}", state.site_url, req.uri().path_and_query().map_or("/", |p| p.as_str())));
    }
    if let Some(h) = &hote
        && h.starts_with("shop.")
        && req.method() == axum::http::Method::GET
    {
        // les fichiers et relais dont la boutique a besoin (aperçu 3D : skins, capes, modèles)
        let utile = ["/css/", "/js/", "/assets/", "/vendor/", "/models/", "/skin/", "/cape/", "/player/", "/site.webmanifest", "/robots.txt"]
            .iter()
            .any(|p| chemin.starts_with(p));
        if utile {
            return next.run(req).await;
        }
        let q = Query::<PageQuery>::try_from_uri(req.uri()).unwrap_or(Query(PageQuery::default()));
        let entetes = req.headers().clone();
        let uri = req.uri().clone();
        // (le routage est déjà fait quand ce middleware tourne : on appelle les pages directement)
        if chemin == "/" {
            return shop(State(state.clone()), q, entetes).await;
        }
        if chemin == "/wishlist" {
            return shop_wishlist(State(state.clone()), q, entetes).await;
        }
        if let Some(cle) = chemin.strip_prefix("/item/") {
            return shop_item(State(state.clone()), Path(cle.to_string()), q, uri, entetes).await;
        }
        if let Some(cat) = shop::Catalogue::from_slug(chemin.trim_start_matches('/')) {
            return shop_catalogue(State(state.clone()), Path(cat.slug().to_string()), q, uri, entetes).await;
        }
        // /shop et /shop/<catégorie> → la même page à la racine du sous-domaine ; le reste → le site
        let requete = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        let cible = match chemin.strip_prefix("/shop") {
            Some(reste) if reste.is_empty() || reste.starts_with('/') => format!("/{}{requete}", reste.trim_start_matches('/')),
            _ => format!("{}{}", state.site_url, req.uri().path_and_query().map_or("/", |p| p.as_str())),
        };
        return redirection_permanente(&cible);
    }
    if let Some(h) = &hote
        && h.starts_with("status.")
        && req.method() == axum::http::Method::GET
    {
        let statique = ["/css/", "/js/", "/assets/", "/vendor/", "/status.json", "/site.webmanifest", "/robots.txt"]
            .iter()
            .any(|p| chemin.starts_with(p));
        if chemin == "/" {
            // (le routage est déjà fait quand ce middleware tourne : on appelle la page directement)
            let q = Query::<PageQuery>::try_from_uri(req.uri()).unwrap_or(Query(PageQuery::default()));
            let entetes = req.headers().clone();
            return status_page(State(state.clone()), q, entetes).await;
        }
        if !statique {
            // /status → la racine du sous-domaine ; le reste → le site principal
            let cible = if chemin == "/status" {
                format!("/{}", req.uri().query().map(|q| format!("?{q}")).unwrap_or_default())
            } else {
                format!("{}{}", state.site_url, req.uri().path_and_query().map_or("/", |p| p.as_str()))
            };
            let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
            if let Ok(v) = HeaderValue::from_str(&cible) {
                res.headers_mut().insert(header::LOCATION, v);
            }
            return res;
        }
        return next.run(req).await;
    }
    // Le tableau de bord n'existe que sur son sous-domaine (a0.<domaine>) : sur le site principal
    // (et ses anciennes adresses), /admin n'existe pas. En local (localhost), il reste ouvert pour les essais.
    if (chemin == "/admin" || chemin.starts_with("/admin/"))
        && let Some(h) = &hote
        && !h.starts_with("a0.")
        && !principal.is_empty()
        && (h == &principal || h.ends_with(&format!(".{principal}")) || h.ends_with("misty-launcher.online"))
    {
        return StatusCode::NOT_FOUND.into_response();
    }
    // Avec DOCS_URL réglée, /docs et ses pages partent vers le sous-domaine de la doc
    if let Some(reste) = chemin.strip_prefix("/docs")
        && (reste.is_empty() || reste.starts_with('/'))
        && let Some(url) = crate::views::layout::DOCS_URL.as_deref()
    {
        let requete = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        return redirection_permanente(&format!("{url}/{}{requete}", reste.trim_start_matches('/')));
    }
    // Avec SHOP_URL réglée, /shop et ses catégories partent vers le sous-domaine de la boutique
    if let Some(reste) = chemin.strip_prefix("/shop")
        && (reste.is_empty() || reste.starts_with('/'))
        && let Some(url) = crate::views::layout::SHOP_URL.as_deref()
    {
        let requete = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
        return redirection_permanente(&format!("{url}/{}{requete}", reste.trim_start_matches('/')));
    }
    // Avec STATUS_URL réglée, /status du site principal part vers le sous-domaine
    if chemin == "/status"
        && let Some(url) = crate::views::layout::STATUS_URL.as_deref()
    {
        let cible = format!("{url}{}", req.uri().query().map(|q| format!("?{q}")).unwrap_or_default());
        let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
        if let Ok(v) = HeaderValue::from_str(&cible) {
            res.headers_mut().insert(header::LOCATION, v);
        }
        return res;
    }
    if let Some(h) = hote {
        let ancien = h != principal && (h == format!("www.{principal}") || h.ends_with("misty-launcher.online"));
        if ancien && page && !principal.is_empty() {
            let cible = format!("{}{}", state.site_url, req.uri().path_and_query().map_or("/", |p| p.as_str()));
            let mut res = StatusCode::MOVED_PERMANENTLY.into_response();
            if let Ok(v) = HeaderValue::from_str(&cible) {
                res.headers_mut().insert(header::LOCATION, v);
            }
            return res;
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests_systeme {
    use super::*;

    fn avec(nom: &'static str, valeur: &'static str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(nom, HeaderValue::from_static(valeur));
        h
    }

    #[test]
    fn detecte_linux() {
        let ua = |v| avec("user-agent", v);
        assert!(visiteur_linux(&ua("Mozilla/5.0 (X11; Linux x86_64; rv:133.0) Gecko/20100101 Firefox/133.0")));
        assert!(visiteur_linux(&ua("Mozilla/5.0 (X11; Ubuntu; Linux x86_64) AppleWebKit/537.36 Chrome/131.0")));
        assert!(!visiteur_linux(&ua("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0")));
        assert!(!visiteur_linux(&ua("Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/131.0 Mobile")));
        assert!(!visiteur_linux(&ua("Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) AppleWebKit/537.36 Chrome/131.0")));
        assert!(!visiteur_linux(&HeaderMap::new()));
        assert!(visiteur_linux(&avec("sec-ch-ua-platform", "\"Linux\"")));
        assert!(!visiteur_linux(&avec("sec-ch-ua-platform", "\"Android\"")));
        assert!(!visiteur_linux(&avec("sec-ch-ua-platform", "\"Chrome OS\"")));
    }
}

#[cfg(test)]
mod tests_canaux {
    use super::canaux;
    use crate::github::{Asset, Release};

    fn release(tag: &str, pre: bool, zip: &str) -> Release {
        Release {
            tag_name: tag.into(),
            name: None,
            body: None,
            html_url: String::new(),
            published_at: None,
            prerelease: pre,
            draft: false,
            assets: vec![Asset { name: zip.into(), size: 1, browser_download_url: format!("https://x/{zip}"), content_type: None, download_count: 0 }],
        }
    }

    #[test]
    fn un_canal_par_version() {
        let liste = vec![
            release("dev-latest", true, "Misty-0.5.2-dev.7.zip"),
            release("0.5.2-beta.1", true, "Misty-0.5.2-beta.1.zip"),
            release("0.5.1", false, "Misty-0.5.1.zip"),
            release("0.5.1-beta.2", true, "Misty-0.5.1-beta.2.zip"),
        ];
        let c = canaux(&liste);
        assert_eq!(c["release"]["version"], "0.5.1");
        assert_eq!(c["beta"]["version"], "0.5.2-beta.1");
        assert_eq!(c["dev"]["version"], "0.5.2-dev.7");
        assert_eq!(c["dev"]["windows"]["url"], "https://x/Misty-0.5.2-dev.7.zip");
        // une bêta plus ancienne que la version principale : le canal bêta prend la principale
        let c = canaux(&liste[2..]);
        assert_eq!(c["beta"]["version"], "0.5.1");
        assert_eq!(c["dev"]["version"], "0.5.1");
        assert!(canaux(&[])["release"].is_null());
    }
}

#[cfg(test)]
mod tests_installation {
    use super::remplir_script;

    #[test]
    fn scripts_remplis() {
        for modele in [include_str!("../content/install/install.sh"), include_str!("../content/install/install.ps1")] {
            let s = remplir_script(modele, "https://mistly.cc", "0.5.1", "a'b.tar.gz", "https://x/y");
            assert!(!s.contains("{{"), "champ non rempli");
            assert!(s.contains("0.5.1") && s.contains("ab.tar.gz") && !s.contains("a'b"));
        }
    }
}

#[cfg(test)]
mod tests_raccourcis {

    #[test]
    fn version_du_manifeste_client() {
        assert!(version_du_tag(Some("1.0.44"), "1.0.44"));
        assert!(version_du_tag(Some("1.0.44"), "v1.0.44"));
        assert!(!version_du_tag(Some("1.0.43"), "1.0.44"));
        assert!(version_du_tag(Some("1.0.44-dev.1"), "dev-latest"));
        assert!(!version_du_tag(Some("1.0.44"), "dev-latest"));
        assert!(version_du_tag(None, "1.0.44"));
    }
    use super::*;

    #[test]
    fn sous_domaines_raccourcis() {
        assert_eq!(raccourci("discord.mistly.cc").as_deref(), Some(crate::views::layout::DISCORD_INVITE));
        assert!(raccourci("donate.mistly.cc").is_some_and(|u| u.starts_with("https://")));
        assert_eq!(raccourci("mistly.cc"), None);
        assert_eq!(raccourci("docs.mistly.cc"), None);
    }
}
