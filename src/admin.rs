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
//! Tableau de bord de l'équipe (`/admin`) : joueurs en ligne, fiche de chaque joueur (donner ou
//! retirer des cosmétiques, bannir, expulser, note), règles des cosmétiques, rapports de logs,
//! journal des changements et éditeur de la base.
//!
//! Protégé par le mot de passe `ADMIN_PASSWORD` (12 caractères ou plus ; sans lui, `/admin`
//! n'existe pas). La session est un cookie signé (HMAC-SHA256, clé tirée du mot de passe : le
//! changer déconnecte tout le monde), `HttpOnly`, `Secure`, `SameSite=Strict`. Elle expire après
//! 5 minutes sans activité (chaque page ou action la prolonge ; le rafraîchissement automatique
//! des pages, lui, ne la prolonge pas). Les formulaires vérifient en plus l'en-tête `Origin`.
//! Trop de mots de passe faux depuis une adresse la bloquent, de plus en plus longtemps
//! (15 minutes, puis 30, 1 heure… jusqu'à 24 heures).

use axum::Form;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::client::{avec_tirets, uuid_normalise};
use crate::registre::{self, Regle};
use crate::views::admin as vue;

const COOKIE: &str = "mistly_admin";
/// Une session expire après ce temps sans activité.
const SESSION: u64 = 5 * 60;
/// Mots de passe faux par adresse avant un blocage.
const MAX_ESSAIS: u32 = 5;
/// Premier blocage ; chaque blocage suivant dure deux fois plus (24 heures au plus).
const BLOCAGE: Duration = Duration::from_secs(15 * 60);
const BLOCAGE_MAX: Duration = Duration::from_secs(24 * 3600);
/// Les blocages passés sont oubliés après ce temps sans mot de passe faux.
const OUBLI: Duration = Duration::from_secs(24 * 3600);
/// En-tête des requêtes du rafraîchissement automatique (admin.js) : elles ne prolongent pas la
/// session.
const AUTO: &str = "x-mistly-auto";

/// Essais d'une adresse : mots de passe faux depuis le dernier blocage, blocages déjà subis, fin
/// du blocage en cours, dernier essai raté.
#[derive(Clone, Copy)]
struct Essais {
    rates: u32,
    blocages: u32,
    bloque_jusqua: Option<Instant>,
    dernier: Instant,
}
/// Joueurs par page dans la liste.
pub const PAR_PAGE: usize = 50;

pub struct Admin {
    mot_de_passe: Option<String>,
    /// Clé des cookies de session, tirée du mot de passe
    cle: Vec<u8>,
    /// adresse → ses essais ratés et ses blocages
    essais: Mutex<HashMap<String, Essais>>,
}

impl Admin {
    pub fn new() -> Self {
        let mot_de_passe = std::env::var("ADMIN_PASSWORD").ok().filter(|m| m.chars().count() >= 12);
        if std::env::var("ADMIN_PASSWORD").is_ok_and(|m| !m.is_empty()) && mot_de_passe.is_none() {
            eprintln!("ADMIN_PASSWORD trop court (12 caractères au moins) : tableau de bord désactivé");
        }
        Self::avec(mot_de_passe)
    }

    fn avec(mot_de_passe: Option<String>) -> Self {
        let cle = mot_de_passe
            .as_deref()
            .map(|m| Sha256::digest(format!("mistly-admin-session:{m}")).to_vec())
            .unwrap_or_default();
        Self { mot_de_passe, cle, essais: Mutex::default() }
    }

    fn actif(&self) -> bool {
        self.mot_de_passe.is_some()
    }

    fn signer(&self, texte: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.cle).expect("HMAC accepte toute clé");
        mac.update(texte.as_bytes());
        mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    fn nouvelle_session(&self) -> String {
        let fin = registre::maintenant() + SESSION;
        format!("{fin}.{}", self.signer(&fin.to_string()))
    }

    fn session_valide(&self, valeur: &str) -> bool {
        let Some((fin, sig)) = valeur.split_once('.') else { return false };
        egal(&self.signer(fin), sig) && fin.parse::<u64>().is_ok_and(|f| f > registre::maintenant())
    }

    fn connecte(&self, entetes: &HeaderMap) -> bool {
        self.actif() && cookie(entetes, COOKIE).is_some_and(|v| self.session_valide(&v))
    }

    /// Temps de blocage restant pour cette adresse (None : elle peut essayer).
    fn bloquee(&self, adresse: &str) -> Option<Duration> {
        let mut e = self.essais.lock().unwrap();
        e.retain(|_, x| x.dernier.elapsed() < OUBLI || x.bloque_jusqua.is_some_and(|f| f > Instant::now()));
        let fin = e.get(adresse)?.bloque_jusqua?;
        fin.checked_duration_since(Instant::now())
    }

    /// Un mot de passe faux ; au bout de MAX_ESSAIS, l'adresse est bloquée (renvoie la durée).
    fn rate(&self, adresse: &str) -> Option<Duration> {
        let mut e = self.essais.lock().unwrap();
        let x = e.entry(adresse.to_string()).or_insert(Essais { rates: 0, blocages: 0, bloque_jusqua: None, dernier: Instant::now() });
        x.dernier = Instant::now();
        x.rates += 1;
        if x.rates < MAX_ESSAIS {
            return None;
        }
        let duree = BLOCAGE.saturating_mul(1 << x.blocages.min(10)).min(BLOCAGE_MAX);
        x.rates = 0;
        x.blocages += 1;
        x.bloque_jusqua = Some(Instant::now() + duree);
        Some(duree)
    }

    fn reussi(&self, adresse: &str) {
        self.essais.lock().unwrap().remove(adresse);
    }

    fn mot_de_passe_juste(&self, essai: &str) -> bool {
        self.mot_de_passe.as_deref().is_some_and(|m| {
            // comparaison des empreintes : même durée quelle que soit la longueur de l'essai
            egal(&hex(&Sha256::digest(m)), &hex(&Sha256::digest(essai)))
        })
    }
}

fn hex(o: &[u8]) -> String {
    o.iter().map(|b| format!("{b:02x}")).collect()
}

/// Comparaison en temps constant.
fn egal(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn cookie(entetes: &HeaderMap, nom: &str) -> Option<String> {
    entetes
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == nom)
        .map(|(_, v)| v.to_string())
}

/// Un formulaire envoyé depuis une autre origine est refusé (en plus de `SameSite=Strict`).
fn meme_origine(entetes: &HeaderMap) -> bool {
    let Some(origine) = entetes.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let hote = entetes
        .get("x-forwarded-host")
        .or_else(|| entetes.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    origine.split_once("://").is_some_and(|(_, h)| h == hote)
}

/// Les pages du tableau de bord : jamais en cache, jamais indexées, jamais dans un cadre.
fn page(markup: maud::Markup) -> Response {
    let mut res = markup.into_response();
    entetes_prives(res.headers_mut());
    res
}

fn entetes_prives(h: &mut HeaderMap) {
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    h.insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("same-origin"));
}

