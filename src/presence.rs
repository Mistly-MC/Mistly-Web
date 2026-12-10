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
//! Joueurs en ligne sur le launcher.
//!
//! Chaque launcher ouvert envoie un signe de vie toutes les 60 secondes (`POST /api/presence`)
//! avec un identifiant de son PC qui change chaque jour (le même pour deux launchers ouverts sur
//! le même PC, sans lien avec le compte) et s'il a une partie en cours. C'est le compteur anonyme
//! « Open launchers » : il compte aussi les comptes hors ligne et les launchers pas (encore)
//! connectés au réseau Mistly, qui n'apparaissent pas dans la liste des joueurs en ligne. `GET /api/online` compte les launchers vus ces 3 dernières
//! minutes. Aucune adresse IP n'est gardée.
//!
//! Historique par jour (`presence-jours.json` dans `MISTY_CACHE_DIR`, 400 jours) : le plus de
//! launchers ouverts en même temps, le plus en partie en même temps, et le nombre de launchers
//! différents vus dans la journée. Seulement des nombres : aucun identifiant n'est écrit.
//! `GET /api/online/history` les donne, la vue d'ensemble de l'admin en fait une courbe.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::AppState;

/// Un launcher compte comme en ligne tant que son dernier signe date de moins de 3 minutes.
const EN_LIGNE: Duration = Duration::from_secs(180);
/// Signes de vie acceptés par adresse et par minute (plusieurs launchers derrière la même box).
const MAX_PAR_MINUTE: u32 = 60;
/// Au-delà, les sessions les plus anciennes sont oubliées (protection mémoire).
const MAX_SESSIONS: usize = 200_000;
/// Jours gardés dans l'historique.
const GARDE_JOURS: usize = 400;

/// Les chiffres d'un jour (UTC).
#[derive(Clone, Copy, Default, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Jour {
    /// le plus de launchers ouverts en même temps
    pub pic: usize,
    /// le plus de launchers en partie en même temps
    pub pic_jeu: usize,
    /// launchers différents vus dans la journée (un par démarrage du launcher)
    pub vus: usize,
}

struct Session {
    vu: Instant,
    en_jeu: bool,
}

#[derive(Default)]
pub struct Presence {
    sessions: Mutex<HashMap<String, Session>>,
    /// adresse → (début de la minute, compte), seulement pour limiter le débit
    debits: Mutex<HashMap<String, (Instant, u32)>>,
    /// Record du nombre de launchers en ligne depuis le démarrage du site
    record: Mutex<(usize, Option<time::OffsetDateTime>)>,
    /// jour (AAAA-MM-JJ) → chiffres
    jours: Mutex<BTreeMap<String, Jour>>,
    /// Launchers vus aujourd'hui (le jour, puis les identifiants), en mémoire seulement
    vus: Mutex<(String, HashSet<String>)>,
    fichier: Option<PathBuf>,
}

fn aujourd_hui() -> String {
    time::OffsetDateTime::now_utc().date().to_string()
}

