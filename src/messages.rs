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
//! Messages privés entre amis Mistly (chat de la page Friends du launcher).
//!
//! Même jeton que les demandes d'ami (`/api/client/login` de Mistly Client) : personne n'écrit au
//! nom d'un autre. On n'écrit qu'à un ami confirmé des deux côtés (`amis.rs`).
//!
//! - `GET /api/client/messages/{uuid}?after=<id>` (jeton) → `{ "messages": [{ "id", "from",
//!   "text", "date" }] }` : la conversation avec cet ami (les 100 derniers, ou ceux après `after`).
//!   La lire la marque comme lue. `&receipts=0` : le joueur a coupé les confirmations de lecture,
//!   l'autre ne voit pas qu'il a lu (et lui ne voit pas celles de l'autre, comme sur les messageries).
//!   La réponse a `"seen"` : le dernier message que l'ami a lu (0 si inconnu ou caché).
//! - `POST /api/client/messages/{uuid}` (jeton) `{ "text": "…" }` → `{ "id", "date" }`.
//! - Les non-lus de chaque ami sont dans `GET /api/client/friends` (`"unread": { uuid: n }`).
//!
//! Gardés dans `messages.json` (MISTY_CACHE_DIR) : au plus 200 messages par conversation, oubliés
//! au bout de 30 jours, et effacés quand l'amitié est retirée.

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::AppState;
use crate::client::{avec_tirets, uuid_normalise};
use crate::registre::maintenant;

/// Longueur d'un message (caractères).
const MAX_TEXTE: usize = 500;
/// Messages gardés par conversation.
const MAX_PAR_CONVERSATION: usize = 200;
/// Messages rendus d'un coup.
const MAX_RENDUS: usize = 100;
/// Un message est oublié au bout de 30 jours.
const DUREE: u64 = 30 * 24 * 3600;
/// Anti-spam : au plus 20 messages par minute et par joueur.
const DEBIT: usize = 20;
const FENETRE: u64 = 60;
/// Protection mémoire : nombre de conversations.
const MAX_CONVERSATIONS: usize = 100_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Message {
    id: u64,
    de: String,
    texte: String,
    date: u64,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug)]
#[serde(default)]
struct Conversation {
    messages: Vec<Message>,
    /// dernier message lu par chacun des deux (UUID → id)
    lu: HashMap<String, u64>,
    /// pareil, mais montré à l'autre (seulement si ce joueur garde les confirmations de lecture)
    vu: HashMap<String, u64>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
struct Base {
    prochain: u64,
    /// clé « uuid1:uuid2 » (le plus petit d'abord)
    conversations: HashMap<String, Conversation>,
}

pub struct Messages {
    base: Mutex<Base>,
    /// envois récents par joueur (anti-spam), en mémoire seulement
    envois: Mutex<HashMap<String, Vec<u64>>>,
    fichier: Option<PathBuf>,
}

fn cle(a: &str, b: &str) -> String {
    if a <= b { format!("{a}:{b}") } else { format!("{b}:{a}") }
}

/// Texte d'un message : sans caractères de contrôle ni d'inversion de sens, retours à la ligne
/// gardés, 500 caractères au plus.
fn propre(texte: &str) -> String {
    crate::bugs::nettoyer(texte, MAX_TEXTE, true).trim().to_string()
}

/// Ce que `envoyer` a fait.
#[derive(Debug, PartialEq)]
enum Envoi {
    Ok(u64, u64),
    Vide,
    TropVite,
    Plein,
}

impl Messages {
    pub fn new() -> Self {
        let fichier = (!cfg!(test)).then(|| std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("messages.json"))).flatten();
        let base = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
        Self { base: Mutex::new(base), envois: Mutex::default(), fichier }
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

    fn nettoyer(base: &mut Base) {
        let limite = maintenant().saturating_sub(DUREE);
        base.conversations.retain(|_, c| {
            c.messages.retain(|m| m.date >= limite);
            !c.messages.is_empty()
        });
    }

