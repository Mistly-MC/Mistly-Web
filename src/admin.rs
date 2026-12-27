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
//! Les données du tableau de bord de l'équipe (`/api/staff/…`).
//!
//! Le tableau de bord lui-même (pages, connexion, sessions, scripts) n'est **pas** ici : il est
//! servi par Mistly ID (repo Mistly-MC/Mistly-ID, `src/panel/`) sur `a0.mistly.cc`. Le site n'a ni
//! mot de passe, ni session d'équipe, ni page d'administration : il répond seulement à Mistly ID,
//! en JSON (`{ "view": …, "data": … }`), et fait les changements demandés.
//!
//! Chaque requête porte `Authorization: Bearer <jeton>`, signé par la clé privée de Mistly ID
//! (Ed25519). Le site n'a que la clé publique (`MISTID_PUBLIC_KEY`) : il vérifie un ordre de
//! l'équipe sans jamais pouvoir en fabriquer un, et aucun secret n'est partagé. Le jeton :
//! - a sa propre audience (`mistly-staff`) : le jeton d'un joueur n'ouvre rien ici ;
//! - ne vaut que pour une requête exacte (méthode, chemin, empreinte du corps) ;
//! - vit au plus une minute et ne sert qu'une fois.
//!
//! Sans jeton valable, tout répond 404, comme si rien n'existait.

use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Form, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::AppState;
use crate::client::{avec_tirets, uuid_normalise};
use crate::registre::{self, Cosmetique, Regle};

/// Audience des jetons de l'équipe (celle des joueurs est `mistly`).
pub const AUDIENCE: &str = "mistly-staff";
/// Durée de vie maximale acceptée pour un jeton (secondes).
const DUREE_MAX: u64 = 60;
/// Le plus gros corps : la base entière, depuis son éditeur.
const MAX_CORPS: usize = 64 * 1024 * 1024;
/// Joueurs par page dans la liste.
pub const PAR_PAGE: usize = 50;

/// Les jetons déjà servis (`jti` → expiration) : chacun ne sert qu'une fois.
#[derive(Default)]
pub struct Admin {
    servis: Mutex<HashMap<String, u64>>,
}

/// L'adresse IP de l'équipier, signée par Mistly ID (pour le journal).
#[derive(Clone)]
pub struct Adresse(pub String);

impl Admin {
    pub fn new() -> Self {
        Self::default()
    }

    /// Vérifie les revendications d'un jeton (signature déjà vérifiée) pour cette requête. Rend
    /// l'adresse de l'équipier. Le corps se vérifie ensuite avec `bh`.
    fn accepter(&self, r: &serde_json::Value, methode: &str, chemin: &str, maintenant: u64) -> Option<Adresse> {
        let (exp, iat) = (r["exp"].as_u64()?, r["iat"].as_u64()?);
        if exp.saturating_sub(iat) > DUREE_MAX || r["htm"].as_str() != Some(methode) || r["htu"].as_str() != Some(chemin) {
            return None;
        }
        let jti = r["jti"].as_str().filter(|j| (16..=128).contains(&j.len()))?;
        let mut servis = self.servis.lock().unwrap();
        servis.retain(|_, fin| *fin > maintenant);
        if servis.insert(jti.to_string(), exp).is_some() {
            return None;
        }
        Some(Adresse(r["ip"].as_str().unwrap_or("?").chars().take(64).collect()))
    }
}

fn introuvable() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

/// Empreinte SHA-256 en hexadécimal.
fn empreinte(o: &[u8]) -> String {
    Sha256::digest(o).iter().map(|b| format!("{b:02x}")).collect()
}

