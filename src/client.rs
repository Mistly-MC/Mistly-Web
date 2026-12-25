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
//! Réseau de Mistly Client (le mod en jeu du launcher) : qui joue avec Mistly en ce moment, et
//! avec quel cosmétique Mistly, pour que les joueurs Mistly se reconnaissent en jeu (nuage dans la
//! liste des joueurs et le chat, cape et élytres Mistly).
//!
//! - `POST /api/client/login` : le jeu prouve son compte comme auprès d'un serveur Minecraft. Il
//!   « rejoint » un identifiant de serveur tiré au hasard auprès de Mojang (`joinServer`), le site
//!   le vérifie chez Mojang (`hasJoined`) et rend un jeton. Personne ne peut donc se faire passer
//!   pour un autre, et le jeton Minecraft du joueur ne quitte jamais son jeu.
//! - `POST /api/client/login/mistid` : la même chose pour un compte Minecraft hors ligne rattaché
//!   à un Mist ID (id.mistly.cc), prouvé par un jeton d'accès signé par Mistly ID (`mistid.rs`).
//! - `POST /api/client/presence` (jeton) : signe de vie toutes les minutes, avec ce qui est porté
//!   (dans le dos : cape ou élytres ; sur la tête : chapeau ; les ailes et leur couleur ; le
//!   familier, son épaule et le pseudo du joueur dont il porte le skin).
//! - `POST /api/client/players` (jeton) : parmi ces joueurs (ceux du serveur où l'on joue),
//!   lesquels sont en ligne avec Mistly, et que portent-ils.
//! - `POST /api/client/emote` (jeton) : l'emote que le joueur lance (ou arrête) en jeu.
//! - `POST /api/client/emotes` (jeton) : parmi ces joueurs, lesquels jouent une emote, et depuis quand.
//! - `GET /api/client/early/{uuid}` : ce compte a-t-il droit à la cape early player ?
//! - `GET /api/server/mistly/{uuid}` (clé de serveur) : ce joueur est-il en jeu avec Mistly
//!   Client ? Pour un serveur qui n'accepte que les joueurs Mistly (voir `ClesServeurs`).
//!
//! - `GET /api/client/cosmetics/{uuid}` : les cosmétiques que ce compte peut porter.
//! - `/api/client/friends…` (jeton) : les demandes d'ami, voir `amis.rs`.
//!
//! Qui peut porter quoi (cape early player réservée aux premiers joueurs, cosmétiques donnés ou
//! retirés, comptes bannis) se décide dans le registre des joueurs (`registre.rs`), modifiable
//! depuis le tableau de bord. Le reste est en mémoire : les listes de joueurs demandées ne sont pas
//! gardées, aucune adresse IP n'est conservée (elle ne sert qu'à limiter le débit, une minute).

use axum::Json;
use axum::extract::{Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use rand::Rng;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::registre::{CATALOGUE, Place, Registre};

/// Un joueur compte comme en ligne tant que son dernier signe date de moins de 3 minutes.
const EN_LIGNE: Duration = Duration::from_secs(180);
/// Un jeton sert tant qu'il donne des signes de vie ; sans signe pendant ce temps, il est oublié
/// (le jeu se reconnecte alors tout seul).
const JETON_INACTIF: Duration = Duration::from_secs(3600);
/// Requêtes acceptées par adresse et par minute (plusieurs joueurs derrière la même box). La page
/// Amis ouverte en fait environ 30 par minute (liste toutes les 5 s, conversation toutes les 4 s).
const MAX_PAR_MINUTE: u32 = 600;
/// Connexions par adresse et par minute : chacune interroge Mojang.
const MAX_LOGIN_PAR_MINUTE: u32 = 12;
/// Joueurs demandés par requête.
const MAX_UUIDS: usize = 100;
/// Au-delà, les jetons inactifs sont oubliés, puis les nouvelles connexions refusées (protection mémoire).
const MAX_JETONS: usize = 200_000;
/// Jetons valides en même temps pour un compte (jeu, launcher, autre PC…).
const JETONS_PAR_COMPTE: usize = 4;
/// La cape des premiers joueurs.
const EARLY_CAPE: &str = "early_cape";
/// Couleurs des ailes de brume (la première, celle de Mistly, par défaut).
const TEINTES: &[&str] = &["misty", "crimson", "amethyst", "jade", "gold", "shadow", "snow"];
/// Épaules où s'assoit le familier.
const EPAULES: &[&str] = &["left", "right"];
/// Emotes de Mistly Client (celles de la roue).
const EMOTES: &[&str] = &["wave", "clap", "dance", "cheer", "facepalm", "hug", "piggyback", "carry"];
/// Emotes à deux : elles nomment l'autre joueur (« piggyback » : monter sur son dos, « carry » : le
/// porter, une fois la demande acceptée dans son jeu).
const EMOTES_A_DEUX: &[&str] = &["piggyback", "carry"];
/// Une emote jouée plus longtemps est oubliée (elle tourne en boucle tant que le joueur ne bouge pas).
const EMOTE_MAX: Duration = Duration::from_secs(600);
/// Pages du launcher qu'un ami peut voir (« Dans le launcher · Serveurs »).
const PAGES_LAUNCHER: &[&str] = &["home", "skin", "profiles", "discover", "servers", "friends", "notes", "settings"];

struct Jeton {
    /// UUID du compte, 32 chiffres hexadécimaux en minuscules
    uuid: String,
    vu: Instant,
}

struct Joueur {
    vu: Instant,
    /// Début de la session en cours (premier signe de vie)
    depuis: Instant,
    cosmetique: &'static str,
    chapeau: &'static str,
    extras: Extras,
    /// Pseudo Minecraft du joueur dont le familier porte le skin (vide : celui du joueur)
    peau_familier: String,
    /// Où il joue (serveur, menus, solo…) et s'il se montre aux joueurs du même serveur
    lieu: Lieu,
}

/// Où joue un joueur en jeu, d'après son signe de vie.
#[derive(Clone, Debug, PartialEq)]
pub struct Lieu {
    /// Adresse du serveur, telle qu'il l'a tapée (vide : pas sur un serveur, ou il la cache)
    pub serveur: String,
    /// `menu`, `singleplayer`, `lan`, `server` ou `hidden` (sur un serveur qu'il cache) ; vide :
    /// un jeu plus ancien qui ne le dit pas
    pub activite: &'static str,
    /// Il apparaît chez les joueurs Mistly du même serveur
    pub visible: bool,
}

impl Lieu {
    /// Depuis le corps d'un signe de vie : `server`, `activity` et `nearby`.
    fn depuis(corps: &Value) -> Self {
        let activite = match corps["activity"].as_str() {
            Some("menu") => "menu",
            Some("singleplayer") => "singleplayer",
            Some("lan") => "lan",
            Some("server") => "server",
            Some("hidden") => "hidden",
            _ => "",
        };
        // une adresse ne compte que sur un serveur (ou d'un jeu qui ne dit pas où il est)
        let serveur = if matches!(activite, "" | "server") { adresse_serveur(corps["server"].as_str()) } else { String::new() };
        Self { serveur, activite, visible: corps["nearby"].as_bool().unwrap_or(true) }
    }

    /// Nulle part : pas de serveur.
    #[cfg(test)]
    fn aucun() -> Self {
        Self { serveur: String::new(), activite: "", visible: true }
    }
}

/// L'adresse d'un serveur envoyée par le jeu : minuscules, lettres, chiffres, `.-_:`, 64 au plus ;
/// sinon vide (en solo, cachée, ou mal formée).
pub fn adresse_serveur(texte: Option<&str>) -> String {
    let a = texte.unwrap_or("").trim().trim_end_matches('.').to_ascii_lowercase();
    let valide = (1..=64).contains(&a.len()) && a.bytes().all(|b| b.is_ascii_alphanumeric() || b".-_:".contains(&b)) && a.contains('.');
    if valide { a } else { String::new() }
}

/// Le réseau d'un serveur : son domaine sans sous-domaine ni port (`mc.hypixel.net:25565` →
/// `hypixel.net`), pour que le lobby et les mini-jeux d'un même réseau comptent ensemble. Une IP
/// reste telle quelle (sans le port). Vide : pas de serveur.
pub fn reseau(adresse: &str) -> String {
    let hote = adresse.rsplit_once(':').filter(|(_, p)| p.bytes().all(|b| b.is_ascii_digit())).map_or(adresse, |(h, _)| h);
    if hote.is_empty() || hote.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return hote.to_string();
    }
    let parts: Vec<&str> = hote.split('.').filter(|p| !p.is_empty()).collect();
    // co.uk, com.br… : le domaine a alors trois parties
    let n = if parts.len() >= 3 && parts[parts.len() - 1].len() == 2 && ["co", "com", "net", "org"].contains(&parts[parts.len() - 2]) { 3 } else { 2 };
    parts[parts.len().saturating_sub(n)..].join(".")
}