fn redirection(vers: &str) -> Response {
    let mut res = StatusCode::SEE_OTHER.into_response();
    if let Ok(v) = HeaderValue::from_str(vers) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    entetes_prives(res.headers_mut());
    res
}

/// Retour à une page avec un message (`?ok=` ou `?err=`).
fn retour(chemin: &str, ok: bool, message: &str) -> Response {
    let sep = if chemin.contains('?') { '&' } else { '?' };
    redirection(&format!("{chemin}{sep}{}={}", if ok { "ok" } else { "err" }, encoder(message)))
}

fn encoder(texte: &str) -> String {
    texte
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Garde de chaque page : 404 sans mot de passe configuré, page de connexion sans session.
macro_rules! garde {
    ($state:expr, $entetes:expr) => {
        if !$state.admin.actif() {
            return StatusCode::NOT_FOUND.into_response();
        }
        if !$state.admin.connecte(&$entetes) {
            return redirection("/admin/login");
        }
    };
    ($state:expr, $entetes:expr, post) => {
        garde!($state, $entetes);
        if !meme_origine(&$entetes) {
            return (StatusCode::FORBIDDEN, "Origin refused").into_response();
        }
    };
}

#[derive(Deserialize, Default)]
pub struct Message {
    ok: Option<String>,
    err: Option<String>,
}

impl Message {
    fn vue(&self) -> vue::Flash<'_> {
        vue::Flash { ok: self.ok.as_deref(), err: self.err.as_deref() }
    }
}

// ---------- Session ----------

/// Chaque page ou action du tableau de bord prolonge la session de 5 minutes (pas les requêtes du
/// rafraîchissement automatique : sans activité, la session expire).
pub async fn prolonger(State(state): State<Arc<AppState>>, req: axum::extract::Request, next: axum::middleware::Next) -> Response {
    let chemin = req.uri().path().to_string();
    let auto = req.headers().contains_key(AUTO);
    let connecte = chemin.starts_with("/admin") && chemin != "/admin/logout" && state.admin.connecte(req.headers());
    let mut res = next.run(req).await;
    if connecte && !auto && !res.headers().contains_key(header::SET_COOKIE) {
        let c = format!("{COOKIE}={}; Path=/; Max-Age={SESSION}; HttpOnly; Secure; SameSite=Strict", state.admin.nouvelle_session());
        if let Ok(v) = HeaderValue::from_str(&c) {
            res.headers_mut().insert(header::SET_COOKIE, v);
        }
    }
    res
}

// ---------- Connexion ----------

pub async fn page_connexion(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    if !state.admin.actif() {
        return StatusCode::NOT_FOUND.into_response();
    }
    if state.admin.connecte(&entetes) {
        return redirection("/admin");
    }
    page(vue::connexion(m.err.as_deref(), &state.scene))
}

#[derive(Deserialize)]
pub struct Identifiants {
    password: String,
}

pub async fn connexion(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(f): Form<Identifiants>) -> Response {
    let a = &state.admin;
    if !a.actif() {
        return StatusCode::NOT_FOUND.into_response();
    }
    if !meme_origine(&entetes) {
        return (StatusCode::FORBIDDEN, "Origin refused").into_response();
    }
    let adresse = crate::presence::adresse(&entetes);
    if let Some(reste) = a.bloquee(&adresse) {
        let minutes = reste.as_secs().div_ceil(60);
        return retour("/admin/login", false, &format!("Too many wrong passwords: this address is blocked for {minutes} more minute(s)."));
    }
    if !a.mot_de_passe_juste(&f.password) {
        let blocage = a.rate(&adresse);
        eprintln!("Tableau de bord : mot de passe refusé ({adresse})");
        state.registre.modifier_par(Some(&adresse), "Failed sign-in (wrong password)", |_| ());
        if let Some(d) = blocage {
            let minutes = d.as_secs() / 60;
            state.registre.modifier_par(Some(&adresse), &format!("Address blocked for {minutes} min (too many wrong passwords)"), |_| ());
            return retour("/admin/login", false, &format!("Too many wrong passwords: this address is blocked for {minutes} minutes."));
        }
        return retour("/admin/login", false, "Wrong password.");
    }
    a.reussi(&adresse);
    state.registre.modifier_par(Some(&adresse), "Signed in to the dashboard", |_| ());
    let mut res = redirection("/admin");
    let c = format!("{COOKIE}={}; Path=/; Max-Age={SESSION}; HttpOnly; Secure; SameSite=Strict", a.nouvelle_session());
    if let Ok(v) = HeaderValue::from_str(&c) {
        res.headers_mut().insert(header::SET_COOKIE, v);
    }
    res
}

pub async fn deconnexion(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes, post);
    state.registre.modifier_par(Some(&crate::presence::adresse(&entetes)), "Signed out", |_| ());
    let mut res = redirection("/admin/login");
    let c = format!("{COOKIE}=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Strict");
    if let Ok(v) = HeaderValue::from_str(&c) {
        res.headers_mut().insert(header::SET_COOKIE, v);
    }
    res
}

// ---------- Vue d'ensemble ----------

pub async fn accueil(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let base = state.registre.copie();
    let (launchers, en_partie) = state.presence.compte();
    let record = state.presence.record().0;
    let en_ligne = joueurs_en_ligne(&state, &base);
    let t = state.telemetrie.dossier();
    let telemetrie = tokio::task::spawn_blocking(move || crate::telemetrie::compter(&t, 30)).await.ok();
    let maintenant = registre::maintenant();
    let fiches = base.players.values();
    let depuis = |s: u64| fiches.clone().filter(|f| f.first_seen.is_some_and(|v| v + s > maintenant)).count();
    let actifs = base.players.values().filter(|f| f.last_seen.is_some_and(|v| v + 86_400 > maintenant)).count();
    let chiffres = vue::Chiffres {
        launchers,
        en_partie,
        record,
        identifies: en_ligne.len(),
        client: en_ligne.iter().filter(|l| l.launcher.is_none()).count(),
        joueurs: base.players.len(),
        nouveaux_24h: depuis(86_400),
        nouveaux_7j: depuis(7 * 86_400),
        actifs_24h: actifs,
        bannis: base.players.values().filter(|f| f.banned).count(),
        version: state.github.en_cache().and_then(|l| crate::github::latest(&l).map(|r| r.tag_name.clone())),
        dispo: state.status.dispo_globale(),
    };
    let journal: Vec<_> = base.log.iter().rev().take(8).cloned().collect();
    let historique = state.presence.historique(30);
    page(vue::accueil(&m.vue(), &chiffres, &en_ligne, &historique, telemetrie.as_ref(), &journal))
}