/// Garde de toutes les routes `/api/staff/…` : le jeton signé par Mistly ID, pour cette requête.
pub async fn garde(State(state): State<Arc<AppState>>, req: Request, suite: Next) -> Response {
    let t = registre::maintenant();
    let revendications = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|j| state.mistid.verifier_pour(j, AUDIENCE, t));
    let Some(r) = revendications else { return introuvable() };
    let chemin = req.uri().path_and_query().map_or("/", |p| p.as_str()).to_string();
    let Some(adresse) = state.admin.accepter(&r, req.method().as_str(), &chemin, t) else { return introuvable() };
    // le corps n'est lu qu'une fois la signature vérifiée
    let (parties, corps) = req.into_parts();
    let Ok(octets) = axum::body::to_bytes(corps, MAX_CORPS).await else { return StatusCode::PAYLOAD_TOO_LARGE.into_response() };
    if r["bh"].as_str() != Some(empreinte(&octets).as_str()) {
        return introuvable();
    }
    let mut req = Request::from_parts(parties, axum::body::Body::from(octets));
    req.extensions_mut().insert(adresse);
    let mut res = suite.run(req).await;
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

/// Les routes de l'équipe, à fusionner dans celles du site.
pub fn routes(state: Arc<AppState>) -> axum::Router<Arc<AppState>> {
    use axum::routing::{get, post};
    axum::Router::new()
        .route("/api/staff", get(accueil))
        .route("/api/staff/online.json", get(en_ligne_json))
        .route("/api/staff/players", get(joueurs))
        .route("/api/staff/players/add", post(ajouter))
        .route("/api/staff/players/{uuid}", get(fiche).post(agir))
        .route("/api/staff/cosmetics", get(cosmetiques).post(changer_regle))
        .route("/api/staff/shop", get(boutique).post(enregistrer_boutique))
        .route("/api/staff/docs", get(docs))
        .route("/api/staff/todo", get(todo).post(changer_todo))
        .route("/api/staff/reviews", get(avis).post(supprimer_avis))
        .route("/api/staff/reports", get(rapports).post(trier_rapport))
        .route("/api/staff/reports.zip", get(rapports_zip))
        .route("/api/staff/bugs", get(bugs))
        .route("/api/staff/bugs/unban", post(debannir_bug))
        .route("/api/staff/bugs/{id}", get(bug).post(agir_bug))
        .route("/api/staff/log", get(journal).post(noter))
        .route("/api/staff/database", get(base).post(enregistrer_base))
        .route("/api/staff/database.json", get(base_json))
        // la limite est celle de `garde`, qui a déjà lu le corps
        .layer(axum::extract::DefaultBodyLimit::disable())
        .layer(axum::middleware::from_fn_with_state(state, garde))
}

/// Les données d'une page du tableau de bord.
fn page(vue: &str, donnees: serde_json::Value) -> Response {
    Json(json!({ "view": vue, "data": donnees })).into_response()
}

/// Retour à une page du tableau de bord (`/admin/…`) avec un message.
fn retour(chemin: &str, ok: bool, message: &str) -> Response {
    Json(json!({ "to": chemin, "ok": ok, "message": message })).into_response()
}

/// Un choix d'une liste (statut, règle, projet) : son code et son nom affiché.
fn choix(code: &str, nom: &str) -> serde_json::Value {
    json!({ "code": code, "nom": nom })
}

fn regles() -> Vec<serde_json::Value> {
    Regle::TOUTES.iter().map(|r| choix(r.code(), r.libelle())).collect()
}

/// Le catalogue des cosmétiques (identifiant et nom).
fn catalogue() -> Vec<serde_json::Value> {
    registre::CATALOGUE.iter().map(|c| choix(c.id, c.nom)).collect()
}

fn liste_choix(l: &[(&str, &str)]) -> Vec<serde_json::Value> {
    l.iter().map(|(c, n)| choix(c, n)).collect()
}

// ---------- Ce que lisent les pages (mêmes champs dans Mistly-ID, `src/panel/modeles.rs`) ----------

#[derive(Serialize)]
struct Chiffres {
    launchers: usize,
    en_partie: usize,
    record: usize,
    /// Joueurs identifiés (profil Mistly) : launcher ouvert ou en jeu avec Mistly Client
    identifies: usize,
    client: usize,
    joueurs: usize,
    nouveaux_24h: usize,
    nouveaux_7j: usize,
    actifs_24h: usize,
    bannis: usize,
    version: Option<String>,
}