/// Un pseudo Minecraft valide (1 à 16 lettres, chiffres ou `_`), sinon vide.
fn pseudo(texte: Option<&str>) -> String {
    texte.filter(|n| (1..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')).unwrap_or("").to_string()
}

/// Ce qui se porte en plus de la cape et du chapeau : les ailes (et leur couleur), le familier
/// (et l'épaule où il s'assoit). Vide : rien.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Extras {
    pub ailes: &'static str,
    pub teinte: &'static str,
    pub familier: &'static str,
    pub epaule: &'static str,
}

impl Extras {
    /// Depuis le corps d'un signe de vie : seuls les cosmétiques et réglages connus sont gardés.
    fn depuis(corps: &Value) -> Self {
        let ailes = connu(corps["wings"].as_str(), Place::Ailes);
        let familier = connu(corps["pet"].as_str(), Place::Familier);
        Self {
            ailes,
            teinte: if ailes.is_empty() { "" } else { parmi(corps["wingsTint"].as_str(), TEINTES) },
            familier,
            epaule: if familier.is_empty() { "" } else { parmi(corps["petSide"].as_str(), EPAULES) },
        }
    }

    /// Sans ce que ce compte n'a pas le droit de porter.
    fn permis(self, registre: &Registre, uuid: &str) -> Self {
        let ailes = registre.peut_porter(uuid, self.ailes);
        let familier = registre.peut_porter(uuid, self.familier);
        Self {
            ailes: if ailes { self.ailes } else { "" },
            teinte: if ailes { self.teinte } else { "" },
            familier: if familier { self.familier } else { "" },
            epaule: if familier { self.epaule } else { "" },
        }
    }

    /// Porte-t-il ce cosmétique ?
    pub fn porte(self, id: &str) -> bool {
        !id.is_empty() && (self.ailes == id || self.familier == id)
    }
}

/// Une valeur de cette liste (sinon : la première).
fn parmi(texte: Option<&str>, liste: &[&'static str]) -> &'static str {
    liste.iter().find(|v| Some(**v) == texte).copied().unwrap_or(liste[0])
}

/// Un joueur en ligne, pour le tableau de bord.
pub struct EnLigne {
    pub uuid: String,
    pub cosmetique: &'static str,
    pub chapeau: &'static str,
    pub extras: Extras,
    /// Secondes depuis le début de la session
    pub depuis: u64,
}

/// Un launcher Mistly ouvert.
struct Launcher {
    vu: Instant,
    page: &'static str,
    debut: Instant,
}

/// Un joueur dont seul le launcher est ouvert, pour le tableau de bord.
pub struct DansLauncher {
    pub uuid: String,
    pub page: &'static str,
    /// Secondes depuis l'ouverture
    pub depuis: u64,
}

pub struct Client {
    /// Service de session de Mojang (`MOJANG_SESSION` pour les tests).
    mojang: String,
    /// jeton → compte
    jetons: Mutex<HashMap<String, Jeton>>,
    /// UUID → joueur en ligne
    joueurs: Mutex<HashMap<String, Joueur>>,
    /// UUID → (dernier signe, page) des joueurs dont le launcher Mistly est ouvert. À part des
    /// joueurs en jeu : le mod n'y voit pas de joueur Mistly (badge, cosmétiques).
    launchers: Mutex<HashMap<String, Launcher>>,
    /// UUID → emote jouée en ce moment
    emotes: Mutex<HashMap<String, EmoteJouee>>,
    /// Clés des serveurs qui peuvent demander si un joueur est en jeu avec Mistly.
    serveurs: ClesServeurs,
    /// (adresse, sorte de requête) → (début de la minute, compte), seulement pour limiter le débit
    debits: Mutex<HashMap<(String, bool), (Instant, u32)>>,
}

/// Une emote en cours : laquelle, depuis quand, et avec qui (emotes à deux).
#[derive(Clone, Debug, PartialEq)]
struct EmoteJouee {
    id: &'static str,
    debut: Instant,
    avec: Option<String>,
}

impl Client {
    pub fn new() -> Self {
        Self {
            mojang: std::env::var("MOJANG_SESSION").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "https://sessionserver.mojang.com".into()),
            jetons: Mutex::default(),
            joueurs: Mutex::default(),
            launchers: Mutex::default(),
            emotes: Mutex::default(),
            serveurs: ClesServeurs::depuis(&std::env::var("MISTLY_SERVER_KEYS").unwrap_or_default()),
            debits: Mutex::default(),
        }
    }

    /// Ce joueur est-il en jeu avec Mistly Client en ce moment (et pas banni) ?
    fn en_jeu(&self, registre: &Registre, uuid: &str) -> bool {
        !registre.banni(uuid) && self.joueurs.lock().unwrap().get(uuid).is_some_and(|j| j.vu.elapsed() < EN_LIGNE)
    }

    fn autorise(&self, adresse: &str, login: bool) -> bool {
        let mut d = self.debits.lock().unwrap();
        if d.len() > 50_000 {
            d.retain(|_, (debut, _)| debut.elapsed() < Duration::from_secs(60));
        }
        let e = d.entry((adresse.to_string(), login)).or_insert((Instant::now(), 0));
        if e.0.elapsed() >= Duration::from_secs(60) {
            *e = (Instant::now(), 0);
        }
        e.1 += 1;
        e.1 <= if login { MAX_LOGIN_PAR_MINUTE } else { MAX_PAR_MINUTE }
    }

    /// Limite de débit des requêtes avec jeton (pour les autres modules de l'API, comme les amis).
    pub fn autorise_public(&self, adresse: &str) -> bool {
        self.autorise(adresse, false)
    }

    /// Compte du jeton présenté (`Authorization: Bearer …`), pour les autres modules de l'API.
    pub fn compte_public(&self, entetes: &HeaderMap) -> Option<String> {
        self.compte(entetes)
    }

    /// Nouveau jeton pour ce compte. Les plus récents des autres restent valides (le jeu et le
    /// launcher, ou deux PC, se connectent chacun de leur côté : sans ça, chaque connexion coupait
    /// l'autre, qui se reconnectait à son tour, et le joueur paraissait hors ligne entre les deux).
    fn ouvrir(&self, uuid: &str) -> Option<String> {
        let mut jetons = self.jetons.lock().unwrap();
        let mut siens: Vec<(String, Instant)> = jetons.iter().filter(|(_, j)| j.uuid == uuid).map(|(k, j)| (k.clone(), j.vu)).collect();
        if siens.len() >= JETONS_PAR_COMPTE {
            siens.sort_by_key(|(_, vu)| std::cmp::Reverse(*vu));
            for (k, _) in siens.into_iter().skip(JETONS_PAR_COMPTE - 1) {
                jetons.remove(&k);
            }
        }
        if jetons.len() >= MAX_JETONS {
            jetons.retain(|_, j| j.vu.elapsed() < JETON_INACTIF);
            if jetons.len() >= MAX_JETONS {
                return None;
            }
        }
        let mut octets = [0u8; 32];
        rand::rng().fill(&mut octets);
        let jeton: String = octets.iter().map(|o| format!("{o:02x}")).collect();
        jetons.insert(jeton.clone(), Jeton { uuid: uuid.to_string(), vu: Instant::now() });
        Some(jeton)
    }

    /// Compte du jeton présenté (`Authorization: Bearer …`), s'il est encore connu.
    fn compte(&self, entetes: &HeaderMap) -> Option<String> {
        let jeton = entetes.get(header::AUTHORIZATION)?.to_str().ok()?.strip_prefix("Bearer ")?;
        let mut jetons = self.jetons.lock().unwrap();
        let j = jetons.get_mut(jeton).filter(|j| j.vu.elapsed() < JETON_INACTIF)?;
        j.vu = Instant::now();
        Some(j.uuid.clone())
    }

    /// Signe de vie sans ailes ni familier.
    #[cfg(test)]
    fn signe(&self, registre: &Registre, uuid: String, cosmetique: &'static str, chapeau: &'static str) {
        self.signe_tenue(registre, uuid, (cosmetique, chapeau), Extras::default(), String::new(), Lieu::aucun());
    }

    /// Signe de vie : seuls les cosmétiques que ce compte a le droit de porter sont relayés.
    /// `tenue` : le cosmétique du dos et le chapeau.
    fn signe_tenue(&self, registre: &Registre, uuid: String, tenue: (&'static str, &'static str), extras: Extras, peau_familier: String, lieu: Lieu) {
        let (cosmetique, chapeau) = tenue;
        let extras = extras.permis(registre, &uuid);
        let peau_familier = if extras.familier.is_empty() { String::new() } else { peau_familier };
        let cosmetique = if registre.peut_porter(&uuid, cosmetique) { cosmetique } else { "" };
        let chapeau = if registre.peut_porter(&uuid, chapeau) { chapeau } else { "" };
        registre.vu(&uuid);
        // un serveur partenaire donne sa cape à qui y joue
        registre.rejoint(&uuid, &reseau(&lieu.serveur));
        let mut joueurs = self.joueurs.lock().unwrap();
        if joueurs.len() > MAX_JETONS {
            joueurs.retain(|_, j| j.vu.elapsed() < EN_LIGNE);
        }
        let depuis = joueurs.get(&uuid).filter(|j| j.vu.elapsed() < EN_LIGNE).map_or_else(Instant::now, |j| j.depuis);
        joueurs.insert(uuid, Joueur { vu: Instant::now(), depuis, cosmetique, chapeau, extras, peau_familier, lieu });
    }

    /// Déconnecte ce compte du réseau Mistly : son jeton ne sert plus et il n'est plus en ligne.
    /// Le jeu se reconnecte tout seul, sauf si le compte est banni.
    pub fn expulser(&self, uuid: &str) {
        self.jetons.lock().unwrap().retain(|_, j| j.uuid != uuid);
        self.quitte(uuid);
        self.launcher_ferme(uuid);
    }

    /// Le cosmétique porté par un joueur en ligne ne lui est plus permis : on l'enlève tout de suite.
    pub fn reverifier(&self, registre: &Registre, uuid: &str) {
        if let Some(j) = self.joueurs.lock().unwrap().get_mut(uuid) {
            if !registre.peut_porter(uuid, j.cosmetique) {
                j.cosmetique = "";
            }
            if !registre.peut_porter(uuid, j.chapeau) {
                j.chapeau = "";
            }
            j.extras = j.extras.permis(registre, uuid);
            if j.extras.familier.is_empty() {
                j.peau_familier.clear();
            }
        }
    }

    /// Les joueurs en ligne avec Mistly Client, les plus récemment arrivés d'abord.
    pub fn liste_en_ligne(&self) -> Vec<EnLigne> {
        let joueurs = self.joueurs.lock().unwrap();
        let mut liste: Vec<EnLigne> = joueurs
            .iter()
            .filter(|(_, j)| j.vu.elapsed() < EN_LIGNE)
            .map(|(u, j)| EnLigne { uuid: u.clone(), cosmetique: j.cosmetique, chapeau: j.chapeau, extras: j.extras, depuis: j.depuis.elapsed().as_secs() })
            .collect();
        liste.sort_by_key(|j| j.depuis);
        liste
    }

    /// Les joueurs dont seul le launcher Mistly est ouvert (pas en jeu avec Mistly Client).
    pub fn liste_launchers(&self) -> Vec<DansLauncher> {
        let joueurs = self.joueurs.lock().unwrap();
        let l = self.launchers.lock().unwrap();
        let mut liste: Vec<DansLauncher> = l
            .iter()
            .filter(|(u, x)| x.vu.elapsed() < EN_LIGNE && !joueurs.get(*u).is_some_and(|j| j.vu.elapsed() < EN_LIGNE))
            .map(|(u, x)| DansLauncher { uuid: u.clone(), page: x.page, depuis: x.debut.elapsed().as_secs() })
            .collect();
        liste.sort_by_key(|j| j.depuis);
        liste
    }

    fn quitte(&self, uuid: &str) {
        self.joueurs.lock().unwrap().remove(uuid);
        self.emotes.lock().unwrap().remove(uuid);
    }

    /// Le joueur lance cette emote (vide : il l'arrête). `avec` : l'autre joueur d'une emote à
    /// deux (obligatoire pour elles, ignoré pour les autres).
    fn lance_emote(&self, uuid: String, emote: &str, avec: Option<&str>) {
        let mut e = self.emotes.lock().unwrap();
        if e.len() > MAX_JETONS {
            e.retain(|_, j| j.debut.elapsed() < EMOTE_MAX);
        }
        let id = EMOTES.iter().find(|id| **id == emote).copied();
        let avec = match id {
            Some(id) if EMOTES_A_DEUX.contains(&id) => match avec.and_then(uuid_normalise).filter(|a| *a != uuid) {
                Some(a) => Some(a),
                // une emote à deux sans l'autre joueur : arrêtée
                None => {
                    e.remove(&uuid);
                    return;
                }
            },
            _ => None,
        };
        match id {
            Some(id) => {
                // la même emote relancée (avec le même joueur) garde son début
                if e.get(&uuid).map(|j| (j.id, j.avec.as_deref())) != Some((id, avec.as_deref())) {
                    e.insert(uuid, EmoteJouee { id, debut: Instant::now(), avec });
                }
            }
            None => {
                e.remove(&uuid);
            }
        }
    }

    /// Parmi ces UUID, ceux en ligne qui jouent une emote :
    /// `{ "<uuid avec tirets>": { "emote": "wave", "age": <millisecondes depuis son début> } }`, et
    /// `"with": "<uuid avec tirets>"` pour une emote à deux.
    fn emotes_de(&self, uuids: &[String]) -> Map<String, Value> {
        let joueurs = self.joueurs.lock().unwrap();
        let emotes = self.emotes.lock().unwrap();
        uuids
            .iter()
            .filter(|u| joueurs.get(*u).is_some_and(|j| j.vu.elapsed() < EN_LIGNE))
            .filter_map(|u| {
                let j = emotes.get(u).filter(|j| j.debut.elapsed() < EMOTE_MAX)?;
                let mut v = json!({ "emote": j.id, "age": j.debut.elapsed().as_millis() as u64 });
                if let Some(avec) = &j.avec {
                    v["with"] = Value::String(avec_tirets(avec));
                }
                Some((avec_tirets(u), v))
            })
            .collect()
    }

    /// Signe de vie du launcher Mistly : la page ouverte.
    fn signe_launcher(&self, registre: &Registre, uuid: String, page: &'static str) {
        registre.vu(&uuid);
        let mut l = self.launchers.lock().unwrap();
        if l.len() > MAX_JETONS {
            l.retain(|_, x| x.vu.elapsed() < EN_LIGNE);
        }
        let maintenant = Instant::now();
        let e = l.entry(uuid).or_insert(Launcher { vu: maintenant, page, debut: maintenant });
        if e.vu.elapsed() >= EN_LIGNE {
            e.debut = maintenant;
        }
        e.vu = maintenant;
        e.page = page;
    }

    fn launcher_ferme(&self, uuid: &str) {
        self.launchers.lock().unwrap().remove(uuid);
    }

    /// Parmi ces UUID, ceux dont seul le launcher est ouvert (pas en jeu) : `{ "<uuid>": "<page>" }`.
    fn dans_le_launcher(&self, uuids: &[String], en_jeu: &Map<String, Value>) -> Map<String, Value> {
        let l = self.launchers.lock().unwrap();
        uuids
            .iter()
            .filter_map(|u| {
                let x = l.get(u).filter(|x| x.vu.elapsed() < EN_LIGNE)?;
                let cle = avec_tirets(u);
                (!en_jeu.contains_key(&cle)).then(|| (cle, json!(x.page)))
            })
            .collect()
    }

    /// Où joue ce joueur s'il est en jeu : (où il est ; secondes depuis le début de sa session).
    /// `None` : pas en jeu.
    pub fn en_jeu_sur(&self, uuid: &str) -> Option<(Lieu, u64)> {
        let joueurs = self.joueurs.lock().unwrap();
        joueurs.get(uuid).filter(|j| j.vu.elapsed() < EN_LIGNE).map(|j| (j.lieu.clone(), j.depuis.elapsed().as_secs()))
    }

    /// La page du launcher ouverte par ce joueur, s'il n'a que le launcher d'ouvert.
    pub fn page_launcher(&self, uuid: &str) -> Option<&'static str> {
        self.launchers.lock().unwrap().get(uuid).filter(|l| l.vu.elapsed() < EN_LIGNE).map(|l| l.page)
    }

    /// Les joueurs en jeu avec Mistly sur le même réseau que ce joueur (sauf lui), 50 au plus, parmi
    /// ceux qui se montrent ; aucun s'il est en solo ou cache son serveur.
    pub fn meme_reseau(&self, moi: &str) -> Vec<String> {
        let joueurs = self.joueurs.lock().unwrap();
        let Some(mien) = joueurs.get(moi).filter(|j| j.vu.elapsed() < EN_LIGNE).map(|j| reseau(&j.lieu.serveur)) else {
            return Vec::new();
        };
        if mien.is_empty() {
            return Vec::new();
        }
        let mut autres: Vec<String> = joueurs
            .iter()
            .filter(|(u, j)| *u != moi && j.vu.elapsed() < EN_LIGNE && j.lieu.visible && reseau(&j.lieu.serveur) == mien)
            .map(|(u, _)| u.clone())
            .collect();
        autres.sort();
        autres.truncate(50);
        autres
    }

    /// Parmi ces UUID, ceux qui sont en ligne avec Mistly :
    /// `{ "<uuid avec tirets>": { "cosmetic": "…", "hat": "…", "wings": "…", "wingsTint": "…", "pet": "…", "petSide": "…", "petSkin": "…" } }`.
    fn en_ligne(&self, uuids: &[String]) -> Map<String, Value> {
        let joueurs = self.joueurs.lock().unwrap();
        uuids
            .iter()
            .filter_map(|u| {
                let j = joueurs.get(u).filter(|j| j.vu.elapsed() < EN_LIGNE)?;
                let e = j.extras;
                Some((
                    avec_tirets(u),
                    json!({ "cosmetic": j.cosmetique, "hat": j.chapeau, "wings": e.ailes, "wingsTint": e.teinte, "pet": e.familier, "petSide": e.epaule, "petSkin": j.peau_familier }),
                ))
            })
            .collect()
    }
}

/// Clés des serveurs Minecraft partenaires, lues dans `MISTLY_SERVER_KEYS` :
/// `nom=clé,autre=clé` (une clé par serveur, 24 caractères ou plus, pour pouvoir en retirer une
/// sans toucher aux autres). Seule l'empreinte SHA-256 de chaque clé est gardée, et la comparaison
/// se fait sur l'empreinte : le temps de réponse ne dit rien de la clé.
#[derive(Default)]
struct ClesServeurs(Vec<(String, [u8; 32])>);

impl ClesServeurs {
    fn depuis(texte: &str) -> Self {
        Self(
            texte
                .split(',')
                .filter_map(|e| {
                    let (nom, cle) = e.trim().split_once('=')?;
                    let (nom, cle) = (nom.trim(), cle.trim());
                    if nom.is_empty() || cle.chars().count() < 24 {
                        eprintln!("MISTLY_SERVER_KEYS : entrée ignorée (nom vide ou clé de moins de 24 caractères)");
                        return None;
                    }
                    Some((nom.to_string(), empreinte(cle)))
                })
                .collect(),
        )
    }

    /// Le nom du serveur dont c'est la clé.
    fn serveur(&self, cle: &str) -> Option<&str> {
        let e = empreinte(cle);
        self.0.iter().find(|(_, x)| *x == e).map(|(nom, _)| nom.as_str())
    }
}

fn empreinte(cle: &str) -> [u8; 32] {
    use sha2::Digest;
    sha2::Sha256::digest(cle.as_bytes()).into()
}

/// UUID écrit avec ou sans tirets → 32 chiffres hexadécimaux en minuscules.
pub fn uuid_normalise(texte: &str) -> Option<String> {
    let hex: String = texte.chars().filter(|c| *c != '-').collect::<String>().to_ascii_lowercase();
    (hex.len() == 32 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

pub fn avec_tirets(hex: &str) -> String {
    format!("{}-{}-{}-{}-{}", &hex[..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..])
}

/// Un identifiant de cosmétique du catalogue, porté à cette place (sinon : rien).
fn connu(texte: Option<&str>, place: Place) -> &'static str {
    CATALOGUE.iter().find(|c| c.place == place && Some(c.id) == texte).map_or("", |c| c.id)
}

fn cosmetique_connu(texte: Option<&str>) -> &'static str {
    connu(texte, Place::Dos)
}

fn chapeau_connu(texte: Option<&str>) -> &'static str {
    connu(texte, Place::Tete)
}