/// Les joueurs en ligne : en jeu avec Mistly Client d'abord, puis ceux dont seul le launcher est ouvert.
fn joueurs_en_ligne(state: &AppState, base: &registre::Base) -> Vec<vue::Ligne> {
    let nom = |u: &str| base.players.get(u).and_then(|f| f.name.clone());
    let note = |u: &str| base.players.get(u).is_some_and(|f| !f.note.is_empty());
    let en_jeu = state.client.liste_en_ligne().into_iter().map(|j| vue::Ligne {
        nom: nom(&j.uuid),
        note: note(&j.uuid),
        uuid: j.uuid,
        cosmetique: j.cosmetique,
        chapeau: j.chapeau,
        depuis: j.depuis,
        launcher: None,
    });
    let launcher = state.client.liste_launchers().into_iter().map(|j| vue::Ligne {
        nom: nom(&j.uuid),
        note: note(&j.uuid),
        uuid: j.uuid,
        cosmetique: "",
        chapeau: "",
        depuis: j.depuis,
        launcher: Some(j.page),
    });
    en_jeu.chain(launcher).collect()
}

/// `GET /admin/online.json` : chiffres en direct pour la vue d'ensemble.
pub async fn en_ligne_json(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes);
    let (launchers, en_partie) = state.presence.compte();
    let base = state.registre.copie();
    let joueurs: Vec<_> = joueurs_en_ligne(&state, &base)
        .into_iter()
        .map(|l| serde_json::json!({ "uuid": l.uuid, "name": l.nom, "cosmetic": l.cosmetique, "hat": l.chapeau, "since": l.depuis, "launcher": l.launcher }))
        .collect();
    let mut res = axum::Json(serde_json::json!({ "launchers": launchers, "playing": en_partie, "players": joueurs })).into_response();
    entetes_prives(res.headers_mut());
    res
}

// ---------- Joueurs ----------

#[derive(Deserialize, Default)]
pub struct Recherche {
    q: Option<String>,
    filter: Option<String>,
    page: Option<usize>,
    ok: Option<String>,
    err: Option<String>,
}

pub async fn joueurs(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(r): Query<Recherche>) -> Response {
    garde!(state, entetes);
    let base = state.registre.copie();
    // en ligne : en jeu avec Mistly Client, ou seulement le launcher ouvert
    let en_ligne: std::collections::HashSet<String> =
        state.client.liste_en_ligne().into_iter().map(|j| j.uuid).chain(state.client.liste_launchers().into_iter().map(|j| j.uuid)).collect();
    let q = r.q.as_deref().unwrap_or("").trim().to_ascii_lowercase();
    let q_uuid: String = q.chars().filter(|c| *c != '-').collect();
    let filtre = r.filter.as_deref().unwrap_or("all");
    let mut liste: Vec<(&String, &registre::Fiche)> = base
        .players
        .iter()
        .filter(|(u, f)| {
            q.is_empty() || u.starts_with(&q_uuid) || f.name.as_deref().is_some_and(|n| n.to_ascii_lowercase().contains(&q))
        })
        .filter(|(u, f)| match filtre {
            "online" => en_ligne.contains(*u),
            "banned" => f.banned,
            "staff" => f.staff,
            "granted" => !f.granted.is_empty() || !f.revoked.is_empty(),
            "notes" => !f.note.is_empty(),
            "manual" => f.first_seen.is_none(),
            _ => true,
        })
        .collect();
    // en ligne d'abord, puis du plus récemment vu au plus ancien
    liste.sort_by_key(|(u, f)| (!en_ligne.contains(*u), std::cmp::Reverse(f.last_seen.unwrap_or(0))));
    let total = liste.len();
    let pages = total.div_ceil(PAR_PAGE).max(1);
    let p = r.page.unwrap_or(1).clamp(1, pages);
    let lignes: Vec<vue::Fiche> = liste
        .into_iter()
        .skip((p - 1) * PAR_PAGE)
        .take(PAR_PAGE)
        .map(|(u, f)| vue::Fiche { uuid: u.clone(), fiche: f.clone(), en_ligne: en_ligne.contains(u) })
        .collect();
    let flash = vue::Flash { ok: r.ok.as_deref(), err: r.err.as_deref() };
    page(vue::joueurs(&flash, r.q.as_deref().unwrap_or(""), filtre, &lignes, total, p, pages))
}

#[derive(Deserialize)]
pub struct Ajout {
    name: String,
}

/// Ajoute un joueur par son pseudo ou son UUID (pour lui donner un cosmétique avant qu'il ne joue).
pub async fn ajouter(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(a): Form<Ajout>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let saisie = a.name.trim();
    let (uuid, nom) = if let Some(uuid) = uuid_normalise(saisie) {
        (uuid, None)
    } else if crate::views::shop::valid_username(saisie) {
        match state.skins.lookup(state.github.http(), saisie, false, None).await {
            crate::skins::Lookup::Found(p) => match p.uuid.as_deref().and_then(uuid_normalise) {
                Some(u) => (u, Some(p.name.clone())),
                None => return retour("/admin/players", false, "Mojang isn't answering, try again in a moment."),
            },
            crate::skins::Lookup::NotFound => return retour("/admin/players", false, &format!("No Minecraft account is called {saisie}.")),
            crate::skins::Lookup::Unavailable | crate::skins::Lookup::Limited => return retour("/admin/players", false, "Mojang isn't answering, try again in a moment."),
        }
    } else {
        return retour("/admin/players", false, "Enter a Minecraft username or a UUID.");
    };
    let affiche = format!("{} ({})", nom.as_deref().unwrap_or("?"), avec_tirets(&uuid));
    state.registre.modifier_par(Some(&ip), &format!("Player added: {affiche}"), |b| {
        let f = b.players.entry(uuid.clone()).or_default();
        if f.name.is_none() {
            f.name = nom;
        }
    });
    retour(&format!("/admin/players/{uuid}"), true, "Player added.")
}

pub async fn fiche(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let Some(uuid) = uuid_normalise(&uuid) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(f) = state.registre.fiche(&uuid) else {
        return retour("/admin/players", false, "This player is not in the database.");
    };
    let en_ligne = state.client.liste_en_ligne().into_iter().find(|j| j.uuid == uuid);
    let early = state.registre.early_avant();
    let cosmetiques: Vec<vue::EtatCosmetique> = registre::CATALOGUE
        .iter()
        .map(|c| vue::EtatCosmetique {
            c,
            regle: state.registre.regle(c.id),
            donne: f.granted.contains(c.id),
            retire: f.revoked.contains(c.id),
            permis: state.registre.peut_porter(&uuid, c.id),
            porte: en_ligne.as_ref().is_some_and(|j| j.cosmetique == c.id || j.chapeau == c.id || j.extras.porte(c.id)),
        })
        .collect();
    let journal: Vec<_> = state
        .registre
        .copie()
        .log
        .into_iter()
        .rev()
        .filter(|e| e.text.contains(&avec_tirets(&uuid)))
        .take(20)
        .collect();
    page(vue::fiche(&m.vue(), &uuid, &f, en_ligne.as_ref(), &cosmetiques, early, &journal))
}

#[derive(Deserialize)]
pub struct Action {
    action: String,
    cosmetic: Option<String>,
    note: Option<String>,
}

