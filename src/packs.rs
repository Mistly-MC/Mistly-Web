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
//! Codes de partage de modpack du launcher (voir Mistly-Launcher `contenu/code.rs`).
//!
//! - `POST /api/packs` : la description d'un profil (un `modrinth.index.json`, plus la liste des
//!   fichiers qui ne sont ni sur Modrinth ni sur CurseForge) → `{ "code": "AB3K7MNP", "expiresAt": … }`.
//! - `GET /api/packs/{code}` : la description, pendant 24 heures.
//!
//! Seul ce petit JSON est gardé (`packs/<code>.json` dans `MISTY_CACHE_DIR`), jamais un mod. Il
//! est vérifié et réécrit avant d'être gardé : chemins dans `mods/`, `resourcepacks/` ou
//! `shaderpacks/` seulement, téléchargements en https depuis Modrinth, GitHub, GitLab ou le CDN
//! de CurseForge seulement, empreinte SHA-1 obligatoire. Un code ne peut donc pas faire
//! télécharger un fichier depuis n'importe quel site. Aucune adresse IP n'est gardée.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use rand::Rng;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

use crate::AppState;

/// Durée de vie d'un code.
const DUREE: Duration = Duration::from_secs(24 * 3600);
/// Alphabet des codes : sans 0/O ni 1/I/L.
const ALPHABET: &[u8] = b"23456789ABCDEFGHJKMNPQRSTUVWXYZ";
/// Taille maximale du JSON reçu.
pub const TAILLE_MAX: usize = 512 * 1024;
const FICHIERS_MAX: usize = 3000;
/// Codes créés par adresse et par heure, et lectures par adresse et par minute.
const CREATIONS_PAR_HEURE: u32 = 20;
const LECTURES_PAR_MINUTE: u32 = 60;
/// Codes gardés en même temps au plus (protection du disque).
const CODES_MAX: usize = 20_000;
const DOSSIERS: &[&str] = &["mods/", "resourcepacks/", "shaderpacks/"];
const SITES: &[&str] = &[
    "cdn.modrinth.com",
    "github.com",
    "raw.githubusercontent.com",
    "gitlab.com",
    "edge.forgecdn.net",
    "mediafilez.forgecdn.net",
];
const DEPENDANCES: &[&str] = &[
    "minecraft",
    "fabric-loader",
    "quilt-loader",
    "forge",
    "neoforge",
];

/// Pack gardé en mémoire : JSON et date de création
type EnMemoire = (Arc<Vec<u8>>, SystemTime);

pub struct Packs {
    dossier: Option<PathBuf>,
    /// code → (JSON, créé le)
    memoire: Mutex<HashMap<String, EnMemoire>>,
    /// (adresse, création ?) → (début de la fenêtre, compte)
    debits: Mutex<HashMap<(String, bool), (Instant, u32)>>,
}

impl Default for Packs {
    fn default() -> Self {
        Self::new()
    }
}

impl Packs {
    pub fn new() -> Self {
        let dossier = if cfg!(test) {
            None
        } else {
            std::env::var_os("MISTY_CACHE_DIR").map(|d| PathBuf::from(d).join("packs"))
        };
        let p = Self {
            dossier,
            memoire: Mutex::default(),
            debits: Mutex::default(),
        };
        p.charger();
        p
    }

    /// Les codes encore valables, relus au démarrage.
    fn charger(&self) {
        let Some(d) = &self.dossier else { return };
        let Ok(entrees) = std::fs::read_dir(d) else {
            return;
        };
        let mut m = self.memoire.lock().unwrap();
        for e in entrees.flatten() {
            let nom = e.file_name().to_string_lossy().to_string();
            let Some(code) = nom.strip_suffix(".json").filter(|c| code_valide(c)) else {
                continue;
            };
            let cree = e
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            if cree.elapsed().unwrap_or(DUREE) >= DUREE {
                let _ = std::fs::remove_file(e.path());
                continue;
            }
            if let Ok(o) = std::fs::read(e.path()) {
                m.insert(code.to_string(), (Arc::new(o), cree));
            }
        }
    }

    fn autorise(&self, adresse: &str, creation: bool) -> bool {
        let fenetre = if creation {
            Duration::from_secs(3600)
        } else {
            Duration::from_secs(60)
        };
        let mut d = self.debits.lock().unwrap();
        if d.len() > 50_000 {
            d.retain(|_, (debut, _)| debut.elapsed() < Duration::from_secs(3600));
        }
        let e = d
            .entry((adresse.to_string(), creation))
            .or_insert((Instant::now(), 0));
        if e.0.elapsed() >= fenetre {
            *e = (Instant::now(), 0);
        }
        e.1 += 1;
        e.1 <= if creation {
            CREATIONS_PAR_HEURE
        } else {
            LECTURES_PAR_MINUTE
        }
    }