fn erreur(code: StatusCode, message: &str) -> Response {
    (code, Json(json!({ "error": message }))).into_response()
}

/// `POST /api/client/login` : `{ "name": "<pseudo>", "serverId": "<40 chiffres hexadécimaux>" }`
/// → `{ "token": "…", "uuid": "…", "early": true }`. 403 si Mojang ne confirme pas ce compte.
pub async fn login(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), true) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let nom = corps["name"].as_str().filter(|n| (1..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let serveur = corps["serverId"].as_str().filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()));
    let (Some(nom), Some(serveur)) = (nom, serveur) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };

    let url = format!("{}/session/minecraft/hasJoined?username={nom}&serverId={serveur}", c.mojang);
    let reponse = match state.github.http().get(url).timeout(Duration::from_secs(10)).send().await {
        Ok(r) => r,
        Err(_) => return erreur(StatusCode::BAD_GATEWAY, "mojang unreachable"),
    };
    // 204 : Mojang ne connaît pas cette connexion (compte hors ligne, ou mauvais pseudo)
    if reponse.status() != reqwest::StatusCode::OK {
        return erreur(StatusCode::FORBIDDEN, "not verified");
    }
    let profil: Value = reponse.json().await.unwrap_or(Value::Null);
    let Some(uuid) = profil["id"].as_str().and_then(uuid_normalise) else {
        return erreur(StatusCode::BAD_GATEWAY, "bad mojang answer");
    };
    let nom = profil["name"].as_str().unwrap_or(nom);
    if !state.registre.connexion(&uuid, nom) {
        return erreur(StatusCode::FORBIDDEN, "banned");
    }
    match c.ouvrir(&uuid) {
        Some(jeton) => Json(json!({
            "token": jeton,
            "uuid": avec_tirets(&uuid),
            "early": state.registre.peut_porter(&uuid, EARLY_CAPE),
            "cosmetics": state.registre.permis(&uuid),
            "outfit": state.registre.tenue(&uuid),
        }))
        .into_response(),
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// `GET /api/mistid/cosmetics?name=<pseudo>` (`Authorization: Bearer <jeton d'accès Mist ID>`) :
/// pour la page du compte sur id.mistly.cc, les cosmétiques d'un compte Minecraft rattaché au
/// Mist ID (hors ligne ou premium prouvé) : le catalogue, ceux que ce compte peut porter et sa tenue.
/// Seul le titulaire du Mist ID la voit (la tenue ne sort pas autrement que par le jeu).
pub async fn cosmetiques_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap, Query(q): Query<HashMap<String, String>>) -> Response {
    if !state.client.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if !state.mistid.actif() {
        return erreur(StatusCode::NOT_FOUND, "mist id off");
    }
    let jeton = entetes.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let nom = q.get("name").map(String::as_str).filter(|n| (3..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let (Some(jeton), Some(nom)) = (jeton, nom) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let Some(uuid) = state.mistid.minecraft(jeton, nom, crate::registre::maintenant()) else {
        return erreur(StatusCode::UNAUTHORIZED, "not verified");
    };
    let place = |p: Place| match p {
        Place::Dos => "back",
        Place::Tete => "head",
        Place::Ailes => "wings",
        Place::Familier => "pet",
    };
    let catalogue: Vec<Value> = crate::registre::CATALOGUE.iter().map(|c| json!({ "id": c.id, "name": c.nom, "place": place(c.place) })).collect();
    Json(json!({
        "uuid": avec_tirets(&uuid),
        "catalogue": catalogue,
        "unlocked": state.registre.permis(&uuid),
        "disabled": state.registre.desactives(),
        "outfit": state.registre.tenue(&uuid),
    }))
    .into_response()
}

/// La tenue après avoir équipé (`porter`) ou retiré le cosmétique `id` : seule sa place change.
/// None : cosmétique inconnu, ou que ce compte ne peut pas porter.
fn tenue_changee(mut t: crate::registre::Tenue, id: &str, porter: bool, permis: bool) -> Option<crate::registre::Tenue> {
    let c = crate::registre::cosmetique(id)?;
    if porter && !permis {
        return None;
    }
    let valeur = if porter { c.id.to_string() } else { String::new() };
    let place = match c.place {
        Place::Dos => &mut t.cosmetic,
        Place::Tete => &mut t.hat,
        Place::Ailes => &mut t.wings,
        Place::Familier => &mut t.pet,
    };
    // retirer : seulement s'il est bien celui porté à cette place
    if !porter && place != c.id {
        return Some(t);
    }
    *place = valeur;
    match c.place {
        Place::Ailes if porter && t.wings_tint.is_empty() => t.wings_tint = TEINTES[0].to_string(),
        Place::Ailes if !porter => t.wings_tint.clear(),
        Place::Familier if porter && t.pet_side.is_empty() => t.pet_side = EPAULES[1].to_string(),
        Place::Familier if !porter => {
            t.pet_side.clear();
            t.pet_skin.clear();
        }
        _ => {}
    }
    Some(t)
}

/// Les réglages du familier porté, s'ils sont dans la requête : l'épaule, et le pseudo dont il prend
/// le skin (vide : celui du joueur).
fn regler_familier(t: &mut crate::registre::Tenue, corps: &Value) {
    if t.pet.is_empty() {
        return;
    }
    if let Some(cote) = EPAULES.iter().find(|e| corps["petSide"].as_str() == Some(**e)) {
        t.pet_side = cote.to_string();
    }
    if corps["petSkin"].is_string() {
        t.pet_skin = pseudo(corps["petSkin"].as_str());
    }
}

/// `POST /api/mistid/signout` (`Authorization: Bearer <jeton d'accès Mist ID>`) : depuis les
/// services connectés d'id.mistly.cc, déconnecte ce Mist ID du bug tracker de ce site.
pub async fn deconnecter_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    if !state.client.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if !state.mistid.actif() {
        return erreur(StatusCode::NOT_FOUND, "mist id off");
    }
    let jeton = entetes.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let Some(r) = jeton.and_then(|j| state.mistid.verifier(j, crate::registre::maintenant())) else {
        return erreur(StatusCode::UNAUTHORIZED, "invalid token");
    };
    let Some(sub) = r["sub"].as_str().filter(|s| !s.is_empty() && s.len() <= 64) else {
        return erreur(StatusCode::UNAUTHORIZED, "invalid token");
    };
    state.bugs.deconnecter_mistid(sub);
    StatusCode::NO_CONTENT.into_response()
}

/// `POST /api/mistid/outfit` (`Authorization: Bearer <jeton d'accès Mist ID>`) :
/// `{ "name": "<pseudo>", "id": "<cosmétique>", "equip": true|false }` → `{ "outfit": … }`. Depuis
/// la page du compte sur id.mistly.cc : équipe ou retire un cosmétique d'un compte Minecraft du
/// Mist ID. Avec le familier, `"petSide": "left"|"right"` et `"petSkin": "<pseudo>"` (facultatifs)
/// règlent son épaule et son skin. La tenue est datée comme celles du launcher : la plus récente
/// l'emporte partout.
pub async fn equiper_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    if !state.client.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if !state.mistid.actif() {
        return erreur(StatusCode::NOT_FOUND, "mist id off");
    }
    let jeton = entetes.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let nom = corps["name"].as_str().filter(|n| (3..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let (Some(jeton), Some(nom), Some(id), Some(porter)) = (jeton, nom, corps["id"].as_str(), corps["equip"].as_bool()) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let Some(uuid) = state.mistid.minecraft(jeton, nom, crate::registre::maintenant()) else {
        return erreur(StatusCode::UNAUTHORIZED, "not verified");
    };
    let permis = state.registre.peut_porter(&uuid, id) && !state.registre.desactives().contains(&id);
    let actuelle = state.registre.tenue(&uuid).unwrap_or_default();
    let Some(mut nouvelle) = tenue_changee(actuelle, id, porter, permis) else {
        return erreur(StatusCode::FORBIDDEN, "not allowed");
    };
    if porter && nouvelle.pet == id {
        regler_familier(&mut nouvelle, &corps);
    }
    state.registre.vu_sur_mist_id(&uuid, nom);
    Json(json!({ "outfit": state.registre.garder_tenue(&uuid, nouvelle) })).into_response()
}

/// `POST /api/client/login/mistid` : un compte Minecraft **hors ligne** rattaché à un Mist ID
/// (id.mistly.cc). `Authorization: Bearer <jeton d'accès Mist ID>` et `{ "name": "<pseudo>" }` :
/// le pseudo doit être dans le jeton (signé par Mistly ID, voir `mistid.rs`). Même réponse que
/// `/login`, pour l'UUID hors ligne du pseudo. Un Mist ID banni ne reçoit plus de jeton chez
/// Mistly ID ; le compte hors ligne se bannit aussi ici, comme les autres.
pub async fn login_mistid(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), true) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if !state.mistid.actif() {
        return erreur(StatusCode::NOT_FOUND, "mist id off");
    }
    let jeton = entetes.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let nom = corps["name"].as_str().filter(|n| (3..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    let (Some(jeton), Some(nom)) = (jeton, nom) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let Some(compte) = state.mistid.compte(jeton, nom, crate::registre::maintenant()) else {
        return erreur(StatusCode::UNAUTHORIZED, "not verified");
    };
    if !state.registre.connexion(&compte.uuid, &compte.pseudo) {
        return erreur(StatusCode::FORBIDDEN, "banned");
    }
    let uuid = compte.uuid;
    match c.ouvrir(&uuid) {
        Some(jeton) => Json(json!({
            "token": jeton,
            "uuid": avec_tirets(&uuid),
            "early": state.registre.peut_porter(&uuid, EARLY_CAPE),
            "cosmetics": state.registre.permis(&uuid),
            "outfit": state.registre.tenue(&uuid),
            "offline": true,
        }))
        .into_response(),
        None => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

/// `POST /api/client/presence` (jeton) : `{ "cosmetic": "misty_cape", "hat": "cloudly", "wings": "mist_wings",
/// "wingsTint": "jade", "pet": "minime", "petSide": "left", "petSkin": "Notch" }`, ou `{ "bye": true }`
/// quand le jeu se ferme. 401 si le jeton n'est plus connu : le jeu se reconnecte.
/// Le launcher envoie `{ "page": "servers" }` (page ouverte), et `{ "page": "…", "bye": true }` à sa fermeture.
pub async fn presence(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = c.compte(&entetes) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if let Some(page) = corps["page"].as_str() {
        if corps["bye"].as_bool() == Some(true) {
            c.launcher_ferme(&uuid);
        } else if let Some(page) = PAGES_LAUNCHER.iter().find(|p| **p == page) {
            c.signe_launcher(&state.registre, uuid, page);
        } else {
            return erreur(StatusCode::BAD_REQUEST, "bad request");
        }
    } else if corps["bye"].as_bool() == Some(true) {
        c.quitte(&uuid);
    } else {
        let extras = Extras::depuis(&corps);
        c.signe_tenue(
            &state.registre,
            uuid,
            (cosmetique_connu(corps["cosmetic"].as_str()), chapeau_connu(corps["hat"].as_str())),
            extras,
            pseudo(corps["petSkin"].as_str()),
            Lieu::depuis(&corps),
        );
    }
    StatusCode::NO_CONTENT.into_response()
}

/// `POST /api/client/players` (jeton) : `{ "uuids": ["…", …] }` (100 au plus)
/// → `{ "players": { "<uuid>": { "cosmetic": "misty_cape" } }, "launcher": { "<uuid>": "servers" } }` :
/// `players`, ceux en jeu avec Mistly ; `launcher`, ceux dont seul le launcher Mistly est ouvert (et sa page).
pub async fn joueurs(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if c.compte(&entetes).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(liste) = corps["uuids"].as_array().filter(|l| l.len() <= MAX_UUIDS) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let uuids: Vec<String> = liste.iter().filter_map(|u| u.as_str().and_then(uuid_normalise)).collect();
    let en_jeu = c.en_ligne(&uuids);
    let launcher = c.dans_le_launcher(&uuids, &en_jeu);
    Json(json!({ "players": en_jeu, "launcher": launcher })).into_response()
}

/// `POST /api/client/emote` (jeton) : `{ "emote": "wave" }` quand le joueur lance une emote en jeu,
/// `{ "emote": "" }` quand elle s'arrête. Une emote inconnue compte comme arrêtée. Une emote à deux
/// nomme l'autre joueur : `{ "emote": "piggyback", "with": "<uuid>" }`.
pub async fn emote(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = c.compte(&entetes) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    c.lance_emote(uuid, corps["emote"].as_str().unwrap_or(""), corps["with"].as_str());
    StatusCode::NO_CONTENT.into_response()
}

/// `POST /api/client/emotes` (jeton) : `{ "uuids": ["…", …] }` (100 au plus)
/// → `{ "emotes": { "<uuid>": { "emote": "wave", "age": 1200 } } }` : ceux qui jouent une emote, depuis
/// combien de millisecondes (le jeu la cale sur ce temps).
pub async fn emotes(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    if c.compte(&entetes).is_none() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let Some(liste) = corps["uuids"].as_array().filter(|l| l.len() <= MAX_UUIDS) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let uuids: Vec<String> = liste.iter().filter_map(|u| u.as_str().and_then(uuid_normalise)).collect();
    Json(json!({ "emotes": c.emotes_de(&uuids) })).into_response()
}

/// `GET /api/client/early/{uuid}` → `{ "early": true }` : ce compte a-t-il droit à la cape early
/// player ? (le launcher grise la cape sinon)
pub async fn early(State(state): State<Arc<AppState>>, entetes: HeaderMap, axum::extract::Path(uuid): axum::extract::Path<String>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = uuid_normalise(&uuid) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    Json(json!({ "early": state.registre.peut_porter(&uuid, EARLY_CAPE) })).into_response()
}

/// `GET /api/server/mistly/{uuid}` (`Authorization: Bearer <clé du serveur>`) →
/// `{ "mistly": true }` si ce joueur est en jeu avec Mistly Client en ce moment (connecté au
/// réseau Mistly, compte prouvé auprès de Mojang ou par un Mist ID, et pas banni). Pour un
/// serveur qui n'accepte que les joueurs Mistly : à demander à la connexion, en réessayant
/// quelques secondes (le réseau Mistly se connecte peu après le lancement du jeu).
/// 503 si aucune clé n'est configurée, 401 pour une clé absente ou fausse (limitées en débit).
pub async fn serveur_mistly(State(state): State<Arc<AppState>>, entetes: HeaderMap, axum::extract::Path(uuid): axum::extract::Path<String>) -> Response {
    let c = &state.client;
    if c.serveurs.0.is_empty() {
        return erreur(StatusCode::SERVICE_UNAVAILABLE, "no server keys");
    }
    let cle = entetes.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).map(str::trim);
    if cle.and_then(|k| c.serveurs.serveur(k)).is_none() {
        if !c.autorise(&crate::presence::adresse(&entetes), true) {
            return StatusCode::TOO_MANY_REQUESTS.into_response();
        }
        return erreur(StatusCode::UNAUTHORIZED, "bad server key");
    }
    let Some(uuid) = uuid_normalise(&uuid) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    let mut res = Json(json!({ "mistly": c.en_jeu(&state.registre, &uuid) })).into_response();
    res.headers_mut().insert(header::CACHE_CONTROL, header::HeaderValue::from_static("no-store"));
    res
}

/// `GET /api/client/cosmetics/{uuid}` → `{ "cosmetics": ["misty_cape", …] }` : ce que ce compte
/// peut porter (le launcher peut griser le reste).
pub async fn cosmetiques(State(state): State<Arc<AppState>>, entetes: HeaderMap, axum::extract::Path(uuid): axum::extract::Path<String>) -> Response {
    if !state.client.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = uuid_normalise(&uuid) else {
        return erreur(StatusCode::BAD_REQUEST, "bad request");
    };
    Json(json!({ "cosmetics": state.registre.permis(&uuid), "disabled": state.registre.desactives() })).into_response()
}

/// La tenue d'un corps de requête : seuls les cosmétiques et réglages connus sont gardés (ceux
/// que ce compte n'a pas le droit de porter aussi : ils reviennent quand ils lui sont rendus).
fn tenue_depuis(corps: &Value) -> crate::registre::Tenue {
    let extras = Extras::depuis(corps);
    crate::registre::Tenue {
        cosmetic: cosmetique_connu(corps["cosmetic"].as_str()).to_string(),
        hat: chapeau_connu(corps["hat"].as_str()).to_string(),
        wings: extras.ailes.to_string(),
        wings_tint: extras.teinte.to_string(),
        pet: extras.familier.to_string(),
        pet_side: extras.epaule.to_string(),
        pet_skin: pseudo(corps["petSkin"].as_str()),
        at: 0,
    }
}

/// `GET /api/client/outfit` (jeton) → `{ "outfit": { "cosmetic": "misty_cape", "hat": "witch_hat", …, "at": 1765… } }`
/// (`null` : aucune gardée) : la tenue de ce compte, choisie sur n'importe quel PC.
pub async fn tenue(State(state): State<Arc<AppState>>, entetes: HeaderMap) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = c.compte(&entetes) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    Json(json!({ "outfit": state.registre.tenue(&uuid) })).into_response()
}

/// `POST /api/client/outfit` (jeton) : `{ "cosmetic": …, "hat": …, "wings": …, "wingsTint": …, "pet": …,
/// "petSide": …, "petSkin": … }` → `{ "outfit": … }`, gardée et datée par le site (la plus récente l'emporte).
pub async fn changer_tenue(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let c = &state.client;
    if !c.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(uuid) = c.compte(&entetes) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let gardee = state.registre.garder_tenue(&uuid, tenue_depuis(&corps));
    Json(json!({ "outfit": gardee })).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALEX: &str = "ec561538f3fd461daff5086b22154bce";

    fn entetes(jeton: &str) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert(header::AUTHORIZATION, format!("Bearer {jeton}").parse().unwrap());
        h
    }

    #[test]
    fn tenue_changee_depuis_mist_id() {
        let t = tenue_changee(crate::registre::Tenue::default(), "witch_hat", true, true).unwrap();
        assert_eq!(t.hat, "witch_hat");
        // un autre cosmétique de la même place le remplace ; le dos ne bouge pas
        let t = tenue_changee(crate::registre::Tenue { cosmetic: "misty_cape".into(), ..t }, "bunny", true, true).unwrap();
        assert_eq!((t.hat.as_str(), t.cosmetic.as_str()), ("bunny", "misty_cape"));
        // retirer un cosmétique qui n'est pas porté ne change rien
        assert_eq!(tenue_changee(t.clone(), "witch_hat", false, true).unwrap().hat, "bunny");
        assert_eq!(tenue_changee(t.clone(), "bunny", false, true).unwrap().hat, "");
        // inconnu, ou pas le droit de le porter : refusé (retirer reste permis)
        assert!(tenue_changee(t.clone(), "<script>", true, true).is_none());
        assert!(tenue_changee(t.clone(), "mist_wings", true, false).is_none());
        assert!(tenue_changee(t.clone(), "bunny", false, false).is_some());
        let ailes = tenue_changee(t, "mist_wings", true, true).unwrap();
        assert_eq!((ailes.wings.as_str(), ailes.wings_tint.as_str()), ("mist_wings", "misty"));
    }

    #[test]
    fn familier_regle_depuis_mist_id() {
        let mut t = tenue_changee(crate::registre::Tenue::default(), "minime", true, true).unwrap();
        regler_familier(&mut t, &json!({ "petSide": "left", "petSkin": "Notch" }));
        assert_eq!((t.pet_side.as_str(), t.pet_skin.as_str()), ("left", "Notch"));
        // sans réglage dans la requête, ou inconnu : rien ne change
        regler_familier(&mut t, &json!({ "petSide": "<b>" }));
        assert_eq!((t.pet_side.as_str(), t.pet_skin.as_str()), ("left", "Notch"));
        // vide ou invalide : son propre skin
        regler_familier(&mut t, &json!({ "petSkin": "" }));
        assert_eq!(t.pet_skin, "");
        // sans familier, rien à régler
        let mut nue = crate::registre::Tenue::default();
        regler_familier(&mut nue, &json!({ "petSide": "left", "petSkin": "Notch" }));
        assert_eq!(nue, crate::registre::Tenue::default());
    }

    #[test]
    fn tenue_gardee_et_nettoyee() {
        let r = registre();
        assert_eq!(r.tenue(ALEX), None);
        let corps = json!({ "cosmetic": "misty_cape", "hat": "witch_hat", "wings": "mist_wings", "wingsTint": "jade",
            "pet": "minime", "petSide": "right", "petSkin": "Notch" });
        let gardee = r.garder_tenue(ALEX, tenue_depuis(&corps));
        assert!(gardee.at > 0);
        let t = r.tenue(ALEX).unwrap();
        assert_eq!((t.cosmetic.as_str(), t.hat.as_str(), t.wings.as_str(), t.wings_tint.as_str()), ("misty_cape", "witch_hat", "mist_wings", "jade"));
        assert_eq!((t.pet.as_str(), t.pet_side.as_str(), t.pet_skin.as_str()), ("minime", "right", "Notch"));
        // inconnu ou mal placé : rien à cette place
        let t = tenue_depuis(&json!({ "cosmetic": "witch_hat", "hat": "<script>", "petSkin": "a b" }));
        assert_eq!((t.cosmetic.as_str(), t.hat.as_str(), t.pet_skin.as_str()), ("", "", ""));
    }

    #[test]
    fn uuid_avec_ou_sans_tirets() {
        assert_eq!(uuid_normalise("EC561538-F3FD-461D-AFF5-086B22154BCE").as_deref(), Some(ALEX));
        assert_eq!(uuid_normalise(ALEX).as_deref(), Some(ALEX));
        assert_eq!(uuid_normalise("ec561538"), None);
        assert_eq!(uuid_normalise("zz561538f3fd461daff5086b22154bce"), None);
        assert_eq!(avec_tirets(ALEX), "ec561538-f3fd-461d-aff5-086b22154bce");
    }

    #[test]
    fn cosmetiques_inconnus_ignores() {
        assert_eq!(cosmetique_connu(Some("misty_cape")), "misty_cape");
        assert_eq!(cosmetique_connu(Some("<script>")), "");
        assert_eq!(cosmetique_connu(None), "");
    }

    fn registre() -> Registre {
        Registre::avec(crate::registre::Base::default(), None, None)
    }

    #[test]
    fn regroupe_les_serveurs_par_reseau() {
        assert_eq!(reseau("mc.hypixel.net"), "hypixel.net");
        assert_eq!(reseau("hypixel.net:25565"), "hypixel.net");
        assert_eq!(reseau("play.serveur.co.uk"), "serveur.co.uk");
        assert_eq!(reseau("192.168.1.20:25566"), "192.168.1.20");
        assert_eq!(adresse_serveur(Some("MC.Hypixel.NET")), "mc.hypixel.net");
        assert_eq!(adresse_serveur(Some("")), "");
        assert_eq!(adresse_serveur(Some("pas une adresse")), "");
        assert_eq!(adresse_serveur(Some("localhost")), "");
    }

    #[test]
    fn trouve_les_joueurs_du_meme_reseau() {
        const BOB: &str = "0123456789abcdef0123456789abcdef";
        const EVE: &str = "fedcba9876543210fedcba9876543210";
        let c = Client::new();
        let r = registre();
        const ZOE: &str = "00112233445566778899aabbccddeeff";
        let sur = |serveur: &str, nearby: bool| Lieu::depuis(&json!({ "activity": "server", "server": serveur, "nearby": nearby }));
        c.signe_tenue(&r, ALEX.to_string(), ("", ""), Extras::default(), String::new(), sur("mc.hypixel.net", true));
        c.signe_tenue(&r, BOB.to_string(), ("", ""), Extras::default(), String::new(), sur("play.hypixel.net:25565", true));
        c.signe_tenue(&r, EVE.to_string(), ("", ""), Extras::default(), String::new(), Lieu::depuis(&json!({ "activity": "hidden", "server": "mc.hypixel.net" })));
        c.signe_tenue(&r, ZOE.to_string(), ("", ""), Extras::default(), String::new(), sur("hypixel.net", false));
        // Zoé ne se montre pas : elle voit les autres, eux ne la voient pas
        assert_eq!(c.meme_reseau(ALEX), vec![BOB.to_string()]);
        assert_eq!(c.meme_reseau(ZOE), vec![BOB.to_string(), ALEX.to_string()]);
        // qui cache son serveur ne voit personne et n'est vu par personne ; son adresse n'est pas gardée
        assert!(c.meme_reseau(EVE).is_empty());
        assert_eq!(c.en_jeu_sur(EVE).map(|(l, _)| (l.serveur, l.activite)), Some((String::new(), "hidden")));
        assert_eq!(c.en_jeu_sur(BOB).map(|(l, _)| l.serveur), Some("play.hypixel.net:25565".to_string()));
    }

    #[test]
    fn jeton_puis_presence() {
        let c = Client::new();
        let r = registre();
        let jeton = c.ouvrir(ALEX).unwrap();
        assert_eq!(jeton.len(), 64);
        assert_eq!(c.compte(&entetes(&jeton)).as_deref(), Some(ALEX));
        assert_eq!(c.compte(&entetes("inconnu")), None);
        assert_eq!(c.compte(&HeaderMap::new()), None);

        // pas encore de signe de vie : pas en ligne
        assert!(c.en_ligne(&[ALEX.to_string()]).is_empty());
        c.signe(&r, ALEX.to_string(), "misty_cape", "cloudly");
        let en_ligne = c.en_ligne(&[ALEX.to_string(), "0".repeat(32)]);
        assert_eq!(en_ligne.len(), 1);
        assert_eq!(en_ligne["ec561538-f3fd-461d-aff5-086b22154bce"]["cosmetic"], "misty_cape");
        assert_eq!(en_ligne["ec561538-f3fd-461d-aff5-086b22154bce"]["hat"], "cloudly");
        assert_eq!(c.liste_en_ligne().len(), 1);

        c.quitte(ALEX);
        assert!(c.en_ligne(&[ALEX.to_string()]).is_empty());
    }

    #[test]
    fn cape_du_serveur_partenaire() {
        let c = Client::new();
        let r = registre();
        r.connexion(ALEX, "Alex");
        let joue = |corps: Value| c.signe_tenue(&r, ALEX.to_string(), (cosmetique_connu(corps["cosmetic"].as_str()), ""), Extras::default(), String::new(), Lieu::depuis(&corps));
        joue(json!({ "cosmetic": "shattered_cape", "server": "play.hypixel.net", "activity": "server" }));
        assert_eq!(c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"]["cosmetic"], "");
        // l'adresse telle qu'elle est tapée : majuscules, sous-domaine et port compris
        joue(json!({ "server": "Play.ShatteredSMP.net:25565", "activity": "server" }));
        assert!(r.peut_porter(ALEX, "shattered_cape"));
        // gardée ensuite, où que l'on joue
        joue(json!({ "cosmetic": "shattered_cape", "activity": "singleplayer" }));
        assert_eq!(c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"]["cosmetic"], "shattered_cape");
    }

    #[test]
    fn ailes_et_familier() {
        let c = Client::new();
        let r = registre();
        let corps = json!({ "cosmetic": "misty_cape", "hat": "bunny", "wings": "mist_wings", "wingsTint": "jade", "pet": "minime", "petSide": "right" });
        c.signe_tenue(&r, ALEX.to_string(), (cosmetique_connu(corps["cosmetic"].as_str()), chapeau_connu(corps["hat"].as_str())), Extras::depuis(&corps), pseudo(Some("Notch")), Lieu::aucun());
        let j = &c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"];
        assert_eq!(j["hat"], "bunny");
        assert_eq!(j["wings"], "mist_wings");
        assert_eq!(j["wingsTint"], "jade");
        assert_eq!(j["pet"], "minime");
        assert_eq!(j["petSide"], "right");
        assert_eq!(j["petSkin"], "Notch");
        // un pseudo impossible n'est pas relayé
        assert_eq!(pseudo(Some("<script>")), "");
        assert_eq!(pseudo(Some("un_pseudo_beaucoup_trop_long")), "");
        // couleur ou épaule inconnues : celles par défaut ; cosmétique inconnu : rien
        let e = Extras::depuis(&json!({ "wings": "mist_wings", "wingsTint": "<b>", "pet": "minime", "petSide": "up" }));
        assert_eq!((e.teinte, e.epaule), ("misty", "left"));
        let e = Extras::depuis(&json!({ "wings": "cloudly", "wingsTint": "jade", "pet": "dragon" }));
        assert_eq!(e, Extras::default());
        // retirées depuis le tableau de bord : enlevées tout de suite
        r.modifier("test", |b| {
            b.players.entry(ALEX.into()).or_default().revoked.insert("mist_wings".into());
        });
        c.reverifier(&r, ALEX);
        let j = &c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"];
        assert_eq!((j["wings"].as_str(), j["wingsTint"].as_str(), j["pet"].as_str()), (Some(""), Some(""), Some("minime")));
    }

    #[test]
    fn cles_de_serveur() {
        let k = ClesServeurs::depuis(" eco = 0123456789abcdef01234567 , court=abc, =0123456789abcdef01234567,autre=zyxwvutsrqponmlkjihgfedcba");
        assert_eq!(k.0.len(), 2);
        assert_eq!(k.serveur("0123456789abcdef01234567"), Some("eco"));
        assert_eq!(k.serveur("zyxwvutsrqponmlkjihgfedcba"), Some("autre"));
        assert_eq!(k.serveur("abc"), None);
        assert_eq!(k.serveur(""), None);
        assert!(ClesServeurs::depuis("").0.is_empty());
    }

    #[test]
    fn en_jeu_avec_mistly() {
        let c = Client::new();
        let r = registre();
        assert!(!c.en_jeu(&r, ALEX));
        c.signe(&r, ALEX.to_string(), "", "");
        assert!(c.en_jeu(&r, ALEX));
        c.joueurs.lock().unwrap().get_mut(ALEX).unwrap().vu = Instant::now() - EN_LIGNE;
        assert!(!c.en_jeu(&r, ALEX));
    }

    #[test]
    fn emotes_relayees() {
        let c = Client::new();
        let r = registre();
        let cle = "ec561538-f3fd-461d-aff5-086b22154bce";
        // pas en ligne : son emote n'est pas relayée
        c.lance_emote(ALEX.to_string(), "wave", None);
        assert!(c.emotes_de(&[ALEX.to_string()]).is_empty());
        c.signe(&r, ALEX.to_string(), "", "");
        assert_eq!(c.emotes_de(&[ALEX.to_string()])[cle]["emote"], "wave");
        // la même relancée garde son début ; une autre la remplace
        let avant = c.emotes.lock().unwrap()[ALEX].debut;
        c.lance_emote(ALEX.to_string(), "wave", None);
        assert_eq!(c.emotes.lock().unwrap()[ALEX].debut, avant);
        c.lance_emote(ALEX.to_string(), "dance", None);
        assert_eq!(c.emotes_de(&[ALEX.to_string()])[cle]["emote"], "dance");
        // arrêtée, ou inconnue : plus d'emote
        c.lance_emote(ALEX.to_string(), "", None);
        assert!(c.emotes_de(&[ALEX.to_string()]).is_empty());
        c.lance_emote(ALEX.to_string(), "dance", None);
        c.lance_emote(ALEX.to_string(), "<b>", None);
        assert!(c.emotes_de(&[ALEX.to_string()]).is_empty());
        // le jeu fermé : oubliée
        c.lance_emote(ALEX.to_string(), "hug", None);
        c.quitte(ALEX);
        assert!(c.emotes.lock().unwrap().is_empty());
        // à deux : l'autre joueur est relayé ; sans lui (ou soi-même), l'emote est arrêtée
        c.signe(&r, ALEX.to_string(), "", "");
        let steve = "8667ba71-b85a-4004-af54-457a9734eed7";
        c.lance_emote(ALEX.to_string(), "piggyback", Some(steve));
        assert_eq!(c.emotes_de(&[ALEX.to_string()])[cle]["with"], steve);
        c.lance_emote(ALEX.to_string(), "carry", None);
        assert!(c.emotes_de(&[ALEX.to_string()]).is_empty());
        c.lance_emote(ALEX.to_string(), "carry", Some(cle));
        assert!(c.emotes_de(&[ALEX.to_string()]).is_empty());
        // une emote seule n'a pas d'autre joueur
        c.lance_emote(ALEX.to_string(), "wave", Some(steve));
        assert!(c.emotes_de(&[ALEX.to_string()])[cle].get("with").is_none());
    }

    #[test]
    fn chapeaux_inconnus_ignores() {
        assert_eq!(chapeau_connu(Some("cloudly")), "cloudly");
        assert_eq!(chapeau_connu(Some("misty_cape")), "");
        assert_eq!(cosmetique_connu(Some("cloudly")), "");
    }

    #[test]
    fn seuls_les_cosmetiques_permis_passent() {
        let c = Client::new();
        let r = Registre::avec(crate::registre::Base::default(), None, crate::registre::date_unix("2026-01-01"));
        // cape early réservée aux premiers joueurs (règle du tableau de bord) : pas vu avant la date
        r.modifier("règle", |b| {
            b.cosmetics.insert(EARLY_CAPE.into(), crate::registre::Regle::Early);
        });
        c.signe(&r, ALEX.to_string(), EARLY_CAPE, "");
        assert_eq!(c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"]["cosmetic"], "");
        // donnée depuis le tableau de bord : elle passe
        r.modifier("test", |b| {
            b.players.entry(ALEX.into()).or_default().granted.insert(EARLY_CAPE.into());
        });
        c.signe(&r, ALEX.to_string(), EARLY_CAPE, "cloudly");
        assert_eq!(c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"]["cosmetic"], EARLY_CAPE);
        // retirée pendant qu'il joue : enlevée tout de suite
        r.modifier("test", |b| {
            let f = b.players.get_mut(ALEX).unwrap();
            f.granted.clear();
            f.revoked.insert("cloudly".into());
        });
        c.reverifier(&r, ALEX);
        let j = &c.en_ligne(&[ALEX.to_string()])["ec561538-f3fd-461d-aff5-086b22154bce"];
        assert_eq!((j["cosmetic"].as_str(), j["hat"].as_str()), (Some(""), Some("")));
    }

    #[test]
    fn launcher_a_part_du_jeu() {
        let c = Client::new();
        let r = registre();
        c.signe_launcher(&r, ALEX.to_string(), "servers");
        let uuids = vec![ALEX.to_string()];
        // launcher seul : pas un joueur Mistly en jeu, mais sa page est connue
        let en_jeu = c.en_ligne(&uuids);
        assert!(en_jeu.is_empty());
        assert_eq!(c.dans_le_launcher(&uuids, &en_jeu)[&avec_tirets(ALEX)], "servers");
        // en jeu : seulement dans `players`
        c.signe(&r, ALEX.to_string(), "", "");
        let en_jeu = c.en_ligne(&uuids);
        assert_eq!(en_jeu.len(), 1);
        assert!(c.dans_le_launcher(&uuids, &en_jeu).is_empty());
        // le jeu se ferme, le launcher reste ouvert
        c.quitte(ALEX);
        assert_eq!(c.dans_le_launcher(&uuids, &Map::new()).len(), 1);
        c.launcher_ferme(ALEX);
        assert!(c.dans_le_launcher(&uuids, &Map::new()).is_empty());
    }

    #[test]
    fn expulser_oublie_le_jeton() {
        let c = Client::new();
        let jeton = c.ouvrir(ALEX).unwrap();
        c.signe(&registre(), ALEX.to_string(), "misty_cape", "");
        c.expulser(ALEX);
        assert_eq!(c.compte(&entetes(&jeton)), None);
        assert!(c.liste_en_ligne().is_empty());
    }

    #[test]
    fn le_jeu_et_le_launcher_gardent_chacun_leur_jeton() {
        let c = Client::new();
        let launcher = c.ouvrir(ALEX).unwrap();
        let jeu = c.ouvrir(ALEX).unwrap();
        assert_ne!(launcher, jeu);
        // la connexion du jeu ne coupe plus celle du launcher
        assert_eq!(c.compte(&entetes(&launcher)).as_deref(), Some(ALEX));
        assert_eq!(c.compte(&entetes(&jeu)).as_deref(), Some(ALEX));
    }

    #[test]
    fn les_jetons_les_moins_utilises_sont_oublies() {
        let c = Client::new();
        let vieux = c.ouvrir(ALEX).unwrap();
        std::thread::sleep(Duration::from_millis(2));
        let mut recents = Vec::new();
        for _ in 0..JETONS_PAR_COMPTE {
            recents.push(c.ouvrir(ALEX).unwrap());
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(c.compte(&entetes(&vieux)), None);
        assert!(recents.iter().all(|j| c.compte(&entetes(j)).as_deref() == Some(ALEX)));
    }

    #[test]
    fn debit_limite() {
        let c = Client::new();
        assert!((0..MAX_LOGIN_PAR_MINUTE).all(|_| c.autorise("1.2.3.4", true)));
        assert!(!c.autorise("1.2.3.4", true));
        // les autres requêtes et les autres adresses ont leur propre compte
        assert!(c.autorise("1.2.3.4", false));
        assert!(c.autorise("5.6.7.8", true));
    }
}
