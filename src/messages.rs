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
//!   La réponse a `"seen"` : le dernier message que l'ami a lu (0 si inconnu ou caché), et
//!   `"deleted"` : les ids des messages supprimés par leur auteur (à retirer de l'affichage).
//! - `POST /api/client/messages/{uuid}` (jeton) `{ "text": "…" }` → `{ "id", "date" }`. Trop vite :
//!   429 avec `retry_after` ; chaque nouvel excès dans les 2 minutes double l'attente (1, 2, 4… s,
//!   jusqu'à 5 minutes), et tout envoi pendant l'attente est refusé.
//! - `DELETE /api/client/messages/{uuid}/{id}` (jeton) : supprime un de ses propres messages.
//! - `POST /api/client/messages/{uuid}/typing` (jeton) → 204 : le joueur est en train d'écrire à cet
//!   ami. Pendant `ECRIT_SECONDES`, la lecture de la conversation par l'ami a `"typing": true`
//!   (en mémoire seulement ; un message envoyé l'arrête tout de suite).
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
/// « En train d'écrire » s'éteint sans nouveau signal pendant ce temps (le launcher en envoie un
/// toutes les 3 s au plus pendant la frappe).
const ECRIT_SECONDES: u64 = 6;
/// Messages gardés par conversation.
const MAX_PAR_CONVERSATION: usize = 200;
/// Messages rendus d'un coup.
const MAX_RENDUS: usize = 100;
/// Un message est oublié au bout de 30 jours.
const DUREE: u64 = 30 * 24 * 3600;
/// Anti-spam : au plus 20 messages par minute et 5 en 5 secondes par joueur, et pas le même texte
/// plus de 3 fois de suite à la même personne dans la minute.
const DEBIT: usize = 20;
const FENETRE: u64 = 60;
const RAFALE: usize = 5;
const FENETRE_RAFALE: u64 = 5;
const REPETITIONS: usize = 3;
/// Pénalité : chaque excès dans les `OUBLI_PENALITE` secondes qui suivent le précédent double
/// l'attente, jusqu'à `PENALITE_MAX`.
const PENALITE_MAX: u64 = 300;
const OUBLI_PENALITE: u64 = 120;
/// Ids supprimés gardés par conversation (pour que l'autre les retire aussi).
const MAX_SUPPRIMES: usize = 200;
/// Lignes gardées par message (les suivantes sont mises bout à bout).
const MAX_LIGNES: usize = 12;
/// Accents combinés gardés d'affilée sur une lettre (le texte « zalgo » bloque l'affichage).
const MAX_COMBINES: usize = 2;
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
    /// ids des messages supprimés par leur auteur
    supprimes: Vec<u64>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
struct Base {
    prochain: u64,
    /// clé « uuid1:uuid2 » (le plus petit d'abord)
    conversations: HashMap<String, Conversation>,
}

/// Envoi récent : date, destinataire, texte
type Envoye = (u64, String, String);

pub struct Messages {
    base: Mutex<Base>,
    /// envois récents par joueur (anti-spam), en mémoire seulement : date et destinataire avec le texte
    envois: Mutex<HashMap<String, Vec<Envoye>>>,
    /// pénalités de l'anti-spam par joueur : (excès d'affilée, fin de l'attente, dernier excès)
    penalites: Mutex<HashMap<String, (u32, u64, u64)>>,
    /// « en train d'écrire » : (auteur, destinataire) → date du dernier signal
    ecrit: Mutex<HashMap<(String, String), u64>>,
    fichier: Option<PathBuf>,
}

fn cle(a: &str, b: &str) -> String {
    if a <= b { format!("{a}:{b}") } else { format!("{b}:{a}") }
}

/// Texte d'un message : sans caractères de contrôle ni d'inversion de sens, retours à la ligne
/// gardés, 500 caractères au plus.
fn propre(texte: &str) -> String {
    let texte = crate::bugs::nettoyer(texte, MAX_TEXTE, true);
    // accents combinés empilés
    let mut sortie = String::with_capacity(texte.len());
    let mut combines = 0;
    for c in texte.chars() {
        if combinant(c) {
            combines += 1;
            if combines > MAX_COMBINES {
                continue;
            }
        } else {
            combines = 0;
        }
        sortie.push(c);
    }
    let mut lignes: Vec<&str> = sortie.lines().collect();
    if lignes.len() > MAX_LIGNES {
        let reste = lignes.split_off(MAX_LIGNES - 1).join(" ");
        return format!("{}\n{}", lignes.join("\n"), reste).trim().to_string();
    }
    sortie.trim().to_string()
}