/// Un joueur en ligne.
#[derive(Serialize)]
struct Ligne {
    uuid: String,
    nom: Option<String>,
    cosmetique: &'static str,
    chapeau: &'static str,
    depuis: u64,
    note: bool,
    /// Seulement le launcher ouvert (pas en jeu) : la page ouverte.
    launcher: Option<&'static str>,
}

#[derive(Serialize)]
struct LigneJoueur {
    uuid: String,
    fiche: registre::Fiche,
    en_ligne: bool,
}

#[derive(Serialize)]
struct EtatCosmetique {
    c: &'static Cosmetique,
    regle: Regle,
    donne: bool,
    retire: bool,
    permis: bool,
    porte: bool,
}

#[derive(Serialize)]
struct RegleCosmetique {
    c: &'static Cosmetique,
    regle: Regle,
    donnes: usize,
    retires: usize,
    portes: usize,
}

// ---------- Journal des connexions au tableau de bord ----------

#[derive(Deserialize)]
pub struct Note {
    text: String,
}

/// `POST /api/staff/log` : Mistly ID note une connexion, un mot de passe faux ou un blocage.
pub async fn noter(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(n): Form<Note>) -> Response {
    let texte: String = n.text.chars().filter(|c| !c.is_control()).take(200).collect();
    state.registre.modifier_par(Some(&ip), &texte, |_| ());
    StatusCode::NO_CONTENT.into_response()
}

// ---------- Vue d'ensemble ----------

pub async fn accueil(State(state): State<Arc<AppState>>) -> Response {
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
    let chiffres = Chiffres {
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
    };
    let journal: Vec<_> = base.log.iter().rev().take(8).cloned().collect();
    let historique = state.presence.historique(30);
    page("accueil", json!({ "chiffres": chiffres, "en_ligne": en_ligne, "historique": historique, "telemetrie": telemetrie, "journal": journal, "catalogue": catalogue() }))
}