impl Presence {
    pub fn new() -> Self {
        let fichier = if cfg!(test) {
            None
        } else {
            std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("presence-jours.json"))
        };
        let jours = fichier.as_ref().and_then(|f| std::fs::read(f).ok()).and_then(|o| serde_json::from_slice(&o).ok()).unwrap_or_default();
        Self { jours: Mutex::new(jours), fichier, ..Self::default() }
    }

    /// Note les chiffres du moment dans le jour en cours (le plus haut de la journée).
    fn noter_jour(&self, jour: &str, ouverts: usize, en_jeu: usize) {
        let vus = {
            let v = self.vus.lock().unwrap();
            if v.0 == jour { v.1.len() } else { 0 }
        };
        let mut j = self.jours.lock().unwrap();
        let e = j.entry(jour.to_string()).or_default();
        e.pic = e.pic.max(ouverts);
        e.pic_jeu = e.pic_jeu.max(en_jeu);
        // après un redémarrage du site, la liste du jour repart de zéro : on garde le plus haut
        e.vus = e.vus.max(vus);
        while j.len() > GARDE_JOURS {
            let premier = j.keys().next().cloned().unwrap_or_default();
            j.remove(&premier);
        }
    }

    /// Les derniers `n` jours (du plus ancien au plus récent), aujourd'hui compris, sans trou.
    pub fn historique(&self, n: usize) -> Vec<(String, Jour)> {
        let (ouverts, en_jeu) = self.compte();
        let aujourd = time::OffsetDateTime::now_utc().date();
        self.noter_jour(&aujourd.to_string(), ouverts, en_jeu);
        let j = self.jours.lock().unwrap();
        (0..n as i64)
            .rev()
            .filter_map(|i| aujourd.checked_sub(time::Duration::days(i)))
            .map(|d| {
                let cle = d.to_string();
                let v = j.get(&cle).copied().unwrap_or_default();
                (cle, v)
            })
            .collect()
    }

    /// Chaque minute : les chiffres du moment dans l'historique ; toutes les 5 minutes, sur le disque.
    pub async fn historique_en_boucle(self: Arc<Self>) {
        let mut tour = 0u32;
        loop {
            tokio::time::sleep(Duration::from_secs(60)).await;
            let (ouverts, en_jeu) = self.compte();
            self.noter_jour(&aujourd_hui(), ouverts, en_jeu);
            tour += 1;
            if tour.is_multiple_of(5) {
                self.enregistrer();
            }
        }
    }

    fn enregistrer(&self) {
        let Some(f) = &self.fichier else { return };
        let Ok(octets) = serde_json::to_vec(&*self.jours.lock().unwrap()) else { return };
        let tmp = f.with_extension("json.tmp");
        if std::fs::write(&tmp, octets).is_ok() {
            let _ = std::fs::rename(&tmp, f);
        }
    }

    fn autorise(&self, adresse: &str) -> bool {
        let mut d = self.debits.lock().unwrap();
        if d.len() > 50_000 {
            d.retain(|_, (debut, _)| debut.elapsed() < Duration::from_secs(60));
        }
        let e = d.entry(adresse.to_string()).or_insert((Instant::now(), 0));
        if e.0.elapsed() >= Duration::from_secs(60) {
            *e = (Instant::now(), 0);
        }
        e.1 += 1;
        e.1 <= MAX_PAR_MINUTE
    }

    fn signe(&self, session: String, en_jeu: bool) {
        let mut s = self.sessions.lock().unwrap();
        if s.len() >= MAX_SESSIONS && !s.contains_key(&session) {
            s.retain(|_, x| x.vu.elapsed() < EN_LIGNE);
            if s.len() >= MAX_SESSIONS {
                return;
            }
        }
        if !s.contains_key(&session) {
            let jour = aujourd_hui();
            let mut v = self.vus.lock().unwrap();
            if v.0 != jour {
                *v = (jour, HashSet::new());
            }
            if v.1.len() < MAX_SESSIONS {
                v.1.insert(session.clone());
            }
        }
        s.insert(session, Session { vu: Instant::now(), en_jeu });
    }

    fn quitte(&self, session: &str) {
        self.sessions.lock().unwrap().remove(session);
    }

    /// Record de launchers ouverts depuis le démarrage du site, et quand.
    pub fn record(&self) -> (usize, Option<time::OffsetDateTime>) {
        *self.record.lock().unwrap()
    }

    /// (launchers ouverts, dont en partie)
    pub fn compte(&self) -> (usize, usize) {
        let mut s = self.sessions.lock().unwrap();
        s.retain(|_, x| x.vu.elapsed() < EN_LIGNE);
        let en_jeu = s.values().filter(|x| x.en_jeu).count();
        let n = s.len();
        drop(s);
        let mut r = self.record.lock().unwrap();
        if n > r.0 {
            *r = (n, Some(time::OffsetDateTime::now_utc()));
        }
        (n, en_jeu)
    }
}