/// Accent ou signe qui se combine avec la lettre d'avant.
fn combinant(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}' | '\u{0483}'..='\u{0489}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

/// Ce que `envoyer` a fait.
#[derive(Debug, PartialEq)]
enum Envoi {
    Ok(u64, u64),
    Vide,
    /// secondes à attendre
    TropVite(u64),
    Plein,
}

impl Messages {
    pub fn new() -> Self {
        let fichier = (!cfg!(test)).then(|| std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("messages.json"))).flatten();
        let base = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
        Self { base: Mutex::new(base), envois: Mutex::default(), penalites: Mutex::default(), ecrit: Mutex::default(), fichier }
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

    /// `de` est en train d'écrire à `a`.
    fn ecrire_en_cours(&self, de: &str, a: &str) {
        let t = maintenant();
        let mut ecrit = self.ecrit.lock().unwrap();
        // les signaux anciens partent (la table reste petite)
        ecrit.retain(|_, quand| t.saturating_sub(*quand) <= ECRIT_SECONDES);
        ecrit.insert((de.to_string(), a.to_string()), t);
    }

    /// `de` écrit-il à `a` en ce moment ?
    fn ecrit(&self, de: &str, a: &str) -> bool {
        self.ecrit.lock().unwrap().get(&(de.to_string(), a.to_string())).is_some_and(|quand| maintenant().saturating_sub(*quand) <= ECRIT_SECONDES)
    }