    fn envoyer(&self, de: &str, a: &str, texte: &str) -> Envoi {
        let texte = propre(texte);
        if texte.is_empty() {
            return Envoi::Vide;
        }
        let t = maintenant();
        {
            let mut envois = self.envois.lock().unwrap();
            let liste = envois.entry(de.to_string()).or_default();
            liste.retain(|&d| t.saturating_sub(d) < FENETRE);
            if liste.len() >= DEBIT {
                return Envoi::TropVite;
            }
            liste.push(t);
        }
        let mut base = self.base.lock().unwrap();
        let k = cle(de, a);
        if !base.conversations.contains_key(&k) {
            Self::nettoyer(&mut base);
            if base.conversations.len() >= MAX_CONVERSATIONS {
                return Envoi::Plein;
            }
        }
        base.prochain += 1;
        let id = base.prochain;
        let c = base.conversations.entry(k).or_default();
        c.messages.push(Message { id, de: de.to_string(), texte, date: t });
        let trop = c.messages.len().saturating_sub(MAX_PAR_CONVERSATION);
        c.messages.drain(..trop);
        // on a lu ce qu'on vient d'écrire
        c.lu.insert(de.to_string(), id);
        self.ecrire(&base);
        Envoi::Ok(id, t)
    }

    /// La conversation de `moi` avec `autre` (après `apres`), marquée comme lue, et le dernier
    /// message que `autre` a vu (0 si `confirmations` est coupé, ou s'il les a coupées).
    fn lire(&self, moi: &str, autre: &str, apres: u64, confirmations: bool) -> (Vec<Message>, u64) {
        let mut base = self.base.lock().unwrap();
        let Some(c) = base.conversations.get_mut(&cle(moi, autre)) else { return (Vec::new(), 0) };
        let limite = maintenant().saturating_sub(DUREE);
        let liste: Vec<Message> = c.messages.iter().filter(|m| m.id > apres && m.date >= limite).cloned().collect();
        let debut = liste.len().saturating_sub(MAX_RENDUS);
        let liste = liste[debut..].to_vec();
        let mut change = false;
        if let Some(dernier) = c.messages.last().map(|m| m.id) {
            if c.lu.get(moi) != Some(&dernier) {
                c.lu.insert(moi.to_string(), dernier);
                change = true;
            }
            if confirmations {
                if c.vu.get(moi) != Some(&dernier) {
                    c.vu.insert(moi.to_string(), dernier);
                    change = true;
                }
            } else if c.vu.remove(moi).is_some() {
                change = true;
            }
        }
        let vu = if confirmations { c.vu.get(autre).copied().unwrap_or(0) } else { 0 };
        if change {
            self.ecrire(&base);
        }
        (liste, vu)
    }

    /// Le dernier message non lu de chaque ami (id, texte), sans le marquer comme lu.
    pub fn derniers_non_lus(&self, moi: &str, amis: &[String]) -> HashMap<String, (u64, String)> {
        let base = self.base.lock().unwrap();
        amis.iter()
            .filter_map(|a| {
                let c = base.conversations.get(&cle(moi, a))?;
                let lu = c.lu.get(moi).copied().unwrap_or(0);
                let m = c.messages.iter().rev().find(|m| m.id > lu && m.de != moi)?;
                Some((a.clone(), (m.id, m.texte.clone())))
            })
            .collect()
    }

    /// Non-lus de `moi`, par ami (UUID sans tirets).
    pub fn non_lus(&self, moi: &str, amis: &[String]) -> HashMap<String, usize> {
        let base = self.base.lock().unwrap();
        amis.iter()
            .filter_map(|a| {
                let c = base.conversations.get(&cle(moi, a))?;
                let lu = c.lu.get(moi).copied().unwrap_or(0);
                let n = c.messages.iter().filter(|m| m.id > lu && m.de != moi).count();
                (n > 0).then(|| (a.clone(), n))
            })
            .collect()
    }