/// Adresse du client, seulement pour limiter le débit (et bloquer l'admin après trop d'essais).
///
/// Le dernier élément de `X-Forwarded-For` est ajouté par notre proxy (ou par Cloudflare) : c'est
/// la machine qui s'est vraiment connectée. Les éléments précédents et `CF-Connecting-IP` viennent
/// de la requête et peuvent être inventés par n'importe qui qui joint le serveur sans Cloudflare.
/// `CF-Connecting-IP` n'est donc cru que si cette machine est Cloudflare (ou un tunnel local).
pub(crate) fn adresse(entetes: &HeaderMap) -> String {
    let lire = |nom: &str| entetes.get(nom).and_then(|v| v.to_str().ok());
    let pair = lire("x-forwarded-for")
        .and_then(|v| v.rsplit(',').next())
        .or_else(|| lire("x-real-ip"))
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let cloudflare = lire("cf-connecting-ip").map(str::trim).filter(|s| s.parse::<IpAddr>().is_ok());
    match (pair, cloudflare) {
        (Some(p), Some(c)) if p.parse().is_ok_and(|ip| relais_de_confiance(&ip)) => c.to_string(),
        (Some(p), _) => p.to_string(),
        // sans proxy (en local) : aucune adresse sûre
        (None, _) => "?".into(),
    }
}

/// Plages de Cloudflare (https://www.cloudflare.com/ips/), et les adresses privées d'un tunnel
/// (`cloudflared`) ou d'un conteneur voisin : personne d'Internet n'arrive avec ces adresses.
fn relais_de_confiance(ip: &IpAddr) -> bool {
    const V4: [(u32, u8); 15] = [
        (0xADF5_3000, 20), // 173.245.48.0
        (0x6715_F400, 22), // 103.21.244.0
        (0x6716_C800, 22), // 103.22.200.0
        (0x671F_0400, 22), // 103.31.4.0
        (0x8D65_4000, 18), // 141.101.64.0
        (0x6CA2_C000, 18), // 108.162.192.0
        (0xBE5D_F000, 20), // 190.93.240.0
        (0xBC72_6000, 20), // 188.114.96.0
        (0xC5EA_F000, 22), // 197.234.240.0
        (0xC629_8000, 17), // 198.41.128.0
        (0xA29E_0000, 15), // 162.158.0.0
        (0x6810_0000, 13), // 104.16.0.0
        (0x6818_0000, 14), // 104.24.0.0
        (0xAC40_0000, 13), // 172.64.0.0
        (0x8300_4800, 22), // 131.0.72.0
    ];
    const V6: [(u128, u8); 7] = [
        (0x2400_cb00 << 96, 32),
        (0x2606_4700 << 96, 32),
        (0x2803_f800 << 96, 32),
        (0x2405_b500 << 96, 32),
        (0x2405_8100 << 96, 32),
        (0x2a06_98c0 << 96, 29),
        (0x2c0f_f248 << 96, 32),
    ];
    match ip {
        IpAddr::V4(v4) => {
            let n = u32::from(*v4);
            v4.is_private() || v4.is_loopback() || V4.iter().any(|&(base, l)| n >> (32 - l) == base >> (32 - l))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return relais_de_confiance(&IpAddr::V4(v4));
            }
            let n = u128::from(*v6);
            v6.is_loopback()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || V6.iter().any(|&(base, l)| n >> (128 - l) == base >> (128 - l))
        }
    }
}

/// `POST /api/presence` : `{ "session": "<aléatoire>", "playing": true, "bye": false }`.
/// `bye` : le launcher se ferme (il ne compte plus tout de suite).
pub async fn signe(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    let p = &state.presence;
    if !p.autorise(&adresse(&entetes)) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(session) = corps["session"]
        .as_str()
        .map(str::trim)
        .filter(|s| (8..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    else {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "bad session" }))).into_response();
    };
    if corps["bye"].as_bool() == Some(true) {
        p.quitte(session);
    } else {
        p.signe(session.to_string(), corps["playing"].as_bool().unwrap_or(false));
    }
    StatusCode::NO_CONTENT.into_response()
}

/// `GET /api/online/history?days=30` (7 à 365) : `[{ "day": "2026-12-07", "peak": 40,
/// "peakPlaying": 12, "launchers": 180 }, …]`, du plus ancien au plus récent. Ouvert à tous.
pub async fn historique(State(state): State<Arc<AppState>>, axum::extract::Query(q): axum::extract::Query<HashMap<String, String>>) -> Response {
    let n = q.get("days").and_then(|d| d.parse::<usize>().ok()).unwrap_or(30).clamp(7, 365);
    let jours: Vec<Value> = state
        .presence
        .historique(n)
        .into_iter()
        .map(|(d, j)| json!({ "day": d, "peak": j.pic, "peakPlaying": j.pic_jeu, "launchers": j.vus }))
        .collect();
    let mut res = Json(jours).into_response();
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=300"));
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    res
}

