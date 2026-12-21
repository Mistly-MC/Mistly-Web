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
//! Succès (progrès Minecraft) obtenus par un joueur, partagés entre toutes ses versions.
//!
//! Mistly Client vérifie lui-même que le progrès est légitime (pas en créatif, pas de commande de
//! triche…) avant de l'envoyer ; ici on garde, pour chaque progrès, chaque version où il a été
//! obtenu : la première date et le lieu (« solo » ou le serveur).
//!
//! - `GET /api/client/achievements` (jeton) → `{ "achievements": { id: [{ "version", "date",
//!   "place" }] } }`
//! - `POST /api/client/achievements` (jeton) `{ "unlocked": [{ "id", "version", "place" }] }` :
//!   enregistre ceux qui manquent (la date est celle du site) et rend la liste complète.
//!
//! Tout est gardé dans `succes.json` (dans `MISTY_CACHE_DIR`).

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::AppState;
use crate::amis::compte;
use crate::registre::maintenant;

/// Succès différents par joueur (il y en a ~125 en vanilla : de la marge pour ceux de Mistly).
const MAX_SUCCES: usize = 1000;
/// Versions gardées pour un même succès.
const MAX_VERSIONS: usize = 64;
/// Succès envoyés en une requête.
pub const MAX_ENVOI: usize = 200;
/// Joueurs gardés au total (protection mémoire).
const MAX_JOUEURS: usize = 200_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Obtention {
    version: String,
    date: u64,
    lieu: String,
}

/// UUID (minuscules sans tirets) → id du succès → versions où il a été obtenu.
type Base = HashMap<String, HashMap<String, Vec<Obtention>>>;

pub struct Succes {
    base: Mutex<Base>,
    fichier: Option<PathBuf>,
}

/// `minecraft:story/mine_stone` : lettres minuscules, chiffres, `_ - . / :`.
fn id_valide(id: &str) -> bool {
    (3..=96).contains(&id.len()) && id.contains(':') && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-./:".contains(&b))
}

/// `1.20.6`, `26.3`, `1.21.11-rc1`…
fn version_valide(v: &str) -> bool {
    (1..=24).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// Le lieu, sans caractères de contrôle et coupé à 64 caractères.
fn lieu_propre(l: &str) -> String {
    let l: String = l.chars().filter(|c| !c.is_control()).take(64).collect();
    let l = l.trim();
    if l.is_empty() { "solo".to_string() } else { l.to_string() }
}

/// Serveurs dont les succès ne comptent pas (on peut s'y faire donner ce qu'on veut) : le domaine
/// et ses sous-domaines, avec ou sans port.
const SERVEURS_EXCLUS: &[&str] = &["hyping.fun"];

/// Ce lieu est-il un serveur exclu ?
fn lieu_exclu(lieu: &str) -> bool {
    let hote = lieu.rsplit_once(':').filter(|(_, port)| port.bytes().all(|b| b.is_ascii_digit())).map_or(lieu, |(h, _)| h);
    let hote = hote.trim_end_matches('.').to_ascii_lowercase();
    SERVEURS_EXCLUS.iter().any(|d| hote == *d || hote.ends_with(&format!(".{d}")))
}

impl Succes {
    pub fn new() -> Self {
        let fichier = (!cfg!(test)).then(|| std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("succes.json"))).flatten();
        let base = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
        Self { base: Mutex::new(base), fichier }
    }

    fn ecrire(&self, base: &Base) {
        let Some(f) = &self.fichier else { return };
        let Ok(texte) = serde_json::to_vec(base) else { return };
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let temporaire = f.with_extension("tmp");
        if std::fs::write(&temporaire, texte).is_ok() {
            let _ = std::fs::rename(&temporaire, f);
        }
    }

    /// Ajoute ce qui manque ; une version déjà connue pour ce succès garde sa première date.
    fn ajouter(&self, moi: &str, obtenus: &[(String, String, String)]) {
        let mut base = self.base.lock().unwrap();
        if !base.contains_key(moi) && base.len() >= MAX_JOUEURS {
            return;
        }
        let date = maintenant();
        let mien = base.entry(moi.to_string()).or_default();
        let mut change = false;
        for (id, version, lieu) in obtenus {
            if lieu_exclu(lieu) {
                continue;
            }
            if !mien.contains_key(id) && mien.len() >= MAX_SUCCES {
                continue;
            }
            let versions = mien.entry(id.clone()).or_default();
            if versions.len() < MAX_VERSIONS && !versions.iter().any(|o| o.version == *version) {
                versions.push(Obtention { version: version.clone(), date, lieu: lieu.clone() });
                change = true;
            }
        }
        if change {
            self.ecrire(&base);
        }
    }

    /// Efface tout ce qui est gardé pour ce joueur (fiche supprimée depuis le tableau de bord).
    pub fn oublier(&self, uuid: &str) {
        let mut base = self.base.lock().unwrap();
        if base.remove(uuid).is_some() {
            self.ecrire(&base);
        }
    }

    fn json(&self, moi: &str) -> Value {
        let base = self.base.lock().unwrap();
        let succes: serde_json::Map<String, Value> = base
            .get(moi)
            .map(|m| {
                // ceux d'un serveur exclu, gardés d'avant, ne se montrent pas
                m.iter()
                    .filter_map(|(id, v)| {
                        let v: Vec<Value> = v.iter().filter(|o| !lieu_exclu(&o.lieu)).map(|o| json!({ "version": o.version, "date": o.date, "place": o.lieu })).collect();
                        (!v.is_empty()).then(|| (id.clone(), json!(v)))
                    })
                    .collect()
            })
            .unwrap_or_default();
        json!({ "achievements": succes })
    }
}