pub async fn agir(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>, Form(a): Form<Action>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let Some(uuid) = uuid_normalise(&uuid) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(f) = state.registre.fiche(&uuid) else {
        return retour("/admin/players", false, "This player is not in the database.");
    };
    let chemin = format!("/admin/players/{uuid}");
    let qui = format!("{} ({})", f.name.as_deref().unwrap_or("?"), avec_tirets(&uuid));
    let r = &state.registre;
    let cosmetique = a.cosmetic.as_deref().and_then(registre::cosmetique);
    let message = match (a.action.as_str(), cosmetique) {
        ("grant" | "revoke" | "default", Some(c)) => {
            let verbe = match a.action.as_str() {
                "grant" => "Given",
                "revoke" => "Taken",
                _ => "Reset to default",
            };
            r.modifier_par(Some(&ip), &format!("{verbe} to {qui}: {}", c.nom), |b| {
                if let Some(f) = b.players.get_mut(&uuid) {
                    f.granted.remove(c.id);
                    f.revoked.remove(c.id);
                    match a.action.as_str() {
                        "grant" => f.granted.insert(c.id.to_string()),
                        "revoke" => f.revoked.insert(c.id.to_string()),
                        _ => false,
                    };
                }
            });
            state.client.reverifier(r, &uuid);
            format!("{verbe}: {}.", c.nom)
        }
        ("ban", _) => {
            r.modifier_par(Some(&ip), &format!("Banned: {qui}"), |b| b.players.get_mut(&uuid).map(|f| f.banned = true));
            state.client.expulser(&uuid);
            "Player banned from the Mistly network.".into()
        }
        ("unban", _) => {
            r.modifier_par(Some(&ip), &format!("Unbanned: {qui}"), |b| b.players.get_mut(&uuid).map(|f| f.banned = false));
            "Ban lifted.".into()
        }
        ("kick", _) => {
            r.modifier_par(Some(&ip), &format!("Kicked: {qui}"), |_| ());
            state.client.expulser(&uuid);
            "Player disconnected from the Mistly network (their game reconnects by itself).".into()
        }
        ("staff", _) => {
            r.modifier_par(Some(&ip), &format!("Staff badge given: {qui}"), |b| b.players.get_mut(&uuid).map(|f| f.staff = true));
            "Staff badge given: the launcher shows a blue check next to this player.".into()
        }
        ("unstaff", _) => {
            r.modifier_par(Some(&ip), &format!("Staff badge removed: {qui}"), |b| b.players.get_mut(&uuid).map(|f| f.staff = false));
            "Staff badge removed.".into()
        }
        ("note", _) => {
            let note: String = a.note.unwrap_or_default().trim().chars().take(registre::MAX_NOTE).collect();
            r.modifier_par(Some(&ip), &format!("Note changed: {qui}"), |b| b.players.get_mut(&uuid).map(|f| f.note = note));
            "Note saved.".into()
        }
        ("forget", _) => {
            r.modifier_par(Some(&ip), &format!("Record deleted: {qui}"), |b| b.players.remove(&uuid));
            state.succes.oublier(&uuid);
            state.client.expulser(&uuid);
            return retour("/admin/players", true, "Record deleted.");
        }
        _ => return retour(&chemin, false, "Unknown action."),
    };
    retour(&chemin, true, &message)
}

// ---------- Cosmétiques ----------

pub async fn cosmetiques(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let base = state.registre.copie();
    let en_ligne = state.client.liste_en_ligne();
    let lignes: Vec<vue::RegleCosmetique> = registre::CATALOGUE
        .iter()
        .map(|c| vue::RegleCosmetique {
            c,
            regle: state.registre.regle(c.id),
            donnes: base.players.values().filter(|f| f.granted.contains(c.id)).count(),
            retires: base.players.values().filter(|f| f.revoked.contains(c.id)).count(),
            portes: en_ligne.iter().filter(|j| j.cosmetique == c.id || j.chapeau == c.id || j.extras.porte(c.id)).count(),
        })
        .collect();
    let early = vue::Early {
        date: base.early_before.clone().or_else(|| std::env::var("EARLY_BEFORE").ok().filter(|d| registre::date_unix(d).is_some())),
        depuis_la_base: state.registre.early_dans_la_base(),
        eligibles: state.registre.early_avant().map(|l| base.players.values().filter(|f| f.first_seen.is_some_and(|v| v < l)).count()),
    };
    page(vue::cosmetiques(&m.vue(), &lignes, &early))
}

#[derive(Deserialize)]
pub struct ChangementRegle {
    cosmetic: Option<String>,
    rule: Option<String>,
    early_before: Option<String>,
}

pub async fn changer_regle(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(c): Form<ChangementRegle>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    if let Some(date) = c.early_before {
        let date = date.trim().to_string();
        if date.is_empty() {
            state.registre.modifier_par(Some(&ip), "Early players date: the EARLY_BEFORE one", |b| b.early_before = None);
            return retour("/admin/cosmetics", true, "The date is back to the EARLY_BEFORE one.");
        }
        if registre::date_unix(&date).is_none() {
            return retour("/admin/cosmetics", false, "Invalid date (YYYY-MM-DD).");
        }
        state.registre.modifier_par(Some(&ip), &format!("Early players date: {date}"), |b| b.early_before = Some(date));
        return retour("/admin/cosmetics", true, "Early players date saved.");
    }
    let (Some(cos), Some(regle)) = (c.cosmetic.as_deref().and_then(registre::cosmetique), c.rule.as_deref().and_then(Regle::depuis)) else {
        return retour("/admin/cosmetics", false, "Invalid choice.");
    };
    state.registre.modifier_par(Some(&ip), &format!("{} : {}", cos.nom, regle.libelle()), |b| {
        if regle == cos.regle_par_defaut {
            b.cosmetics.remove(cos.id);
        } else {
            b.cosmetics.insert(cos.id.to_string(), regle);
        }
    });
    for j in state.client.liste_en_ligne() {
        state.client.reverifier(&state.registre, &j.uuid);
    }
    retour("/admin/cosmetics", true, &format!("{} : {}.", cos.nom, regle.libelle()))
}

// ---------- Boutique ----------

pub async fn boutique(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    page(vue::boutique(&m.vue(), &crate::views::shop::pour_admin()))
}

/// Enregistre les réglages de toute la boutique (`<article>.prix`, `.statut`, `.nouveau`…).
pub async fn enregistrer_boutique(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(champs): Form<Vec<(String, String)>>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    use crate::boutique::{Reglage, Statut};
    let mut reglages: std::collections::BTreeMap<String, Reglage> = std::collections::BTreeMap::new();
    for l in crate::views::shop::pour_admin() {
        reglages.insert(l.cle.to_string(), Reglage::default());
    }
    for (cle, valeur) in champs {
        let Some((article, champ)) = cle.split_once('.') else { continue };
        let Some(r) = reglages.get_mut(article) else { continue };
        match champ {
            "prix" => match crate::boutique::lire_prix(&valeur) {
                Ok(p) => r.prix = p,
                Err(()) => return retour("/admin/shop", false, &format!("Invalid price for {article}: {valeur}")),
            },
            "statut" => r.statut = Statut::depuis(&valeur),
            "nouveau" => r.nouveau = true,
            "populaire" => r.populaire = true,
            "cache" => r.cache = true,
            _ => {}
        }
    }
    if let Err(e) = crate::boutique::remplacer(reglages) {
        return retour("/admin/shop", false, &format!("Could not save the shop: {e}"));
    }
    state.registre.modifier_par(Some(&ip), "Shop settings saved", |_| ());
    retour("/admin/shop", true, "Shop saved.")
}

