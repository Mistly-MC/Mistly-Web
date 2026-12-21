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
//! Demandes d'ami entre joueurs Mistly (page Friends du launcher).
//!
//! Le launcher envoie le jeton Mistly que Mistly Client a obtenu en prouvant son compte
//! (`/api/client/login`) : personne ne peut donc demander ni accepter au nom d'un autre.
//!
//! - `GET /api/client/friends` (jeton) → `{ "incoming": [{ "uuid", "name" }], "outgoing": […],
//!   "friends": […] }`
//! - `POST /api/client/friends/request` (jeton) `{ "uuid": "…" }` : demande à ce joueur ; s'il
//!   avait déjà demandé, c'est accepté tout de suite.
//! - `POST /api/client/friends/respond` (jeton) `{ "uuid": "…", "accept": true }` : accepter ou
//!   refuser une demande reçue.
//! - `POST /api/client/friends/remove` (jeton) `{ "uuid": "…" }` : retirer un ami ou annuler une
//!   demande envoyée (et effacer la conversation, voir `messages.rs`).
//! - `GET /api/client/friends` donne aussi les messages non lus : `"unread": { uuid: n }`, et le
//!   dernier non lu de chaque ami : `"latest": { uuid: { "id", "text" } }` (notification du launcher).
//! - Chaque joueur a `"staff": true` s'il fait partie de l'équipe Mistly (tableau de bord), et
//!   `"offline": true` si c'est un compte hors ligne rattaché à un Mist ID.
//! - Et les amis en commun avec chaque ami : `"mutual": { uuid: [uuid, …] }` (seulement les amis
//!   qui en ont). On n'y voit que des joueurs qui sont déjà tes amis : rien de la liste d'un autre.
//!
//! Tout est gardé dans `amis.json` (dans `MISTY_CACHE_DIR`) : seulement des UUID et des dates.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::AppState;
use crate::client::{avec_tirets, uuid_normalise};
use crate::registre::maintenant;

/// Demandes en attente qu'un joueur peut avoir envoyées (protection contre le spam).
const MAX_ENVOYEES: usize = 100;
/// Amis par joueur.
const MAX_AMIS: usize = 1000;
/// Une demande sans réponse est oubliée au bout de 30 jours.
const DUREE_DEMANDE: u64 = 30 * 24 * 3600;
/// Au-delà, plus aucune demande n'est acceptée (protection mémoire).
const MAX_TOTAL: usize = 500_000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Demande {
    de: String,
    a: String,
    date: u64,
}

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
struct Base {
    demandes: Vec<Demande>,
    /// Paires d'amis (UUID en minuscules sans tirets, le plus petit d'abord)
    amis: Vec<(String, String)>,
}

pub struct Amis {
    base: Mutex<Base>,
    fichier: Option<PathBuf>,
}

/// Ce que `demander` a fait.
#[derive(Debug, PartialEq)]
enum Resultat {
    Envoyee,
    Acceptee,
    DejaAmis,
    Refusee,
}

fn paire(a: &str, b: &str) -> (String, String) {
    if a <= b { (a.to_string(), b.to_string()) } else { (b.to_string(), a.to_string()) }
}

impl Amis {
    pub fn new() -> Self {
        let fichier = (!cfg!(test)).then(|| std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("amis.json"))).flatten();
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

    fn nettoyer(base: &mut Base) {
        let t = maintenant();
        base.demandes.retain(|d| t.saturating_sub(d.date) < DUREE_DEMANDE);
    }

    fn demander(&self, de: &str, a: &str) -> Resultat {
        if de == a {
            return Resultat::Refusee;
        }
        let mut base = self.base.lock().unwrap();
        Self::nettoyer(&mut base);
        let p = paire(de, a);
        if base.amis.contains(&p) {
            return Resultat::DejaAmis;
        }
        // il avait déjà demandé : accepté
        if let Some(i) = base.demandes.iter().position(|d| d.de == a && d.a == de) {
            base.demandes.remove(i);
            base.amis.push(p);
            self.ecrire(&base);
            return Resultat::Acceptee;
        }
        if base.demandes.iter().any(|d| d.de == de && d.a == a) {
            return Resultat::Envoyee;
        }
        let envoyees = base.demandes.iter().filter(|d| d.de == de).count();
        let amis = base.amis.iter().filter(|(x, y)| x == de || y == de).count();
        if envoyees >= MAX_ENVOYEES || amis >= MAX_AMIS || base.demandes.len() + base.amis.len() >= MAX_TOTAL {
            return Resultat::Refusee;
        }
        base.demandes.push(Demande { de: de.to_string(), a: a.to_string(), date: maintenant() });
        self.ecrire(&base);
        Resultat::Envoyee
    }