/// Les succès valides du corps, ou `None` s'il est mal formé.
fn obtenus_du_corps(corps: &Value) -> Option<Vec<(String, String, String)>> {
    let liste = corps["unlocked"].as_array()?;
    if liste.len() > MAX_ENVOI {
        return None;
    }
    liste
        .iter()
        .map(|s| {
            let id = s["id"].as_str().filter(|i| id_valide(i))?;
            let version = s["version"].as_str().filter(|v| version_valide(v))?;
            Some((id.to_string(), version.to_string(), lieu_propre(s["place"].as_str().unwrap_or(""))))
        })
        .collect()
}

pub async fn liste(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    match compte(&state, &entetes) {
        Ok(moi) => Json(state.succes.json(&moi)).into_response(),
        Err(r) => r,
    }
}

pub async fn envoyer(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let moi = match compte(&state, &entetes) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let Some(obtenus) = obtenus_du_corps(&corps) else {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad request" }))).into_response();
    };
    state.succes.ajouter(&moi, &obtenus);
    Json(state.succes.json(&moi)).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALEX: &str = "ec561538f3fd461daff5086b22154bce";

    #[test]
    fn garde_chaque_version_une_fois() {
        let s = Succes::new();
        let pierre = |v: &str, l: &str| ("minecraft:story/mine_stone".to_string(), v.to_string(), l.to_string());
        s.ajouter(ALEX, &[pierre("1.20.6", "solo"), pierre("26.3", "Hypixel")]);
        s.ajouter(ALEX, &[pierre("1.20.6", "autre")]);
        let j = s.json(ALEX);
        let versions = j["achievements"]["minecraft:story/mine_stone"].as_array().unwrap();
        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0]["place"], "solo");
        assert_eq!(versions[1]["version"], "26.3");
        assert!(s.json("personne")["achievements"].as_object().unwrap().is_empty());
        s.oublier(ALEX);
        assert!(s.json(ALEX)["achievements"].as_object().unwrap().is_empty());
    }

    #[test]
    fn ignore_les_serveurs_exclus() {
        assert!(lieu_exclu("mc.hyping.fun"));
        assert!(lieu_exclu("MC.Hyping.Fun:25565"));
        assert!(lieu_exclu("hyping.fun"));
        assert!(!lieu_exclu("notahyping.fun"));
        assert!(!lieu_exclu("solo"));
        let s = Succes::new();
        s.ajouter(ALEX, &[("minecraft:story/mine_stone".into(), "1.21.11".into(), "mc.hyping.fun".into())]);
        assert!(s.json(ALEX)["achievements"].as_object().unwrap().is_empty());
    }

    #[test]
    fn refuse_un_corps_mal_forme() {
        assert!(obtenus_du_corps(&json!({ "unlocked": [{ "id": "minecraft:end/root", "version": "1.21" }] })).is_some());
        assert!(obtenus_du_corps(&json!({ "unlocked": [{ "id": "Pas Valide", "version": "1.21" }] })).is_none());
        assert!(obtenus_du_corps(&json!({ "unlocked": [{ "id": "minecraft:end/root", "version": "1 21 <b>" }] })).is_none());
        assert!(obtenus_du_corps(&json!({})).is_none());
        assert_eq!(lieu_propre("  "), "solo");
        assert_eq!(lieu_propre(&"x".repeat(100)).len(), 64);
    }
}