/// Les joueurs en ligne : en jeu avec Mistly Client d'abord, puis ceux dont seul le launcher est ouvert.
fn joueurs_en_ligne(state: &AppState, base: &registre::Base) -> Vec<Ligne> {
    let nom = |u: &str| base.players.get(u).and_then(|f| f.name.clone());
    let note = |u: &str| base.players.get(u).is_some_and(|f| !f.note.is_empty());
    let en_jeu = state.client.liste_en_ligne().into_iter().map(|j| Ligne {
        nom: nom(&j.uuid),
        note: note(&j.uuid),
        uuid: j.uuid,
        cosmetique: j.cosmetique,
        chapeau: j.chapeau,
        depuis: j.depuis,
        launcher: None,
    });
    let launcher = state.client.liste_launchers().into_iter().map(|j| Ligne {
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
pub async fn en_ligne_json(State(state): State<Arc<AppState>>) -> Response {
    let (launchers, en_partie) = state.presence.compte();
    let base = state.registre.copie();
    let joueurs: Vec<_> = joueurs_en_ligne(&state, &base)
        .into_iter()
        .map(|l| serde_json::json!({ "uuid": l.uuid, "name": l.nom, "cosmetic": l.cosmetique, "hat": l.chapeau, "since": l.depuis, "launcher": l.launcher }))
        .collect();
    axum::Json(serde_json::json!({ "launchers": launchers, "playing": en_partie, "players": joueurs })).into_response()
}

// ---------- Joueurs ----------

#[derive(Deserialize, Default)]
pub struct Recherche {
    q: Option<String>,
    filter: Option<String>,
    page: Option<usize>,
    /// `cracked` ou `premium` : seulement ces comptes
    r#type: Option<String>,
    /// `grid` : une grille de têtes, au lieu de la liste
    view: Option<String>,
}

/// Ce compte (UUID) est-il parmi ceux demandés ?
fn compte_demande(comptes: &str, uuid: &str) -> bool {
    match comptes {
        "cracked" => crate::mistid::hors_ligne(uuid),
        "premium" => !crate::mistid::hors_ligne(uuid),
        _ => true,
    }
}

pub async fn joueurs(State(state): State<Arc<AppState>>, Query(r): Query<Recherche>) -> Response {
    let base = state.registre.copie();
    // en ligne : en jeu avec Mistly Client, ou seulement le launcher ouvert
    let en_ligne: std::collections::HashSet<String> =
        state.client.liste_en_ligne().into_iter().map(|j| j.uuid).chain(state.client.liste_launchers().into_iter().map(|j| j.uuid)).collect();
    let q = r.q.as_deref().unwrap_or("").trim().to_ascii_lowercase();
    let q_uuid: String = q.chars().filter(|c| *c != '-').collect();
    let filtre = r.filter.as_deref().unwrap_or("all");
    let comptes = r.r#type.as_deref().unwrap_or("all");
    let mut liste: Vec<(&String, &registre::Fiche)> = base
        .players
        .iter()
        .filter(|(u, _)| compte_demande(comptes, u))
        .filter(|(u, f)| {
            q.is_empty() || u.starts_with(&q_uuid) || f.name.as_deref().is_some_and(|n| n.to_ascii_lowercase().contains(&q))
        })
        .filter(|(u, f)| match filtre {
            "online" => en_ligne.contains(*u),
            "banned" => f.banned,
            "staff" => f.staff,
            "granted" => !f.granted.is_empty() || !f.revoked.is_empty(),
            "notes" => !f.note.is_empty(),
            // (une tenue sans date : choisie sur la page Mist ID, pas ajoutée à la main)
            "manual" => f.first_seen.is_none() && f.outfit.is_none(),
            _ => true,
        })
        .collect();
    // en ligne d'abord, puis du plus récemment vu au plus ancien
    liste.sort_by_key(|(u, f)| (!en_ligne.contains(*u), std::cmp::Reverse(f.last_seen.unwrap_or(0))));
    let total = liste.len();
    let pages = total.div_ceil(PAR_PAGE).max(1);
    let p = r.page.unwrap_or(1).clamp(1, pages);
    let lignes: Vec<LigneJoueur> = liste
        .into_iter()
        .skip((p - 1) * PAR_PAGE)
        .take(PAR_PAGE)
        .map(|(u, f)| LigneJoueur { uuid: u.clone(), fiche: f.clone(), en_ligne: en_ligne.contains(u) })
        .collect();
    page("joueurs", json!({ "q": r.q.as_deref().unwrap_or(""), "filtre": filtre, "lignes": lignes, "total": total, "page": p, "pages": pages, "catalogue": catalogue(), "comptes": comptes, "grille": r.view.as_deref() == Some("grid") }))
}

#[derive(Deserialize)]
pub struct Ajout {
    name: String,
}

/// Ajoute un joueur par son pseudo ou son UUID (pour lui donner un cosmétique avant qu'il ne joue).
pub async fn ajouter(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(a): Form<Ajout>) -> Response {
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

pub async fn fiche(State(state): State<Arc<AppState>>, Path(uuid): Path<String>) -> Response {
    let Some(uuid) = uuid_normalise(&uuid) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(f) = state.registre.fiche(&uuid) else {
        return retour("/admin/players", false, "This player is not in the database.");
    };
    let en_ligne = state.client.liste_en_ligne().into_iter().find(|j| j.uuid == uuid);
    let early = state.registre.early_avant();
    let cosmetiques: Vec<EtatCosmetique> = registre::CATALOGUE
        .iter()
        .map(|c| EtatCosmetique {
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
    page(
        "fiche",
        json!({
            "uuid": uuid, "fiche": f, "en_ligne": en_ligne.map(|j| j.depuis), "cosmetiques": cosmetiques, "early_avant": early,
            "journal": journal, "regles": regles(), "max_note": registre::MAX_NOTE,
        }),
    )
}

#[derive(Deserialize)]
pub struct Action {
    action: String,
    cosmetic: Option<String>,
    note: Option<String>,
}

pub async fn agir(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Path(uuid): Path<String>, Form(a): Form<Action>) -> Response {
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

pub async fn cosmetiques(State(state): State<Arc<AppState>>) -> Response {
    let base = state.registre.copie();
    let en_ligne = state.client.liste_en_ligne();
    let lignes: Vec<RegleCosmetique> = registre::CATALOGUE
        .iter()
        .map(|c| RegleCosmetique {
            c,
            regle: state.registre.regle(c.id),
            donnes: base.players.values().filter(|f| f.granted.contains(c.id)).count(),
            retires: base.players.values().filter(|f| f.revoked.contains(c.id)).count(),
            portes: en_ligne.iter().filter(|j| j.cosmetique == c.id || j.chapeau == c.id || j.extras.porte(c.id)).count(),
        })
        .collect();
    let early = json!({
        "date": base.early_before.clone().or_else(|| std::env::var("EARLY_BEFORE").ok().filter(|d| registre::date_unix(d).is_some())),
        "depuis_la_base": state.registre.early_dans_la_base(),
        "eligibles": state.registre.early_avant().map(|l| base.players.values().filter(|f| f.first_seen.is_some_and(|v| v < l)).count()),
    });
    page("cosmetiques", json!({ "lignes": lignes, "early": early, "regles": regles() }))
}

#[derive(Deserialize)]
pub struct ChangementRegle {
    cosmetic: Option<String>,
    rule: Option<String>,
    early_before: Option<String>,
}

pub async fn changer_regle(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(c): Form<ChangementRegle>) -> Response {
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

pub async fn boutique() -> Response {
    use crate::boutique as b;
    let lignes: Vec<_> = crate::views::shop::pour_admin()
        .into_iter()
        .map(|l| {
            let r = b::de(l.cle);
            json!({
                "cle": l.cle, "nom": l.nom, "categorie": l.categorie, "statut_defaut": l.statut_defaut,
                "prix": r.prix.map(|c| b::prix(c, ".").trim_end_matches(" €").to_string()).unwrap_or_default(),
                "statut": r.statut.map(b::Statut::code), "nouveau": r.nouveau, "populaire": r.populaire, "cache": r.cache,
            })
        })
        .collect();
    let statuts: Vec<_> = b::Statut::TOUS.iter().map(|s| choix(s.code(), s.libelle())).collect();
    page("boutique", json!({ "lignes": lignes, "statuts": statuts }))
}

/// Enregistre les réglages de toute la boutique (`<article>.prix`, `.statut`, `.nouveau`…).
pub async fn enregistrer_boutique(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(champs): Form<Vec<(String, String)>>) -> Response {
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

pub async fn docs(State(state): State<Arc<AppState>>) -> Response {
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
    let fichiers: Vec<(&str, &str, Option<u64>)> = [
        ("joueurs.json", "Player records, cosmetic rules, early date and this log"),
        ("boutique.json", "Shop settings (prices, status, hidden items)"),
        ("telemetry", "Telemetry events and log reports (90 days)"),
        ("misty-site-releases.json", "Launcher releases cached from GitHub"),
        ("misty-site-client-releases.json", "Mistly Client releases cached from GitHub"),
        ("misty-site-downloads", "Copy of the latest launcher files (served by /download)"),
        ("misty-site-client-downloads", "Copy of the latest Mistly Client jars (the launcher downloads them here)"),
        ("misty-site-installer-downloads", "Copy of the latest installers (served by /download)"),
    ]
    .into_iter()
    .map(|(n, r)| (n, r, taille(n)))
    .collect();
    let tele = state.telemetrie.dossier();
    let jours = std::fs::read_dir(&tele).map(|l| l.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("events-")).count()).unwrap_or(0);
    let rapports = std::fs::read_dir(tele.join("reports")).map(|l| l.flatten().count()).unwrap_or(0);
    let (launchers, en_partie) = state.presence.compte();
    let regle = |k: &str| std::env::var(k).ok().is_some_and(|v| !v.trim().is_empty());
    let reglages = vec![
        ("MISTY_CACHE_DIR", regle("MISTY_CACHE_DIR"), "Data folder (/app/data in Docker)"),
        ("SITE_URL", regle("SITE_URL"), "Public address (default https://mistly.cc)"),
        ("GITHUB_TOKEN", regle("GITHUB_TOKEN"), "GitHub API: releases, contributor stats"),
        ("GITHUB_APP_ID", regle("GITHUB_APP_ID") && regle("GITHUB_APP_PRIVATE_KEY"), "Mistly Bot (GitHub App) opens bug report issues, with GITHUB_APP_PRIVATE_KEY"),
        ("TELEMETRY_TOKEN", regle("TELEMETRY_TOKEN"), "Reads /api/telemetry/summary and reports"),
        ("MISTID_PUBLIC_KEY", regle("MISTID_PUBLIC_KEY"), "Mistly ID public key: checks this dashboard's requests, Mist ID sign-in and offline accounts"),
        ("TURNSTILE_SITE_KEY", regle("TURNSTILE_SITE_KEY") && regle("TURNSTILE_SECRET_KEY"), "Captcha on the bug report form, with TURNSTILE_SECRET_KEY"),
        ("DISCORD_WEBHOOK", regle("DISCORD_WEBHOOK"), "Team channel: log reports and daily summary"),
        ("DISCORD_BUGS_WEBHOOK", regle("DISCORD_BUGS_WEBHOOK"), "Public channel: each new bug from the bug tracker"),
        ("EARLY_BEFORE", regle("EARLY_BEFORE"), "Default early players date (the dashboard's wins)"),
        ("STATUS_URL", regle("STATUS_URL"), "Status page, where /status redirects (default https://status.mistly.cc)"),
        ("SHOP_URL", regle("SHOP_URL"), "Sends /shop to shop.mistly.cc"),
        ("DOCS_URL", regle("DOCS_URL"), "Sends /docs to docs.mistly.cc"),
        ("DONATE_URL", regle("DONATE_URL"), "Donate button (Buy Me a Coffee by default, empty hides it)"),
        ("INDEXNOW_KEY", regle("INDEXNOW_KEY"), "Announces new pages to Bing and Yandex"),
        ("GOOGLE_SITE_VERIFICATION", regle("GOOGLE_SITE_VERIFICATION"), "Google Search Console"),
    ];
    page("docs", json!({
        "launchers": launchers,
        "en_partie": en_partie,
        "client": state.client.liste_en_ligne().len(),
        "fiches": state.registre.copie().players.len(),
        "dossier": dossier,
        "fichiers": fichiers,
        "github": [
            ("Launcher releases", state.github.repo().to_string(), state.github.sante()),
            ("Mistly Client releases", state.client_releases.repo().to_string(), state.client_releases.sante()),
            ("Installer releases", state.installer_releases.repo().to_string(), state.installer_releases.sante()),
        ],
        "contributeurs": crate::contributeurs::de("Claude").is_some(),
        "telemetrie": (jours, rapports, regle("TELEMETRY_TOKEN")),
        "reglages": reglages,
    }))
}

// ---------- To-do ----------

pub async fn todo() -> Response {
    use crate::todo::{MAX_TEXTE, Projet, liste};
    let projets: Vec<_> = Projet::TOUS.iter().map(|p| choix(p.code(), p.nom())).collect();
    page("todo", json!({ "taches": liste(), "projets": projets, "max_texte": MAX_TEXTE }))
}

#[derive(Deserialize)]
pub struct ChangementTodo {
    action: String,
    id: Option<u64>,
    projet: Option<String>,
    texte: Option<String>,
}

/// Ajoute, termine, rouvre ou supprime une tâche (et le note au journal, avec l'adresse).
pub async fn changer_todo(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(c): Form<ChangementTodo>) -> Response {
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

pub async fn avis(State(state): State<Arc<AppState>>) -> Response {
    let avis = crate::avis::liste();
    let noms: Vec<Option<String>> = avis.iter().map(|a| a.uuid.as_ref().and_then(|u| state.registre.fiche(u)).and_then(|f| f.name)).collect();
    page("avis", json!({ "avis": avis, "noms": noms }))
}

#[derive(Deserialize)]
pub struct SuppressionAvis {
    id: u64,
}

/// Supprime un avis (et le note au journal, avec l'adresse).
pub async fn supprimer_avis(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(s): Form<SuppressionAvis>) -> Response {
    let Some(note) = crate::avis::supprimer(s.id) else { return retour("/admin/reviews", false, "This review no longer exists.") };
    state.registre.modifier_par(Some(&ip), &format!("Review #{} ({note}★) deleted", s.id), |_| ());
    retour("/admin/reviews", true, "Review deleted.")
}

// ---------- Bug tracker ----------

fn statuts_bugs() -> Vec<serde_json::Value> {
    crate::bugs::Statut::TOUS.iter().map(|s| choix(s.code(), s.nom().1)).collect()
}

fn categories_bugs() -> Vec<serde_json::Value> {
    crate::bugs::Categorie::TOUTES.iter().map(|c| choix(c.code(), c.nom().1)).collect()
}

#[derive(Deserialize, Default)]
pub struct FiltreBugs {
    status: Option<String>,
}

pub async fn bugs(State(state): State<Arc<AppState>>, Query(q): Query<FiltreBugs>) -> Response {
    let statut = q.status.as_deref().and_then(crate::bugs::Statut::depuis);
    let liste = state.bugs.liste(true, statut, None);
    page(
        "bugs",
        json!({
            "liste": liste, "statut": statut, "bannis": state.bugs.bannis(), "actif": state.bugs.actif(),
            "statuts": statuts_bugs(), "categories": categories_bugs(),
        }),
    )
}

pub async fn bug(State(state): State<Arc<AppState>>, Path(id): Path<u64>) -> Response {
    let Some(b) = state.bugs.bug(id) else { return retour("/admin/bugs", false, "This bug no longer exists.") };
    let banni = state.bugs.banni(&b.auteur.id).is_some();
    page("bug", json!({ "bug": b, "banni": banni, "statuts": statuts_bugs(), "categories": categories_bugs(), "max_reponse": crate::bugs::MAX_REPONSE }))
}

#[derive(Deserialize)]
pub struct ActionBug {
    action: String,
    status: Option<String>,
    reply: Option<String>,
    reason: Option<String>,
    hide_all: Option<String>,
}

pub async fn agir_bug(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Path(id): Path<u64>, Form(a): Form<ActionBug>) -> Response {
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

pub async fn debannir_bug(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(d): Form<Debannir>) -> Response {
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
}

/// Filtres de la liste des rapports, et leur nombre de rapports chacun.
#[derive(Default)]
struct FiltresRapports {
    reason: Option<String>,
    triage: Option<String>,
    cause: Option<String>,
    /// (filtre, valeur) → nombre, sur les rapports lus
    comptes: std::collections::HashMap<(&'static str, String), usize>,
    total: usize,
}

/// La liste des rapports, ou un seul (`detail`), avec les filtres et ce qu'ils comptent.
fn page_rapports(recents: &[serde_json::Value], detail: Option<&serde_json::Value>, f: &FiltresRapports) -> Response {
    let comptes: Vec<_> = f.comptes.iter().map(|((filtre, valeur), n)| json!([filtre, valeur, n])).collect();
    page(
        "rapports",
        json!({
            "recents": recents, "detail": detail,
            "filtres": { "reason": f.reason, "triage": f.triage, "cause": f.cause, "comptes": comptes, "total": f.total },
            "causes": liste_choix(&crate::tri::CAUSES), "tris": liste_choix(&crate::tri::TRIS),
        }),
    )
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
pub async fn trier_rapport(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(t): Form<TriRapport>) -> Response {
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
    let nom = tri.as_deref().and_then(crate::tri::nom_tri).unwrap_or("not sorted");
    state.registre.modifier_par(Some(&ip), &format!("Report {code} marked {nom}"), |_| ());
    retour(&format!("/admin/reports?code={code}"), true, &format!("Marked {nom}."))
}

pub async fn rapports(State(state): State<Arc<AppState>>, Query(q): Query<Code>) -> Response {
    let dossier = state.telemetrie.dossier().join("reports");
    if let Some(saisi) = q.code.as_deref().filter(|c| !c.trim().is_empty()) {
        let Some(code) = code_rapport(saisi) else {
            return retour("/admin/reports", false, "Invalid code (MR- followed by 7 characters).");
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
                page_rapports(&[], Some(&v), &FiltresRapports::default())
            }
            Err(_) => retour("/admin/reports", false, &format!("No report {code}.")),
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
    page_rapports(&liste, None, &filtres)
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
pub async fn rapports_zip(State(state): State<Arc<AppState>>) -> Response {
    let dossier = state.telemetrie.dossier().join("reports");
    let Ok(Ok(octets)) = tokio::task::spawn_blocking(move || zip_rapports(&dossier)).await else {
        return retour("/admin/reports", false, "Could not build the archive.");
    };
    let date = time::OffsetDateTime::now_utc().date();
    let mut res = ([(header::CONTENT_TYPE, "application/zip")], octets).into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"mistly-reports-{date}.zip\"")) {
        res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
    }
    res
}

// ---------- Journal et base ----------

pub async fn journal(State(state): State<Arc<AppState>>) -> Response {
    let base = state.registre.copie();
    page("journal", json!({ "log": base.log }))
}

pub async fn base(State(state): State<Arc<AppState>>) -> Response {
    let mut b = state.registre.copie();
    let lignes = b.log.len();
    // le journal ne s'édite pas : il reste en dehors de l'éditeur
    b.log.clear();
    let texte = serde_json::to_string_pretty(&b).unwrap_or_default();
    page("base", json!({ "json": texte, "joueurs": b.players.len(), "journal": lignes, "dossier": std::env::var("MISTY_CACHE_DIR").ok(), "catalogue": catalogue() }))
}

pub async fn base_json(State(state): State<Arc<AppState>>) -> Response {
    let texte = serde_json::to_vec_pretty(&state.registre.copie()).unwrap_or_default();
    let date = time::OffsetDateTime::now_utc().date();
    let mut res = ([(header::CONTENT_TYPE, "application/json")], texte).into_response();
    if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"mistly-joueurs-{date}.json\"")) {
        res.headers_mut().insert(header::CONTENT_DISPOSITION, v);
    }
    res
}

#[derive(Deserialize)]
pub struct Edition {
    json: String,
}

pub async fn enregistrer_base(State(state): State<Arc<AppState>>, Extension(Adresse(ip)): Extension<Adresse>, Form(e): Form<Edition>) -> Response {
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
    fn comptes_cracked_ou_premium() {
        let (cracke, premium) = ("b50ad385829d3141a2167e7d7539ba7f", "069a79f444e94726a5befca90e38aaf5");
        assert!(compte_demande("cracked", cracke) && !compte_demande("cracked", premium));
        assert!(compte_demande("premium", premium) && !compte_demande("premium", cracke));
        assert!(compte_demande("all", cracke) && compte_demande("all", premium));
    }

    fn revendications(jti: &str) -> serde_json::Value {
        json!({ "iat": 1_000, "exp": 1_030, "jti": jti, "htm": "POST", "htu": "/api/staff/todo", "ip": "1.2.3.4" })
    }

    #[test]
    fn jeton_pour_une_seule_requete() {
        let a = Admin::new();
        let r = revendications("un-identifiant-unique");
        // une autre méthode ou un autre chemin : refusé
        assert!(a.accepter(&r, "GET", "/api/staff/todo", 1_001).is_none());
        assert!(a.accepter(&r, "POST", "/api/staff/database", 1_001).is_none());
        assert_eq!(a.accepter(&r, "POST", "/api/staff/todo", 1_001).unwrap().0, "1.2.3.4");
        // rejoué : refusé
        assert!(a.accepter(&r, "POST", "/api/staff/todo", 1_002).is_none());
        // sans identifiant, ou qui vivrait trop longtemps : refusé
        assert!(a.accepter(&revendications("court"), "POST", "/api/staff/todo", 1_001).is_none());
        let mut long = revendications("un-autre-identifiant");
        long["exp"] = json!(5_000);
        assert!(a.accepter(&long, "POST", "/api/staff/todo", 1_001).is_none());
    }
}