    /// Réponse à la demande de `de` reçue par `moi`. false : pas de demande.
    fn repondre(&self, moi: &str, de: &str, accepter: bool) -> bool {
        let mut base = self.base.lock().unwrap();
        let Some(i) = base.demandes.iter().position(|d| d.de == de && d.a == moi) else {
            return false;
        };
        base.demandes.remove(i);
        if accepter && !base.amis.contains(&paire(moi, de)) {
            base.amis.push(paire(moi, de));
        }
        self.ecrire(&base);
        true
    }

    /// Retire un ami, ou annule une demande dans un sens comme dans l'autre.
    fn retirer(&self, moi: &str, autre: &str) {
        let mut base = self.base.lock().unwrap();
        let p = paire(moi, autre);
        base.amis.retain(|x| *x != p);
        base.demandes.retain(|d| !((d.de == moi && d.a == autre) || (d.de == autre && d.a == moi)));
        self.ecrire(&base);
    }

    /// Amis confirmés des deux côtés.
    pub fn sont_amis(&self, a: &str, b: &str) -> bool {
        self.base.lock().unwrap().amis.contains(&paire(a, b))
    }

    /// Pour chaque ami de `amis` (ceux d'un joueur), ses amis qui sont aussi dans `amis` : les amis
    /// que ce joueur et lui ont en commun. Les amis sans aucun en commun n'y sont pas.
    fn communs(&self, amis: &[String]) -> std::collections::HashMap<String, Vec<String>> {
        let miens: std::collections::HashSet<&str> = amis.iter().map(String::as_str).collect();
        let mut communs: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
        for (x, y) in &self.base.lock().unwrap().amis {
            if miens.contains(x.as_str()) && miens.contains(y.as_str()) {
                communs.entry(x.clone()).or_default().push(y.clone());
                communs.entry(y.clone()).or_default().push(x.clone());
            }
        }
        communs
    }

    /// (reçues, envoyées, amis) de ce joueur.
    fn liste(&self, moi: &str) -> (Vec<String>, Vec<String>, Vec<String>) {
        let mut base = self.base.lock().unwrap();
        Self::nettoyer(&mut base);
        let recues = base.demandes.iter().filter(|d| d.a == moi).map(|d| d.de.clone()).collect();
        let envoyees = base.demandes.iter().filter(|d| d.de == moi).map(|d| d.a.clone()).collect();
        let amis = base
            .amis
            .iter()
            .filter_map(|(x, y)| if x == moi { Some(y.clone()) } else if y == moi { Some(x.clone()) } else { None })
            .collect();
        (recues, envoyees, amis)
    }
}

/// Le compte du jeton, ou la réponse à rendre (trop de requêtes, jeton inconnu).
pub(crate) fn compte(state: &AppState, entetes: &HeaderMap) -> Result<String, Response> {
    let c = &state.client;
    if !c.autorise_public(&crate::presence::adresse(entetes)) {
        return Err(StatusCode::TOO_MANY_REQUESTS.into_response());
    }
    c.compte_public(entetes).ok_or_else(|| StatusCode::UNAUTHORIZED.into_response())
}