    /// Oublie les codes expirés (mémoire et disque).
    fn menage(&self) {
        let mut m = self.memoire.lock().unwrap();
        let expires: Vec<String> = m
            .iter()
            .filter(|(_, (_, t))| t.elapsed().unwrap_or(DUREE) >= DUREE)
            .map(|(c, _)| c.clone())
            .collect();
        for c in expires {
            m.remove(&c);
            if let Some(d) = &self.dossier {
                let _ = std::fs::remove_file(d.join(format!("{c}.json")));
            }
        }
    }

    pub async fn menage_en_boucle(self: Arc<Self>) {
        loop {
            tokio::time::sleep(Duration::from_secs(600)).await;
            self.menage();
        }
    }

    /// Garde un pack déjà vérifié ; renvoie son code (None : trop de codes).
    fn garder(&self, octets: Vec<u8>) -> Option<String> {
        self.menage();
        let mut m = self.memoire.lock().unwrap();
        if m.len() >= CODES_MAX {
            return None;
        }
        let code = loop {
            let mut r = rand::rng();
            let c: String = (0..8)
                .map(|_| ALPHABET[r.random_range(0..ALPHABET.len())] as char)
                .collect();
            if !m.contains_key(&c) {
                break c;
            }
        };
        if let Some(d) = &self.dossier {
            let _ = std::fs::create_dir_all(d);
            let _ = std::fs::write(d.join(format!("{code}.json")), &octets);
        }
        m.insert(code.clone(), (Arc::new(octets), SystemTime::now()));
        Some(code)
    }

    fn lire(&self, code: &str) -> Option<Arc<Vec<u8>>> {
        let m = self.memoire.lock().unwrap();
        let (o, t) = m.get(code)?;
        (t.elapsed().unwrap_or(DUREE) < DUREE).then(|| o.clone())
    }
}

fn code_valide(c: &str) -> bool {
    c.len() == 8 && c.bytes().all(|b| ALPHABET.contains(&b))
}

/// Un chemin de fichier du pack : dans un des `DOSSIERS`, sans remonter ni chemin absolu.
fn chemin_valide(p: &str) -> bool {
    p.len() <= 200
        && DOSSIERS.iter().any(|d| p.starts_with(d))
        && !p.contains('\\')
        && !p.contains("..")
        && !p.contains(':')
        && p.split('/').all(|s| !s.is_empty() && !s.starts_with('.'))
        && p.chars().all(|c| !c.is_control())
}

fn url_valide(u: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(u) else {
        return false;
    };
    u.scheme() == "https"
        && u.username().is_empty()
        && u.port().is_none()
        && u.host_str().is_some_and(|h| SITES.contains(&h))
        && u.as_str().len() <= 600
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Vérifie la description envoyée et la réécrit avec seulement ce qui est connu.
pub fn nettoyer(v: &Value) -> Result<Value, &'static str> {
    if v["formatVersion"].as_u64() != Some(1) || v["game"].as_str() != Some("minecraft") {
        return Err("not a modrinth index");
    }
    let nom: String = v["name"]
        .as_str()
        .unwrap_or("")
        .chars()
        .filter(|c| !c.is_control())
        .take(64)
        .collect();
    let mut dependances = Map::new();
    for (k, d) in v["dependencies"].as_object().ok_or("no dependencies")? {
        let d = d.as_str().ok_or("bad dependency")?;
        if !DEPENDANCES.contains(&k.as_str())
            || d.is_empty()
            || d.len() > 64
            || !d
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || ".-_+".contains(c))
        {
            return Err("bad dependency");
        }
        dependances.insert(k.clone(), d.into());
    }
    if !dependances.contains_key("minecraft") {
        return Err("no minecraft version");
    }
    let fichiers = v["files"].as_array().ok_or("no files")?;
    let indisponibles = v["unavailable"].as_array().cloned().unwrap_or_default();
    if fichiers.len() + indisponibles.len() > FICHIERS_MAX {
        return Err("too many files");
    }
    let mut propres = Vec::with_capacity(fichiers.len());
    for f in fichiers {
        let path = f["path"]
            .as_str()
            .filter(|p| chemin_valide(p))
            .ok_or("bad path")?;
        let sha1 = f["hashes"]["sha1"]
            .as_str()
            .filter(|h| hex(h, 40))
            .ok_or("bad sha1")?;
        let mut hashes = Map::new();
        hashes.insert("sha1".into(), sha1.to_ascii_lowercase().into());
        if let Some(h) = f["hashes"]["sha512"].as_str().filter(|h| hex(h, 128)) {
            hashes.insert("sha512".into(), h.to_ascii_lowercase().into());
        }
        let urls: Vec<&str> = f["downloads"]
            .as_array()
            .ok_or("no downloads")?
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if urls.is_empty() || urls.len() > 4 || !urls.iter().all(|u| url_valide(u)) {
            return Err("bad download");
        }
        propres.push(json!({
            "path": path,
            "hashes": hashes,
            "downloads": urls,
            "fileSize": f["fileSize"].as_u64().unwrap_or(0),
        }));
    }
    let mut absents = Vec::new();
    for i in &indisponibles {
        let path = i["path"]
            .as_str()
            .filter(|p| chemin_valide(p))
            .ok_or("bad path")?;
        absents.push(json!({ "path": path }));
    }
    Ok(json!({
        "formatVersion": 1,
        "game": "minecraft",
        "versionId": "1",
        "name": nom,
        "files": propres,
        "dependencies": dependances,
        "unavailable": absents,
    }))
}