    /// L'amitié est retirée : la conversation aussi.
    pub fn oublier(&self, a: &str, b: &str) {
        let mut base = self.base.lock().unwrap();
        if base.conversations.remove(&cle(a, b)).is_some() {
            self.ecrire(&base);
        }
    }
}

fn ami_du_chemin(uuid: &str) -> Result<String, Response> {
    uuid_normalise(uuid).ok_or_else(|| (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad request" }))).into_response())
}

fn en_json(m: &Message) -> Value {
    json!({ "id": m.id, "from": avec_tirets(&m.de), "text": m.texte, "date": m.date })
}

#[derive(Deserialize)]
pub struct Apres {
    #[serde(default)]
    after: u64,
    /// 0 : confirmations de lecture coupées par ce joueur
    #[serde(default = "oui")]
    receipts: u8,
}

fn oui() -> u8 {
    1
}

pub async fn lire(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>, Query(q): Query<Apres>) -> Response {
    let (moi, autre) = match (crate::amis::compte(&state, &entetes), ami_du_chemin(&uuid)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    if !state.amis.sont_amis(&moi, &autre) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let (liste, vu) = state.messages.lire(&moi, &autre, q.after, q.receipts != 0);
    Json(json!({ "messages": liste.iter().map(en_json).collect::<Vec<_>>(), "seen": vu })).into_response()
}

pub async fn envoyer(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>, Json(corps): Json<Value>) -> Response {
    let (moi, autre) = match (crate::amis::compte(&state, &entetes), ami_du_chemin(&uuid)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    if !state.amis.sont_amis(&moi, &autre) {
        return StatusCode::FORBIDDEN.into_response();
    }
    match state.messages.envoyer(&moi, &autre, corps["text"].as_str().unwrap_or("")) {
        Envoi::Ok(id, date) => Json(json!({ "id": id, "date": date })).into_response(),
        Envoi::Vide => (StatusCode::BAD_REQUEST, Json(json!({ "error": "empty" }))).into_response(),
        Envoi::TropVite => StatusCode::TOO_MANY_REQUESTS.into_response(),
        Envoi::Plein => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALEX: &str = "ec561538f3fd461daff5086b22154bce";
    const STEVE: &str = "8667ba71b85a4004af54457a9734eed7";

    #[test]
    fn conversation_et_non_lus() {
        let m = Messages::new();
        assert!(matches!(m.envoyer(ALEX, STEVE, "  salut\u{202e} !  "), Envoi::Ok(..)));
        assert_eq!(m.envoyer(ALEX, STEVE, " \n "), Envoi::Vide);
        assert!(matches!(m.envoyer(ALEX, STEVE, "ça va ?"), Envoi::Ok(..)));
        assert_eq!(m.non_lus(STEVE, &[ALEX.to_string()]).get(ALEX), Some(&2));
        assert!(m.non_lus(ALEX, &[STEVE.to_string()]).is_empty());
        assert_eq!(m.derniers_non_lus(STEVE, &[ALEX.to_string()]).get(ALEX).map(|d| d.1.as_str()), Some("ça va ?"));
        // Alex n'a pas encore de confirmation : Steve n'a rien lu
        assert_eq!(m.lire(ALEX, STEVE, 0, true).1, 0);
        let (l, _) = m.lire(STEVE, ALEX, 0, true);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].texte, "salut !");
        assert!(m.non_lus(STEVE, &[ALEX.to_string()]).is_empty());
        assert!(m.derniers_non_lus(STEVE, &[ALEX.to_string()]).is_empty());
        assert_eq!(m.lire(STEVE, ALEX, l[0].id, true).0.len(), 1);
        // Steve a lu : Alex le voit, sauf s'il a coupé ses propres confirmations
        assert_eq!(m.lire(ALEX, STEVE, 0, true).1, l[1].id);
        assert_eq!(m.lire(ALEX, STEVE, 0, false).1, 0);
        // Steve coupe les siennes : Alex ne voit plus rien
        m.lire(STEVE, ALEX, 0, false);
        assert_eq!(m.lire(ALEX, STEVE, 0, true).1, 0);
        m.oublier(STEVE, ALEX);
        assert!(m.lire(ALEX, STEVE, 0, true).0.is_empty());
    }

    #[test]
    fn anti_spam_et_longueur() {
        let m = Messages::new();
        for _ in 0..DEBIT {
            assert!(matches!(m.envoyer(ALEX, STEVE, "x"), Envoi::Ok(..)));
        }
        assert_eq!(m.envoyer(ALEX, STEVE, "x"), Envoi::TropVite);
        assert!(matches!(m.envoyer(STEVE, ALEX, &"é".repeat(900)), Envoi::Ok(..)));
        let (l, _) = m.lire(ALEX, STEVE, 0, true);
        assert_eq!(l.last().unwrap().texte.chars().count(), MAX_TEXTE);
    }
}