fn uuid_du_corps(corps: &Value) -> Result<String, Response> {
    corps["uuid"].as_str().and_then(uuid_normalise).ok_or_else(|| (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad request" }))).into_response())
}

fn joueurs(state: &AppState, uuids: Vec<String>) -> Vec<Value> {
    uuids
        .into_iter()
        .map(|u| {
            let fiche = state.registre.fiche(&u);
            let staff = fiche.as_ref().is_some_and(|f| f.staff);
            let nom = fiche.and_then(|f| f.name).unwrap_or_default();
            let mut j = json!({ "uuid": avec_tirets(&u), "name": nom });
            if staff {
                j["staff"] = json!(true);
            }
            // compte hors ligne (Mist ID) : le launcher le montre « non vérifié »
            if crate::mistid::hors_ligne(&u) {
                j["offline"] = json!(true);
            }
            j
        })
        .collect()
}

pub async fn liste(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    let moi = match compte(&state, &entetes) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let (recues, envoyees, amis) = state.amis.liste(&moi);
    let non_lus: serde_json::Map<String, Value> =
        state.messages.non_lus(&moi, &amis).into_iter().map(|(u, n)| (avec_tirets(&u), json!(n))).collect();
    let derniers: serde_json::Map<String, Value> = state
        .messages
        .derniers_non_lus(&moi, &amis)
        .into_iter()
        .map(|(u, (id, texte))| (avec_tirets(&u), json!({ "id": id, "text": texte })))
        .collect();
    let communs: serde_json::Map<String, Value> = state
        .amis
        .communs(&amis)
        .into_iter()
        .map(|(u, liste)| (avec_tirets(&u), json!(liste.iter().map(|c| avec_tirets(c)).collect::<Vec<_>>())))
        .collect();
    Json(json!({
        "incoming": joueurs(&state, recues),
        "outgoing": joueurs(&state, envoyees),
        "friends": joueurs(&state, amis),
        "unread": non_lus,
        "latest": derniers,
        "mutual": communs,
    }))
    .into_response()
}

pub async fn demander(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let (moi, autre) = match (compte(&state, &entetes), uuid_du_corps(&corps)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    let etat = match state.amis.demander(&moi, &autre) {
        Resultat::Envoyee => "sent",
        Resultat::Acceptee => "accepted",
        Resultat::DejaAmis => "friends",
        Resultat::Refusee => return StatusCode::FORBIDDEN.into_response(),
    };
    Json(json!({ "status": etat })).into_response()
}

pub async fn repondre(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let (moi, autre) = match (compte(&state, &entetes), uuid_du_corps(&corps)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    if state.amis.repondre(&moi, &autre, corps["accept"].as_bool() == Some(true)) {
        StatusCode::NO_CONTENT.into_response()
    } else {
        StatusCode::NOT_FOUND.into_response()
    }
}

pub async fn retirer(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let (moi, autre) = match (compte(&state, &entetes), uuid_du_corps(&corps)) {
        (Ok(m), Ok(a)) => (m, a),
        (Err(r), _) | (_, Err(r)) => return r,
    };
    state.amis.retirer(&moi, &autre);
    state.messages.oublier(&moi, &autre);
    StatusCode::NO_CONTENT.into_response()
}

/// Où en est la demande d'ami entre moi et ce joueur : `sent` (envoyée par moi), `received`, ou vide.
fn demande(recues: &[String], envoyees: &[String], autre: &str) -> &'static str {
    if envoyees.iter().any(|u| u == autre) {
        "sent"
    } else if recues.iter().any(|u| u == autre) {
        "received"
    } else {
        ""
    }
}

/// `GET /api/client/nearby` (jeton) : les joueurs en jeu avec Mistly sur le même réseau de serveurs
/// que moi (le lobby et les mini-jeux d'un réseau comptent ensemble), même s'ils ne sont pas dans
/// la même partie → `{ "players": [{ "uuid", "name", "friend", "pending" }] }`. Vide en solo, ou
/// quand je cache mon serveur ; ceux qui cachent le leur n'y sont pas non plus.
pub async fn proches(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    let moi = match compte(&state, &entetes) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let (recues, envoyees, amis) = state.amis.liste(&moi);
    let autour: Vec<String> = state.client.meme_reseau(&moi).into_iter().filter(|u| !state.registre.banni(u)).collect();
    let liste: Vec<Value> = autour
        .iter()
        .zip(joueurs(&state, autour.clone()))
        .map(|(u, mut j)| {
            j["friend"] = json!(amis.contains(u));
            j["pending"] = json!(demande(&recues, &envoyees, u));
            j
        })
        .collect();
    Json(json!({ "players": liste })).into_response()
}

/// `GET /api/client/profile/{uuid}` (jeton) : la fiche d'un joueur, pour sa page de profil →
/// `{ "uuid", "name", "staff"?, "offline"?, "friend", "pending", "status": "game" | "launcher" | "offline",
/// "since"?: secondes de session, "activity"?: "menu" | "singleplayer" | "lan" | "server" | "hidden",
/// "page"?: page du launcher, "server"?: adresse du serveur, "mutual": [uuid…] }`.
/// Le serveur n'est donné qu'à ses amis (et à lui-même), et seulement s'il le montre.
pub async fn profil(State(state): State<Arc<AppState>>, entetes: HeaderMap, Path(uuid): Path<String>) -> Response {
    let moi = match compte(&state, &entetes) {
        Ok(m) => m,
        Err(r) => return r,
    };
    let Some(autre) = uuid_normalise(&uuid) else {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad request" }))).into_response();
    };
    if state.registre.fiche(&autre).is_none() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let (recues, envoyees, amis) = state.amis.liste(&moi);
    let ami = amis.contains(&autre);
    let mut j = joueurs(&state, vec![autre.clone()]).remove(0);
    j["friend"] = json!(ami);
    j["pending"] = json!(demande(&recues, &envoyees, &autre));
    let banni = state.registre.banni(&autre);
    match state.client.en_jeu_sur(&autre).filter(|_| !banni) {
        Some((lieu, depuis)) => {
            j["status"] = json!("game");
            j["since"] = json!(depuis);
            if !lieu.activite.is_empty() {
                j["activity"] = json!(lieu.activite);
            }
            if (ami || autre == moi) && !lieu.serveur.is_empty() {
                j["server"] = json!(lieu.serveur);
            }
        }
        None => match state.client.page_launcher(&autre).filter(|_| !banni) {
            Some(page) => {
                j["status"] = json!("launcher");
                j["page"] = json!(page);
            }
            None => j["status"] = json!("offline"),
        },
    }
    // les amis que nous avons en commun
    let (_, _, siens) = state.amis.liste(&autre);
    let communs: Vec<String> = siens.iter().filter(|u| amis.contains(u)).map(|u| avec_tirets(u)).collect();
    j["mutual"] = json!(communs);
    Json(j).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALEX: &str = "ec561538f3fd461daff5086b22154bce";
    const STEVE: &str = "8667ba71b85a4004af54457a9734eed7";

    #[test]
    fn demande_puis_acceptation() {
        let a = Amis::new();
        assert_eq!(a.demander(ALEX, STEVE), Resultat::Envoyee);
        assert_eq!(a.demander(ALEX, STEVE), Resultat::Envoyee);
        assert_eq!(a.liste(STEVE).0, vec![ALEX.to_string()]);
        assert_eq!(a.liste(ALEX).1, vec![STEVE.to_string()]);
        assert!(a.repondre(STEVE, ALEX, true));
        assert_eq!(a.liste(ALEX).2, vec![STEVE.to_string()]);
        assert_eq!(a.liste(STEVE).2, vec![ALEX.to_string()]);
        assert!(a.liste(STEVE).0.is_empty());
        assert_eq!(a.demander(STEVE, ALEX), Resultat::DejaAmis);
        a.retirer(STEVE, ALEX);
        assert!(a.liste(ALEX).2.is_empty());
    }

    #[test]
    fn demandes_croisees_et_refus() {
        let a = Amis::new();
        assert_eq!(a.demander(ALEX, ALEX), Resultat::Refusee);
        assert_eq!(a.demander(ALEX, STEVE), Resultat::Envoyee);
        // Steve demande aussi : accepté tout de suite
        assert_eq!(a.demander(STEVE, ALEX), Resultat::Acceptee);
        a.retirer(ALEX, STEVE);
        assert_eq!(a.demander(ALEX, STEVE), Resultat::Envoyee);
        assert!(a.repondre(STEVE, ALEX, false));
        assert!(a.liste(ALEX).2.is_empty());
        assert!(!a.repondre(STEVE, ALEX, true));
    }

    #[test]
    fn amis_en_commun() {
        const NOTCH: &str = "069a79f444e94726a5befca90e38aaf5";
        const JEB: &str = "853c80ef3c3749fdaa49938b674adae6";
        let a = Amis::new();
        for (x, y) in [(ALEX, STEVE), (ALEX, NOTCH), (STEVE, NOTCH), (STEVE, JEB)] {
            a.demander(x, y);
            a.repondre(y, x, true);
        }
        // Alex a Steve et Notch, amis entre eux ; Jeb n'est ami que de Steve
        let communs = a.communs(&a.liste(ALEX).2);
        assert_eq!(communs.get(STEVE), Some(&vec![NOTCH.to_string()]));
        assert_eq!(communs.get(NOTCH), Some(&vec![STEVE.to_string()]));
        assert_eq!(communs.len(), 2);
        // Jeb, qu'Alex ne connaît pas, n'apparaît nulle part
        assert!(communs.values().all(|l| !l.contains(&JEB.to_string())));
        assert!(a.communs(&a.liste(JEB).2).is_empty());
    }
}
