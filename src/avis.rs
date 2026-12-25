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
//! Avis des joueurs (fenêtre « What can we improve? » du launcher, après les patch notes) : une
//! note de 1 à 5 étoiles et un texte facultatif. L'équipe les lit dans le tableau de bord
//! (`/admin/reviews`).
//!
//! - `POST /api/feedback` `{ "rating": 1..5, "text": "…", "id": "<installation>", "version",
//!   "lang" }`, avec le jeton Mistly (`Authorization: Bearer …`) quand le joueur en a un.
//! - **Un avis par personne** : le compte Minecraft du jeton, sinon l'identifiant d'installation
//!   (aléatoire, le même que la télémétrie). Un nouvel avis remplace l'ancien.
//!
//! Gardés dans `avis.json` (dans `MISTY_CACHE_DIR`). Les textes sont nettoyés (caractères de
//! contrôle retirés, longueur bornée) et échappés à l'affichage (maud). Débit : 5 envois par heure
//! et par adresse.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, RwLock};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::registre::maintenant;

/// Longueur maximale du texte d'un avis.
pub const MAX_TEXTE: usize = 2_000;
/// Au-delà, les nouveaux avis sont refusés (protection du disque).
const MAX_AVIS: usize = 200_000;
/// Envois par adresse et par heure.
const MAX_PAR_HEURE: u32 = 5;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Avis {
    pub id: u64,
    /// Compte Minecraft (UUID sans tirets) prouvé par le jeton Mistly.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
    /// Identifiant d'installation du launcher.
    #[serde(default)]
    pub installation: String,
    pub note: u8,
    #[serde(default)]
    pub texte: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub langue: String,
    /// Secondes Unix
    pub date: u64,
    /// Nombre d'avis envoyés par cette personne (le dernier remplace les autres).
    #[serde(default = "un")]
    pub envois: u32,
}

fn un() -> u32 {
    1
}

fn fichier() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("avis.json"))
}

static AVIS: LazyLock<RwLock<Vec<Avis>>> = LazyLock::new(|| {
    let lus = fichier().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
    RwLock::new(lus)
});

static DEBIT: LazyLock<Mutex<HashMap<String, (Instant, u32)>>> = LazyLock::new(Default::default);

pub fn init() {
    LazyLock::force(&AVIS);
}

/// Tous les avis, les plus récents d'abord.
pub fn liste() -> Vec<Avis> {
    let mut l = AVIS.read().unwrap().clone();
    l.sort_by_key(|a| std::cmp::Reverse(a.date));
    l
}

fn ecrire(avis: &[Avis]) {
    let Some(f) = fichier() else { return };
    let Ok(texte) = serde_json::to_vec_pretty(avis) else { return };
    if let Some(d) = f.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = f.with_extension("tmp");
    if std::fs::write(&tmp, texte).and_then(|_| std::fs::rename(&tmp, &f)).is_err() {
        eprintln!("Avis : impossible d'écrire {}", f.display());
    }
}