/// `POST /api/packs`
pub async fn creer(
    State(state): State<Arc<AppState>>,
    entetes: HeaderMap,
    Json(corps): Json<Value>,
) -> Response {
    let p = &state.packs;
    if !p.autorise(&crate::presence::adresse(&entetes), true) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let propre = match nettoyer(&corps) {
        Ok(v) => v,
        Err(e) => return (StatusCode::BAD_REQUEST, Json(json!({ "error": e }))).into_response(),
    };
    let Ok(octets) = serde_json::to_vec(&propre) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };
    let Some(code) = p.garder(octets) else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };
    let expire = time::OffsetDateTime::now_utc() + DUREE;
    let expire = expire
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default();
    (
        StatusCode::CREATED,
        Json(json!({ "code": code, "expiresAt": expire })),
    )
        .into_response()
}

/// `GET /api/packs/{code}`
pub async fn lire(
    State(state): State<Arc<AppState>>,
    entetes: HeaderMap,
    Path(code): Path<String>,
) -> Response {
    let p = &state.packs;
    if !p.autorise(&crate::presence::adresse(&entetes), false) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let code: String = code
        .chars()
        .filter(|c| *c != '-')
        .collect::<String>()
        .to_ascii_uppercase();
    if !code_valide(&code) {
        return StatusCode::NOT_FOUND.into_response();
    }
    match p.lire(&code) {
        Some(o) => {
            let mut res = (StatusCode::OK, o.as_ref().clone()).into_response();
            let h = res.headers_mut();
            h.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
            h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            res
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack(url: &str, path: &str) -> Value {
        json!({
            "formatVersion": 1, "game": "minecraft", "versionId": "1", "name": "Mon pack\u{0007}",
            "dependencies": { "minecraft": "1.21.1", "fabric-loader": "0.16.9" },
            "files": [{ "path": path, "hashes": { "sha1": "a".repeat(40) }, "downloads": [url], "fileSize": 10, "env": { "x": 1 } }],
            "unavailable": [{ "path": "mods/perso.jar" }],
            "extra": "ignored"
        })
    }

    #[test]
    fn accepte_un_pack_propre() {
        let v = nettoyer(&pack(
            "https://cdn.modrinth.com/data/x/sodium.jar",
            "mods/sodium.jar",
        ))
        .unwrap();
        assert_eq!(v["name"], "Mon pack");
        assert!(v.get("extra").is_none());
        assert!(v["files"][0].get("env").is_none());
        assert_eq!(v["unavailable"][0]["path"], "mods/perso.jar");
    }

    #[test]
    fn refuse_les_sources_et_chemins_douteux() {
        for url in [
            "http://cdn.modrinth.com/x.jar",
            "https://evil.example/x.jar",
            "https://cdn.modrinth.com.evil.example/x.jar",
            "https://user@cdn.modrinth.com/x.jar",
            "https://cdn.modrinth.com:8443/x.jar",
        ] {
            assert!(nettoyer(&pack(url, "mods/a.jar")).is_err(), "{url}");
        }
        for path in [
            "../a.jar",
            "mods/../../a.jar",
            "config/a.jar",
            "/mods/a.jar",
            "mods\\a.jar",
            "mods/.hidden",
            "C:/mods/a.jar",
        ] {
            assert!(
                nettoyer(&pack("https://cdn.modrinth.com/x.jar", path)).is_err(),
                "{path}"
            );
        }
        let mut sans_mc = pack("https://cdn.modrinth.com/x.jar", "mods/a.jar");
        sans_mc["dependencies"] = json!({ "fabric-loader": "1" });
        assert!(nettoyer(&sans_mc).is_err());
    }

    #[test]
    fn codes_valables_24_heures() {
        let p = Packs::new();
        let code = p.garder(b"{}".to_vec()).unwrap();
        assert!(code_valide(&code));
        assert!(p.lire(&code).is_some());
        p.memoire.lock().unwrap().get_mut(&code).unwrap().1 = SystemTime::now() - DUREE;
        assert!(p.lire(&code).is_none());
        p.menage();
        assert!(p.memoire.lock().unwrap().is_empty());
    }
}