/// `GET /api/online` : `{ "online": 42, "playing": 17, "record": 80, "recordAt": "…" }`.
/// Ouvert à tous (bot Discord, widgets, site) ; mis en cache 15 secondes.
pub async fn en_ligne(State(state): State<Arc<AppState>>) -> Response {
    let (n, en_jeu) = state.presence.compte();
    let (record, quand) = *state.presence.record.lock().unwrap();
    let quand = quand.and_then(|d| d.format(&time::format_description::well_known::Rfc3339).ok());
    let mut res = Json(json!({
        "online": n,
        "playing": en_jeu,
        "record": record,
        "recordAt": quand,
    }))
    .into_response();
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=15"));
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entetes(liste: &[(&'static str, &str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in liste {
            h.insert(*k, v.parse().unwrap());
        }
        h
    }

    #[test]
    fn adresse_non_falsifiable() {
        // derrière Cloudflare : le proxy voit une adresse de Cloudflare, CF-Connecting-IP est cru
        let h = entetes(&[("cf-connecting-ip", "203.0.113.7"), ("x-forwarded-for", "203.0.113.7, 162.158.1.2")]);
        assert_eq!(adresse(&h), "203.0.113.7");
        // tunnel local : pareil
        let h = entetes(&[("cf-connecting-ip", "203.0.113.7"), ("x-forwarded-for", "203.0.113.7, 172.18.0.3")]);
        assert_eq!(adresse(&h), "203.0.113.7");
        // sans Cloudflare : les en-têtes inventés ne changent rien, seule l'adresse vue par le proxy compte
        let h = entetes(&[("cf-connecting-ip", "1.2.3.4"), ("x-forwarded-for", "5.6.7.8, 198.51.100.9")]);
        assert_eq!(adresse(&h), "198.51.100.9");
        let h = entetes(&[("x-real-ip", "198.51.100.9")]);
        assert_eq!(adresse(&h), "198.51.100.9");
        assert_eq!(adresse(&entetes(&[("cf-connecting-ip", "1.2.3.4")])), "?");
        assert!(relais_de_confiance(&"2606:4700::1".parse().unwrap()));
        assert!(!relais_de_confiance(&"8.8.8.8".parse().unwrap()));
    }

    #[test]
    fn compte_et_depart() {
        let p = Presence::new();
        p.signe("aaaaaaaa-1".into(), false);
        p.signe("bbbbbbbb-2".into(), true);
        p.signe("bbbbbbbb-2".into(), true); // même launcher : compté une fois
        assert_eq!(p.compte(), (2, 1));
        p.quitte("aaaaaaaa-1");
        assert_eq!(p.compte(), (1, 1));
        assert_eq!(p.record.lock().unwrap().0, 2);
    }

    #[test]
    fn historique_du_jour() {
        let p = Presence::new();
        p.signe("aaaaaaaa-1".into(), true);
        p.signe("bbbbbbbb-2".into(), false);
        p.quitte("aaaaaaaa-1");
        p.signe("cccccccc-3".into(), false);
        let h = p.historique(7);
        assert_eq!(h.len(), 7);
        let (jour, j) = h.last().unwrap();
        assert_eq!(*jour, aujourd_hui());
        // 3 launchers différents aujourd'hui ; 2 ouverts en même temps au moment du calcul
        assert_eq!(j.vus, 3);
        assert_eq!(j.pic, 2);
        assert_eq!(h[0].1, Jour::default());
    }

    #[test]
    fn debit() {
        let p = Presence::new();
        for _ in 0..MAX_PAR_MINUTE {
            assert!(p.autorise("1.2.3.4"));
        }
        assert!(!p.autorise("1.2.3.4"));
        assert!(p.autorise("5.6.7.8"));
    }
}