/// Texte d'un joueur : sans caractères de contrôle (sauf retours à la ligne), borné.
fn nettoyer(texte: &str, max: usize) -> String {
    texte
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

/// Identifiant d'installation : lettres, chiffres et tirets seulement.
fn installation_valide(id: &str) -> bool {
    (8..=64).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Ajoute l'avis, ou remplace celui de la même personne (même compte, ou même installation).
/// Renvoie false si la base est pleine.
fn deposer(uuid: Option<String>, installation: String, note: u8, texte: String, version: String, langue: String) -> bool {
    let mut avis = AVIS.write().unwrap();
    // le même compte (sur n'importe quel PC), ou cette installation : un avis anonyme y est repris
    // par le compte qui s'y connecte, un envoi sans jeton remplace celui de l'installation
    let meme = |a: &Avis| match &uuid {
        Some(u) => a.uuid.as_ref() == Some(u) || (a.uuid.is_none() && a.installation == installation),
        None => a.installation == installation,
    };
    let precedents: Vec<Avis> = avis.iter().filter(|a| meme(a)).cloned().collect();
    if precedents.is_empty() && avis.len() >= MAX_AVIS {
        return false;
    }
    avis.retain(|a| !meme(a));
    let id = precedents.first().map(|a| a.id).unwrap_or_else(|| avis.iter().map(|a| a.id).max().unwrap_or(0) + 1);
    let envois = precedents.iter().map(|a| a.envois).sum::<u32>() + 1;
    let uuid = uuid.or_else(|| precedents.iter().find_map(|a| a.uuid.clone()));
    avis.push(Avis { id, uuid, installation, note, texte, version, langue, date: maintenant(), envois });
    ecrire(&avis);
    true
}

/// Supprime un avis (tableau de bord). Renvoie sa note.
pub fn supprimer(id: u64) -> Option<u8> {
    let mut avis = AVIS.write().unwrap();
    let i = avis.iter().position(|a| a.id == id)?;
    let a = avis.remove(i);
    ecrire(&avis);
    Some(a.note)
}

fn trop(adresse: &str) -> bool {
    let mut d = DEBIT.lock().unwrap();
    if d.len() > 50_000 {
        d.retain(|_, (t, _)| t.elapsed() < Duration::from_secs(3600));
    }
    let e = d.entry(adresse.to_string()).or_insert((Instant::now(), 0));
    if e.0.elapsed() >= Duration::from_secs(3600) {
        *e = (Instant::now(), 0);
    }
    e.1 += 1;
    e.1 > MAX_PAR_HEURE
}

fn mauvaise() -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad request" }))).into_response()
}

pub async fn envoyer(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    if trop(&crate::presence::adresse(&entetes)) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(note) = corps["rating"].as_u64().filter(|n| (1..=5).contains(n)) else { return mauvaise() };
    let installation = corps["id"].as_str().unwrap_or("").trim().to_string();
    if !installation_valide(&installation) {
        return mauvaise();
    }
    let uuid = state.client.compte_public(&entetes);
    let texte = nettoyer(corps["text"].as_str().unwrap_or(""), MAX_TEXTE);
    let version = nettoyer(corps["version"].as_str().unwrap_or(""), 40);
    let langue = nettoyer(corps["lang"].as_str().unwrap_or(""), 12);
    if !deposer(uuid, installation, note as u8, texte, version, langue) {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    Json(json!({ "ok": true })).into_response()
}

/// Un avis déjà donné par cette installation (ou ce Mist ID), ou par l'un de ces comptes Minecraft ?
fn deja_donne(installation: &str, uuids: &[String]) -> bool {
    AVIS.read().unwrap().iter().any(|a| a.installation == installation || a.uuid.as_ref().is_some_and(|u| uuids.contains(u)))
}

/// `GET /api/mistid/feedback` (jeton d'accès Mist ID) → `{ "done": true|false }` : ce Mist ID, ou l'un
/// de ses comptes Minecraft depuis le launcher, a-t-il déjà donné son avis ?
pub async fn donne_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    if !state.mistid.actif() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let jeton = entetes.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let Some(r) = jeton.and_then(|j| state.mistid.verifier(j, maintenant())) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let uuids: Vec<String> = ["mc", "premium"]
        .iter()
        .filter_map(|l| r[*l].as_array())
        .flatten()
        .filter_map(|m| crate::client::uuid_normalise(m["uuid"].as_str()?))
        .collect();
    let sub = r["sub"].as_str().unwrap_or("");
    Json(json!({ "done": deja_donne(&format!("mistid-{sub}"), &uuids) })).into_response()
}

/// `POST /api/mistid/feedback` (jeton d'accès Mist ID) : l'avis donné sur id.mistly.cc. Un avis par Mist ID, limité par compte (les envois viennent tous du serveur de
/// Mistly ID).
pub async fn envoyer_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    if !state.mistid.actif() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let jeton = entetes.get(axum::http::header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let Some(r) = jeton.and_then(|j| state.mistid.verifier(j, crate::registre::maintenant())) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let Some(sub) = r["sub"].as_str().filter(|s| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let installation = format!("mistid-{sub}");
    if trop(&installation) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(note) = corps["rating"].as_u64().filter(|n| (1..=5).contains(n)) else { return mauvaise() };
    let texte = nettoyer(corps["text"].as_str().unwrap_or(""), MAX_TEXTE);
    let langue = nettoyer(corps["lang"].as_str().unwrap_or(""), 12);
    if !deposer(None, installation, note as u8, texte, "Mist ID".into(), langue) {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    }
    Json(json!({ "ok": true })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_avis_par_personne() {
        AVIS.write().unwrap().clear();
        assert!(deposer(None, "inst-aaaa-1".into(), 3, "ok".into(), "0.5.3".into(), "fr".into()));
        assert!(deposer(None, "inst-aaaa-1".into(), 4, "mieux".into(), "0.5.3".into(), "fr".into()));
        assert_eq!(liste().len(), 1);
        assert_eq!(liste()[0].note, 4);
        assert_eq!(liste()[0].envois, 2);
        // le compte reprend l'avis anonyme de son installation
        assert!(deposer(Some("abc".into()), "inst-aaaa-1".into(), 5, "".into(), "".into(), "".into()));
        assert_eq!(liste().len(), 1);
        // même compte sur un autre PC : toujours un seul avis
        assert!(deposer(Some("abc".into()), "inst-bbbb-2".into(), 2, "".into(), "".into(), "".into()));
        assert_eq!(liste().len(), 1);
        assert_eq!(liste()[0].note, 2);
        // le même joueur, reconnu par son compte ou son installation
        assert!(deja_donne("mistid-x", &["abc".into()]) && deja_donne("inst-bbbb-2", &[]));
        assert!(!deja_donne("mistid-x", &["def".into()]));
        // autre personne
        assert!(deposer(None, "inst-cccc-3".into(), 1, "".into(), "".into(), "".into()));
        assert_eq!(liste().len(), 2);
        let id = liste()[0].id;
        assert!(supprimer(id).is_some());
        assert_eq!(liste().len(), 1);
    }

    #[test]
    fn nettoyage() {
        assert_eq!(nettoyer("  a\u{0}b\nc  ", 10), "ab\nc");
        assert!(installation_valide("1b4e28ba-2fa1-11d2-883f-0016d3cca427"));
        assert!(!installation_valide("x"));
        assert!(!installation_valide("abc def ghi"));
    }
}