// ---------- Docs de l'équipe ----------

pub async fn docs(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes);
    let dossier = std::env::var("MISTY_CACHE_DIR").ok().filter(|d| !d.is_empty());
    let taille = |nom: &str| -> Option<u64> {
        let p = std::path::Path::new(dossier.as_deref()?).join(nom);
        let m = std::fs::metadata(&p).ok()?;
        if m.is_dir() {
            Some(std::fs::read_dir(&p).ok()?.flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum())
        } else {
            Some(m.len())
        }
    };
    let fichiers = [
        ("joueurs.json", "Player records, cosmetic rules, early date and this log"),
        ("boutique.json", "Shop settings (prices, status, hidden items)"),
        ("telemetry", "Telemetry events and log reports (90 days)"),
        ("misty-site-releases.json", "Launcher releases cached from GitHub"),
        ("misty-site-client-releases.json", "Mistly Client releases cached from GitHub"),
        ("misty-site-downloads", "Copy of the latest launcher files (served by /download)"),
        ("misty-site-client-downloads", "Copy of the latest Mistly Client jars (the launcher downloads them here)"),
    ]
    .into_iter()
    .map(|(n, r)| (n, r, taille(n)))
    .collect();
    let tele = state.telemetrie.dossier();
    let jours = std::fs::read_dir(&tele).map(|l| l.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("events-")).count()).unwrap_or(0);
    let rapports = std::fs::read_dir(tele.join("reports")).map(|l| l.flatten().count()).unwrap_or(0);
    let lignes = state.status.lignes();
    let en_ligne = lignes.iter().filter(|l| l.actuel.map(|m| m.etat) == Some(crate::status::Etat::EnLigne)).count();
    let (launchers, en_partie) = state.presence.compte();
    let regle = |k: &str| std::env::var(k).ok().is_some_and(|v| !v.trim().is_empty());
    let reglages = vec![
        ("ADMIN_PASSWORD", regle("ADMIN_PASSWORD"), "Opens this dashboard (12 characters or more)"),
        ("MISTY_CACHE_DIR", regle("MISTY_CACHE_DIR"), "Data folder (/app/data in Docker)"),
        ("SITE_URL", regle("SITE_URL"), "Public address (default https://mistly.cc)"),
        ("GITHUB_TOKEN", regle("GITHUB_TOKEN"), "GitHub API: releases, deployments, contributor stats"),
        ("GITHUB_APP_ID", regle("GITHUB_APP_ID") && regle("GITHUB_APP_PRIVATE_KEY"), "Mistly Bot (GitHub App) opens bug report issues, with GITHUB_APP_PRIVATE_KEY"),
        ("TELEMETRY_TOKEN", regle("TELEMETRY_TOKEN"), "Reads /api/telemetry/summary and reports"),
        ("MISTID_PUBLIC_KEY", regle("MISTID_PUBLIC_KEY"), "Mistly ID public key: offline accounts linked to a Mist ID get the Mistly network"),
        ("DISCORD_WEBHOOK", regle("DISCORD_WEBHOOK"), "Team channel: log reports and daily summary"),
        ("DISCORD_BUGS_WEBHOOK", regle("DISCORD_BUGS_WEBHOOK"), "Public channel: each new bug from the bug tracker"),
        ("EARLY_BEFORE", regle("EARLY_BEFORE"), "Default early players date (the dashboard's wins)"),
        ("STATUS_URL", regle("STATUS_URL"), "Status page (https://status.mistly.cc by default, empty keeps /status here)"),
        ("SHOP_URL", regle("SHOP_URL"), "Sends /shop to shop.mistly.cc"),
        ("DOCS_URL", regle("DOCS_URL"), "Sends /docs to docs.mistly.cc"),
        ("DONATE_URL", regle("DONATE_URL"), "Donate button (Buy Me a Coffee by default, empty hides it)"),
        ("INDEXNOW_KEY", regle("INDEXNOW_KEY"), "Announces new pages to Bing and Yandex"),
        ("GOOGLE_SITE_VERIFICATION", regle("GOOGLE_SITE_VERIFICATION"), "Google Search Console"),
    ];
    let d = vue::Diag {
        launchers,
        en_partie,
        client: state.client.liste_en_ligne().len(),
        fiches: state.registre.copie().players.len(),
        dossier,
        fichiers,
        github: vec![
            ("Launcher releases", state.github.repo().to_string(), state.github.sante()),
            ("Mistly Client releases", state.client_releases.repo().to_string(), state.client_releases.sante()),
            ("Installer releases", state.installer_releases.repo().to_string(), state.installer_releases.sante()),
        ],
        deploiements: state
            .deploiements
            .liste()
            .into_iter()
            .map(|(p, repo, e)| {
                let nom = match p {
                    crate::deploiements::Projet::Launcher => "Launcher",
                    crate::deploiements::Projet::Client => "Mistly Client",
                    crate::deploiements::Projet::Site => "Website",
                };
                (nom, repo, e.map(|l| l.len()))
            })
            .collect(),
        contributeurs: crate::contributeurs::de("Claude").is_some(),
        services: (en_ligne, lignes.len()),
        age_statut: state.status.age(),
        dispo: state.status.dispo_globale(),
        telemetrie: (jours, rapports, regle("TELEMETRY_TOKEN")),
        reglages,
    };
    page(vue::docs(&d))
}

// ---------- To-do ----------

pub async fn todo(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    page(vue::todo(&m.vue(), &crate::todo::liste()))
}

#[derive(Deserialize)]
pub struct ChangementTodo {
    action: String,
    id: Option<u64>,
    projet: Option<String>,
    texte: Option<String>,
}

/// Ajoute, termine, rouvre ou supprime une tâche (et le note au journal, avec l'adresse).
pub async fn changer_todo(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(c): Form<ChangementTodo>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let (journal, message) = match c.action.as_str() {
        "add" => {
            let Some(p) = c.projet.as_deref().and_then(crate::todo::Projet::depuis) else {
                return retour("/admin/todo", false, "Unknown project.");
            };
            match crate::todo::ajouter(p, c.texte.as_deref().unwrap_or("")) {
                Some(t) => (format!("To-do added ({}): {t}", p.nom()), "Task added."),
                None => return retour("/admin/todo", false, "Write the task first."),
            }
        }
        "done" | "undo" | "delete" => {
            let id = c.id.unwrap_or(0);
            let r = if c.action == "delete" { crate::todo::supprimer(id) } else { crate::todo::marquer(id, c.action == "done") };
            let Some(t) = r else { return retour("/admin/todo", false, "This task no longer exists.") };
            match c.action.as_str() {
                "done" => (format!("To-do done: {t}"), "Task done."),
                "undo" => (format!("To-do reopened: {t}"), "Task reopened."),
                _ => (format!("To-do deleted: {t}"), "Task deleted."),
            }
        }
        _ => return retour("/admin/todo", false, "Unknown action."),
    };
    state.registre.modifier_par(Some(&ip), &journal, |_| ());
    retour("/admin/todo", true, message)
}