    fn envoyer(&self, de: &str, a: &str, texte: &str) -> Envoi {
        let texte = propre(texte);
        if texte.is_empty() {
            return Envoi::Vide;
        }
        let t = maintenant();
        // en pleine attente : refusé, sans allonger l'attente
        if let Some(&(_, fin, _)) = self.penalites.lock().unwrap().get(de)
            && t < fin
        {
            return Envoi::TropVite(fin - t);
        }
        if let Some(s) = self.exces(de, a, &texte, t) {
            return Envoi::TropVite(self.penaliser(de, s, t));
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
        drop(base);
        self.ecrit.lock().unwrap().remove(&(de.to_string(), a.to_string()));
        Envoi::Ok(id, t)
    }

    /// Limites dépassées : secondes à attendre. Sinon l'envoi est compté.
    fn exces(&self, de: &str, a: &str, texte: &str, t: u64) -> Option<u64> {
        let mut envois = self.envois.lock().unwrap();
        if envois.len() > 50_000 {
            envois.retain(|_, l| l.iter().any(|e| t.saturating_sub(e.0) < FENETRE));
        }
        let liste = envois.entry(de.to_string()).or_default();
        liste.retain(|e| t.saturating_sub(e.0) < FENETRE);
        // attente : jusqu'à ce que le plus ancien envoi de la fenêtre pleine en sorte
        let attente = |n: usize, fenetre: u64| -> Option<u64> {
            let recents: Vec<u64> = liste.iter().map(|e| e.0).filter(|&d| t.saturating_sub(d) < fenetre).collect();
            (recents.len() >= n).then(|| (recents[recents.len() - n] + fenetre).saturating_sub(t).max(1))
        };
        if let Some(s) = attente(DEBIT, FENETRE).max(attente(RAFALE, FENETRE_RAFALE)) {
            return Some(s);
        }
        let memes = liste.iter().rev().take_while(|e| e.1 == a && e.2 == texte).count();
        if memes >= REPETITIONS {
            return Some(liste.last().map_or(FENETRE, |e| (e.0 + FENETRE).saturating_sub(t).max(1)));
        }
        liste.push((t, a.to_string(), texte.to_string()));
        None
    }

    /// Un excès de plus : l'attente double à chaque excès rapproché (1, 2, 4… s), sans descendre
    /// sous celle des limites (`base`). Renvoie les secondes à attendre.
    fn penaliser(&self, de: &str, base: u64, t: u64) -> u64 {
        let mut penalites = self.penalites.lock().unwrap();
        if penalites.len() > 50_000 {
            penalites.retain(|_, p| t.saturating_sub(p.2) < OUBLI_PENALITE + PENALITE_MAX);
        }
        let p = penalites.entry(de.to_string()).or_insert((0, 0, 0));
        if t.saturating_sub(p.2) > OUBLI_PENALITE {
            p.0 = 0;
        }
        p.0 = p.0.saturating_add(1);
        let doublee = 1u64 << (p.0 - 1).min(20);
        let attente = base.max(doublee).min(PENALITE_MAX);
        p.1 = t + attente;
        p.2 = t;
        attente
    }

    /// Supprime le message `id` écrit par `de` dans sa conversation avec `a`. false : introuvable,
    /// ou écrit par l'autre.
    fn supprimer(&self, de: &str, a: &str, id: u64) -> bool {
        let mut base = self.base.lock().unwrap();
        let Some(c) = base.conversations.get_mut(&cle(de, a)) else { return false };
        let Some(i) = c.messages.iter().position(|m| m.id == id && m.de == de) else { return false };
        c.messages.remove(i);
        c.supprimes.push(id);
        let trop = c.supprimes.len().saturating_sub(MAX_SUPPRIMES);
        c.supprimes.drain(..trop);
        self.ecrire(&base);
        true
    }

    /// La conversation de `moi` avec `autre` (après `apres`), marquée comme lue, et le dernier
    /// message que `autre` a vu (0 si `confirmations` est coupé, ou s'il les a coupées).
    fn lire(&self, moi: &str, autre: &str, apres: u64, confirmations: bool) -> (Vec<Message>, u64, Vec<u64>) {
        let mut base = self.base.lock().unwrap();
        let Some(c) = base.conversations.get_mut(&cle(moi, autre)) else { return (Vec::new(), 0, Vec::new()) };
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
        let supprimes = c.supprimes.clone();
        if change {
            self.ecrire(&base);
        }
        (liste, vu, supprimes)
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
    let (liste, vu, supprimes) = state.messages.lire(&moi, &autre, q.after, q.receipts != 0);
    let ecrit = state.messages.ecrit(&autre, &moi);
    Json(json!({ "messages": liste.iter().map(en_json).collect::<Vec<_>>(), "seen": vu, "deleted": supprimes, "typing": ecrit })).into_response()
}

/// `POST /api/client/messages/{uuid}/typing` : le joueur écrit à cet ami (204).
pub async fn ecrit(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>) -> Response {
    let (moi, autre) = match (crate::amis::compte(&state, &entetes), ami_du_chemin(&uuid)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    if !state.amis.sont_amis(&moi, &autre) {
        return StatusCode::FORBIDDEN.into_response();
    }
    state.messages.ecrire_en_cours(&moi, &autre);
    StatusCode::NO_CONTENT.into_response()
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
        Envoi::TropVite(secondes) => {
            let mut r = (StatusCode::TOO_MANY_REQUESTS, Json(json!({ "error": "too fast", "retry_after": secondes }))).into_response();
            if let Ok(v) = axum::http::HeaderValue::from_str(&secondes.to_string()) {
                r.headers_mut().insert(axum::http::header::RETRY_AFTER, v);
            }
            r
        }
        Envoi::Plein => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// `DELETE /api/client/messages/{uuid}/{id}` : supprime un de ses messages (204), 404 sinon.
pub async fn supprimer(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path((uuid, id)): Path<(String, u64)>) -> Response {
    let (moi, autre) = match (crate::amis::compte(&state, &entetes), ami_du_chemin(&uuid)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    if state.messages.supprimer(&moi, &autre, id) { StatusCode::NO_CONTENT.into_response() } else { StatusCode::NOT_FOUND.into_response() }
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
        let (l, _, _) = m.lire(STEVE, ALEX, 0, true);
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
        for i in 0..RAFALE {
            assert!(matches!(m.envoyer(ALEX, STEVE, &format!("x{i}")), Envoi::Ok(..)));
        }
        // 5 messages d'un coup : il faut attendre la fin de la rafale
        assert!(matches!(m.envoyer(ALEX, STEVE, "encore"), Envoi::TropVite(1..=5)));
        // le même texte plus de 3 fois de suite
        let m = Messages::new();
        m.envois.lock().unwrap().insert(STEVE.into(), (0..3).map(|i| (maintenant() - 10 - i, ALEX.to_string(), "spam".to_string())).collect());
        assert!(matches!(m.envoyer(STEVE, ALEX, "spam"), Envoi::TropVite(_)));
        // pendant l'attente, même un autre texte est refusé ; après, il passe
        assert!(matches!(m.envoyer(STEVE, ALEX, "autre chose"), Envoi::TropVite(_)));
        m.penalites.lock().unwrap().clear();
        assert!(matches!(m.envoyer(STEVE, ALEX, "autre chose"), Envoi::Ok(..)));
        // 20 par minute au plus
        let m = Messages::new();
        m.envois.lock().unwrap().insert(ALEX.into(), (0..DEBIT as u64).map(|i| (maintenant() - 30 - i, STEVE.to_string(), format!("m{i}"))).collect());
        assert!(matches!(m.envoyer(ALEX, STEVE, "x"), Envoi::TropVite(_)));
        assert!(matches!(m.envoyer(STEVE, ALEX, &"é".repeat(900)), Envoi::Ok(..)));
        let (l, _, _) = m.lire(ALEX, STEVE, 0, true);
        assert_eq!(l.last().unwrap().texte.chars().count(), MAX_TEXTE);
    }

    #[test]
    fn attente_exponentielle() {
        let m = Messages::new();
        let t = maintenant();
        assert_eq!(m.penaliser(ALEX, 1, t), 1);
        assert_eq!(m.penaliser(ALEX, 1, t + 1), 2);
        assert_eq!(m.penaliser(ALEX, 1, t + 3), 4);
        assert_eq!(m.penaliser(ALEX, 1, t + 7), 8);
        // la limite reste plus longue si elle l'est
        assert_eq!(m.penaliser(ALEX, 40, t + 15), 40);
        // pendant l'attente, tout est refusé
        assert!(matches!(m.envoyer(ALEX, STEVE, "x"), Envoi::TropVite(_)));
        // et oubliée après un moment calme
        assert_eq!(m.penaliser(ALEX, 1, t + 1000), 1);
        assert_eq!(m.penaliser(STEVE, 1, t), 1);
    }

    #[test]
    fn en_train_d_ecrire() {
        let m = Messages::new();
        assert!(!m.ecrit(ALEX, STEVE));
        m.ecrire_en_cours(ALEX, STEVE);
        assert!(m.ecrit(ALEX, STEVE));
        // dans un seul sens
        assert!(!m.ecrit(STEVE, ALEX));
        // le message parti, il n'écrit plus
        assert!(matches!(m.envoyer(ALEX, STEVE, "salut"), Envoi::Ok(..)));
        assert!(!m.ecrit(ALEX, STEVE));
    }

    #[test]
    fn suppression() {
        let m = Messages::new();
        let Envoi::Ok(id, _) = m.envoyer(ALEX, STEVE, "oups") else { panic!() };
        assert!(matches!(m.envoyer(STEVE, ALEX, "?"), Envoi::Ok(..)));
        // seulement par son auteur
        assert!(!m.supprimer(STEVE, ALEX, id));
        assert!(m.supprimer(ALEX, STEVE, id));
        assert!(!m.supprimer(ALEX, STEVE, id));
        let (l, _, supprimes) = m.lire(STEVE, ALEX, 0, true);
        assert_eq!(l.len(), 1);
        assert_eq!(supprimes, vec![id]);
    }

    #[test]
    fn texte_propre() {
        // zalgo : deux accents au plus par lettre
        let z = format!("a{}b", "\u{0301}".repeat(50));
        assert_eq!(propre(&z), "a\u{0301}\u{0301}b");
        // 12 lignes au plus
        let l = (0..40).map(|i| i.to_string()).collect::<Vec<_>>().join("\n");
        assert_eq!(propre(&l).lines().count(), MAX_LIGNES);
        assert_eq!(propre("é à ç"), "é à ç");
    }
}