// ---------- Avis ----------

pub async fn avis(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let avis = crate::avis::liste();
    let noms: Vec<Option<String>> = avis.iter().map(|a| a.uuid.as_ref().and_then(|u| state.registre.fiche(u)).and_then(|f| f.name)).collect();
    page(vue::avis(&m.vue(), &avis, &noms))
}

#[derive(Deserialize)]
pub struct SuppressionAvis {
    id: u64,
}

/// Supprime un avis (et le note au journal, avec l'adresse).
pub async fn supprimer_avis(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(s): Form<SuppressionAvis>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let Some(note) = crate::avis::supprimer(s.id) else { return retour("/admin/reviews", false, "This review no longer exists.") };
    state.registre.modifier_par(Some(&ip), &format!("Review #{} ({note}★) deleted", s.id), |_| ());
    retour("/admin/reviews", true, "Review deleted.")
}

// ---------- Bug tracker ----------

#[derive(Deserialize, Default)]
pub struct FiltreBugs {
    status: Option<String>,
    ok: Option<String>,
    err: Option<String>,
}

pub async fn bugs(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(q): Query<FiltreBugs>) -> Response {
    garde!(state, entetes);
    let statut = q.status.as_deref().and_then(crate::bugs::Statut::depuis);
    let liste = state.bugs.liste(true, statut, None);
    let flash = vue::Flash { ok: q.ok.as_deref(), err: q.err.as_deref() };
    page(vue::bugs(&flash, &liste, statut, &state.bugs.bannis(), state.bugs.actif()))
}

pub async fn bug(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(id): Path<u64>, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let Some(b) = state.bugs.bug(id) else { return retour("/admin/bugs", false, "This bug no longer exists.") };
    let banni = state.bugs.banni(&b.auteur.id).is_some();
    page(vue::bug(&m.vue(), &b, banni))
}

#[derive(Deserialize)]
pub struct ActionBug {
    action: String,
    status: Option<String>,
    reply: Option<String>,
    reason: Option<String>,
    hide_all: Option<String>,
}

pub async fn agir_bug(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(id): Path<u64>, Form(a): Form<ActionBug>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let ici = format!("/admin/bugs/{id}");
    let b = &state.bugs;
    let (journal, message, vers) = match a.action.as_str() {
        "save" => {
            let Some(statut) = a.status.as_deref().and_then(crate::bugs::Statut::depuis) else {
                return retour(&ici, false, "Unknown status.");
            };
            let reponse = crate::bugs::nettoyer(a.reply.as_deref().unwrap_or(""), crate::bugs::MAX_REPONSE, true);
            let Some(t) = b.changer(id, |bug| {
                bug.statut = statut;
                bug.reponse = Some(reponse).filter(|r| !r.is_empty());
            }) else {
                return retour("/admin/bugs", false, "This bug no longer exists.");
            };
            (format!("Bug #{id} ({t}): status {}", statut.nom().1), "Saved.", ici.clone())
        }
        "hide" | "show" => {
            let masquer = a.action == "hide";
            let Some(t) = b.changer(id, |bug| bug.masque = masquer) else {
                return retour("/admin/bugs", false, "This bug no longer exists.");
            };
            (format!("Bug #{id} ({t}) {}", if masquer { "hidden" } else { "shown again" }), if masquer { "Hidden from the site." } else { "Shown on the site." }, ici.clone())
        }
        "delete" => {
            let Some(t) = b.supprimer(id) else { return retour("/admin/bugs", false, "This bug no longer exists.") };
            (format!("Bug #{id} ({t}) deleted"), "Report deleted.", "/admin/bugs".to_string())
        }
        "ban" => {
            let Some(bug) = b.bug(id) else { return retour("/admin/bugs", false, "This bug no longer exists.") };
            let raison = a.reason.as_deref().unwrap_or("");
            let nom = b.bannir(&bug.auteur.id, raison, a.hide_all.is_some()).unwrap_or_default();
            (format!("Banned {nom} ({}) from the bug tracker: {raison}", bug.auteur.id), "Author banned.", ici.clone())
        }
        _ => return retour(&ici, false, "Unknown action."),
    };
    state.registre.modifier_par(Some(&ip), &journal, |_| ());
    retour(&vers, true, message)
}

#[derive(Deserialize)]
pub struct Debannir {
    discord: String,
}

pub async fn debannir_bug(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(d): Form<Debannir>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let Some(nom) = state.bugs.debannir(d.discord.trim()) else { return retour("/admin/bugs", false, "This account isn't banned.") };
    state.registre.modifier_par(Some(&ip), &format!("Unbanned {nom} ({}) from the bug tracker", d.discord.trim()), |_| ());
    retour("/admin/bugs", true, "Account unbanned.")
}

// ---------- Rapports de logs ----------

#[derive(Deserialize, Default)]
pub struct Code {
    code: Option<String>,
    /// crash ou manual
    reason: Option<String>,
    /// fixed, useless, ou open (pas encore trié)
    triage: Option<String>,
    /// cause reconnue (`tri::CAUSES`)
    cause: Option<String>,
    ok: Option<String>,
    err: Option<String>,
}

/// Filtres de la liste des rapports, et leur nombre de rapports chacun.
#[derive(Default)]
pub struct FiltresRapports {
    pub reason: Option<String>,
    pub triage: Option<String>,
    pub cause: Option<String>,
    /// (filtre, valeur) → nombre, sur les rapports lus
    pub comptes: std::collections::HashMap<(&'static str, String), usize>,
    pub total: usize,
}

impl FiltresRapports {
    /// L'adresse de la liste avec un filtre changé (None : retiré), les autres gardés.
    pub fn lien(&self, filtre: &str, valeur: Option<&str>) -> String {
        let mut p = Vec::new();
        for (nom, v) in [("reason", &self.reason), ("triage", &self.triage), ("cause", &self.cause)] {
            let v = if nom == filtre { valeur } else { v.as_deref() };
            if let Some(v) = v {
                p.push(format!("{nom}={}", encoder(v)));
            }
        }
        if p.is_empty() { "/admin/reports".to_string() } else { format!("/admin/reports?{}", p.join("&")) }
    }

    pub fn compte(&self, filtre: &'static str, valeur: &str) -> usize {
        self.comptes.get(&(filtre, valeur.to_string())).copied().unwrap_or(0)
    }
}

/// Code d'un rapport saisi (`abcd234` → `MR-ABCD234`), s'il est valide.
fn code_rapport(saisi: &str) -> Option<String> {
    let code = saisi.trim().to_ascii_uppercase();
    let code = if code.starts_with("MR-") { code } else { format!("MR-{code}") };
    crate::telemetrie::code_valide(&code).then_some(code)
}

#[derive(Deserialize)]
pub struct TriRapport {
    code: String,
    /// fixed, useless, ou vide pour retirer le tri
    triage: String,
}

/// `POST /admin/reports` : trie un rapport à la main (corrigé, inutile, ou plus trié).
pub async fn trier_rapport(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(t): Form<TriRapport>) -> Response {
    garde!(state, entetes, post);
    let Some(code) = code_rapport(&t.code) else { return retour("/admin/reports", false, "Invalid report code.") };
    let tri = crate::tri::nom_tri(&t.triage).map(|_| t.triage.clone());
    let chemin = state.telemetrie.dossier().join("reports").join(format!("{code}.json"));
    let Ok(o) = tokio::fs::read(&chemin).await else { return retour("/admin/reports", false, &format!("No report {code}.")) };
    let mut v: serde_json::Value = serde_json::from_slice(&o).unwrap_or_default();
    let Some(objet) = v.as_object_mut() else { return retour("/admin/reports", false, "Unreadable report.") };
    match &tri {
        Some(t) => objet.insert("triage".into(), serde_json::json!(t)),
        None => objet.remove("triage"),
    };
    // l'heure de modification du fichier sert à l'ordre de la liste : la garder
    let date = std::fs::metadata(&chemin).and_then(|m| m.modified()).ok();
    if tokio::fs::write(&chemin, v.to_string()).await.is_err() {
        return retour(&format!("/admin/reports?code={code}"), false, "Could not save the report.");
    }
    if let Some(d) = date {
        let _ = std::fs::File::options().write(true).open(&chemin).and_then(|f| f.set_modified(d));
    }
    let ip = crate::presence::adresse(&entetes);
    let nom = tri.as_deref().and_then(crate::tri::nom_tri).unwrap_or("not sorted");
    state.registre.modifier_par(Some(&ip), &format!("Report {code} marked {nom}"), |_| ());
    retour(&format!("/admin/reports?code={code}"), true, &format!("Marked {nom}."))
}

pub async fn rapports(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(q): Query<Code>) -> Response {
    garde!(state, entetes);
    let flash = vue::Flash { ok: q.ok.as_deref(), err: q.err.as_deref() };
    let dossier = state.telemetrie.dossier().join("reports");
    if let Some(saisi) = q.code.as_deref().filter(|c| !c.trim().is_empty()) {
        let Some(code) = code_rapport(saisi) else {
            return page(vue::rapports(&vue::Flash { ok: None, err: Some("Invalid code (MR- followed by 7 characters).") }, &[], None, &FiltresRapports::default()));
        };
        return match tokio::fs::read(dossier.join(format!("{code}.json"))).await {
            Ok(o) => {
                let mut v: serde_json::Value = serde_json::from_slice(&o).unwrap_or_default();
                // les anciens rapports aussi : chat et serveurs masqués à l'affichage
                if let Some(l) = v["log"].as_str().map(crate::telemetrie::masquer) {
                    v["log"] = serde_json::json!(l);
                }
                let (cause, detail) = crate::tri::cause(v["log"].as_str().unwrap_or(""));
                v["cause"] = serde_json::json!(cause);
                v["culprit"] = serde_json::json!(detail);
                page(vue::rapports(&flash, &[], Some(&v), &FiltresRapports::default()))
            }
            Err(_) => page(vue::rapports(&vue::Flash { ok: None, err: Some(&format!("No report {code}.")) }, &[], None, &FiltresRapports::default())),
        };
    }
    let mut filtres = FiltresRapports {
        reason: q.reason.filter(|r| matches!(r.as_str(), "crash" | "manual")),
        triage: q.triage.filter(|t| t == "open" || crate::tri::nom_tri(t).is_some()),
        cause: q.cause.filter(|c| crate::tri::CAUSES.iter().any(|x| x.0 == c)),
        ..Default::default()
    };
    let recents = tokio::task::spawn_blocking(move || {
        let mut fichiers: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(&dossier)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
            .collect();
        fichiers.sort_by_key(|f| std::cmp::Reverse(f.0));
        // les 90 derniers jours tiennent largement dans ces 600 rapports
        fichiers.truncate(600);
        let l: Vec<(std::time::SystemTime, serde_json::Value)> = fichiers
            .into_iter()
            .map(|(t, p)| (t, std::fs::read(p).ok().and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default()))
            .collect();
        l.into_iter()
            .map(|(_, mut v)| {
                // la liste n'a pas besoin du journal : sa dernière ligne utile et la cause reconnue
                let log = v["log"].as_str().unwrap_or("");
                let fin = log.lines().rev().find(|x| !x.trim().is_empty()).unwrap_or("").chars().take(160).collect::<String>();
                let (cause, detail) = crate::tri::cause(log);
                if let Some(o) = v.as_object_mut() {
                    o.remove("log");
                    o.insert("last".into(), fin.into());
                    o.insert("cause".into(), cause.into());
                    o.insert("culprit".into(), serde_json::json!(detail));
                }
                v
            })
            .collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default();
    // chaque filtre compte les rapports qui passent les deux autres
    let valeur = |r: &serde_json::Value, f: &str| -> String {
        match f {
            "reason" => r["reason"].as_str().unwrap_or("").to_string(),
            "triage" => r["triage"].as_str().unwrap_or("open").to_string(),
            _ => r["cause"].as_str().unwrap_or("other").to_string(),
        }
    };
    let choisi = |f: &str| match f {
        "reason" => filtres.reason.clone(),
        "triage" => filtres.triage.clone(),
        _ => filtres.cause.clone(),
    };
    let passe = |r: &serde_json::Value, sauf: &str| ["reason", "triage", "cause"].iter().filter(|f| **f != sauf).all(|f| choisi(f).is_none_or(|c| c == valeur(r, f)));
    let mut comptes = std::collections::HashMap::new();
    for r in &recents {
        for f in ["reason", "triage", "cause"] {
            if passe(r, f) {
                *comptes.entry((f, valeur(r, f))).or_insert(0) += 1;
                *comptes.entry((f, String::new())).or_insert(0) += 1;
            }
        }
    }
    let mut liste: Vec<serde_json::Value> = recents.iter().filter(|r| passe(r, "")).cloned().collect();
    filtres.total = liste.len();
    filtres.comptes = comptes;
    liste.truncate(150);
    page(vue::rapports(&flash, &liste, None, &filtres))
}

/// Une archive zip de tous les rapports : pour chacun, `MR-XXXXXXX.json` (le rapport entier) et
/// `MR-XXXXXXX.log` (son journal seul). Chat et serveurs masqués, comme à l'affichage.
pub fn zip_rapports(dossier: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Write;
    let mut fichiers: Vec<std::path::PathBuf> =
        std::fs::read_dir(dossier).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect();
    fichiers.sort();
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for p in fichiers {
        let Some(code) = p.file_stem().and_then(|n| n.to_str()).filter(|n| code_rapport(n).as_deref() == Some(*n)) else { continue };
        let Ok(o) = std::fs::read(&p) else { continue };
        let mut v: serde_json::Value = serde_json::from_slice(&o).unwrap_or_default();
        let log = v["log"].as_str().map(crate::telemetrie::masquer);
        if let Some(l) = &log {
            v["log"] = serde_json::json!(l);
        }
        zip.start_file(format!("{code}.json"), options).map_err(std::io::Error::other)?;
        zip.write_all(&serde_json::to_vec_pretty(&v).unwrap_or_default())?;
        if let Some(l) = log {
            zip.start_file(format!("{code}.log"), options).map_err(std::io::Error::other)?;
            zip.write_all(l.as_bytes())?;
        }
    }
    Ok(zip.finish().map_err(std::io::Error::other)?.into_inner())
}

/// `GET /admin/reports.zip` : télécharge tous les rapports d'un coup.
pub async fn rapports_zip(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes);
    let dossier = state.telemetrie.dossier().join("reports");
    let Ok(Ok(octets)) = tokio::task::spawn_blocking(move || zip_rapports(&dossier)).await else {
        return retour("/admin/reports", false, "Could not build the archive.");
    };
    let date = time::OffsetDateTime::now_utc().date();
    let mut res = ([(header::CONTENT_TYPE, "application/zip")], octets).into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"mistly-reports-{date}.zip\"")) {
        res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
    }
    entetes_prives(res.headers_mut());
    res
}

// ---------- Journal et base ----------

pub async fn journal(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes);
    let base = state.registre.copie();
    page(vue::journal(&base.log))
}

pub async fn base(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(m): Query<Message>) -> Response {
    garde!(state, entetes);
    let mut b = state.registre.copie();
    let lignes = b.log.len();
    // le journal ne s'édite pas : il reste en dehors de l'éditeur
    b.log.clear();
    let texte = serde_json::to_string_pretty(&b).unwrap_or_default();
    page(vue::base(&m.vue(), &texte, b.players.len(), lignes))
}

pub async fn base_json(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    garde!(state, entetes);
    let texte = serde_json::to_vec_pretty(&state.registre.copie()).unwrap_or_default();
    let date = time::OffsetDateTime::now_utc().date();
    let mut res = ([(header::CONTENT_TYPE, "application/json")], texte).into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"mistly-joueurs-{date}.json\"")) {
        res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
    }
    entetes_prives(res.headers_mut());
    res
}

#[derive(Deserialize)]
pub struct Edition {
    json: String,
}

pub async fn enregistrer_base(State(state): State<Arc<AppState>>, entetes: HeaderMap, Form(e): Form<Edition>) -> Response {
    garde!(state, entetes, post);
    let ip = crate::presence::adresse(&entetes);
    let nouvelle: registre::Base = match serde_json::from_str(&e.json) {
        Ok(b) => b,
        Err(err) => return retour("/admin/database", false, &format!("Invalid JSON: {err}")),
    };
    match state.registre.remplacer(nouvelle, Some(&ip)) {
        Ok(()) => {
            for j in state.client.liste_en_ligne() {
                if state.registre.banni(&j.uuid) {
                    state.client.expulser(&j.uuid);
                } else {
                    state.client.reverifier(&state.registre, &j.uuid);
                }
            }
            retour("/admin/database", true, "Database saved.")
        }
        Err(err) => retour("/admin/database", false, &err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_des_rapports() {
        let dossier = std::env::temp_dir().join(format!("mistly-rapports-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(dossier.join("MR-ABCD234.json"), br#"{"code":"MR-ABCD234","log":"ligne 1\nligne 2"}"#).unwrap();
        std::fs::write(dossier.join("pas-un-rapport.json"), b"{}").unwrap();
        let octets = zip_rapports(&dossier).unwrap();
        let _ = std::fs::remove_dir_all(&dossier);
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(octets)).unwrap();
        let mut noms: Vec<String> = archive.file_names().map(|n| n.unwrap().into_owned()).collect();
        noms.sort();
        assert_eq!(noms, ["MR-ABCD234.json", "MR-ABCD234.log"]);
        let mut log = String::new();
        std::io::Read::read_to_string(&mut archive.by_name("MR-ABCD234.log").unwrap(), &mut log).unwrap();
        assert!(log.contains("ligne 2"));
    }

    #[test]
    fn sessions_signees() {
        let a = Admin::avec(Some("un-mot-de-passe-long".into()));
        let s = a.nouvelle_session();
        assert!(a.session_valide(&s));
        // signature modifiée, date repoussée ou session d'un autre mot de passe : refusées
        let (fin, sig) = s.split_once('.').unwrap();
        let autre = if sig.ends_with('0') { '1' } else { '0' };
        assert!(!a.session_valide(&format!("{fin}.{}{autre}", &sig[..sig.len() - 1])));
        assert!(!a.session_valide(&format!("{}.{sig}", fin.parse::<u64>().unwrap() + 100)));
        assert!(!Admin::avec(Some("un-autre-mot-de-passe".into())).session_valide(&s));
        assert!(!a.session_valide("1.abc"));
        // expirée
        let vieille = format!("10.{}", a.signer("10"));
        assert!(!a.session_valide(&vieille));
    }

    #[test]
    fn mot_de_passe_et_essais() {
        let a = Admin::avec(Some("un-mot-de-passe-long".into()));
        assert!(a.mot_de_passe_juste("un-mot-de-passe-long"));
        assert!(!a.mot_de_passe_juste("un-mot-de-passe-lon"));
        assert!(!Admin::avec(None).mot_de_passe_juste(""));
        for _ in 0..MAX_ESSAIS - 1 {
            assert!(a.bloquee("1.2.3.4").is_none());
            assert!(a.rate("1.2.3.4").is_none());
        }
        // 5e mot de passe faux : 15 minutes, puis le double au blocage suivant
        assert_eq!(a.rate("1.2.3.4"), Some(BLOCAGE));
        assert!(a.bloquee("1.2.3.4").is_some());
        assert!(a.bloquee("5.6.7.8").is_none());
        for _ in 0..MAX_ESSAIS - 1 {
            a.rate("1.2.3.4");
        }
        assert_eq!(a.rate("1.2.3.4"), Some(BLOCAGE * 2));
        a.reussi("1.2.3.4");
        assert!(a.bloquee("1.2.3.4").is_none());
    }

    #[test]
    fn origine_et_cookie() {
        let mut h = HeaderMap::new();
        h.insert(header::HOST, "mistly.cc".parse().unwrap());
        assert!(meme_origine(&h));
        h.insert(header::ORIGIN, "https://mistly.cc".parse().unwrap());
        assert!(meme_origine(&h));
        h.insert(header::ORIGIN, "https://evil.example".parse().unwrap());
        assert!(!meme_origine(&h));
        h.insert(header::COOKIE, "lang=fr; mistly_admin=123.abc".parse().unwrap());
        assert_eq!(cookie(&h, COOKIE).as_deref(), Some("123.abc"));
        assert_eq!(cookie(&h, "absent"), None);
        assert_eq!(encoder("Cape donnée !"), "Cape%20donn%C3%A9e%20%21");
    }
}
