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
//! Profils Minecraft pour le studio de la boutique : skin, cape, modèle de bras, UUID.
//!
//! Le navigateur ne peut pas lire en WebGL une image d'un autre domaine sans en-têtes CORS :
//! le serveur récupère donc le skin et la cape et les renvoie depuis le site.
//!
//! Source principale : l'API officielle de Mojang (pseudo → UUID → textures). Si Mojang ne
//! répond pas (limite de requêtes, panne…), on se rabat sur `SKIN_API` (mc-heads.net par
//! défaut), qui ne donne que le skin. Les profils sont gardés 12 h (6 jours pour les pseudos de
//! l'équipe, affichés en bas de chaque page), en mémoire et sur le disque (`MISTY_CACHE_DIR/skins`,
//! pour survivre à un redéploiement). Quand Mojang refuse (limite, panne), on sert la dernière
//! copie connue, même ancienne, plutôt qu'une erreur.

use axum::body::Bytes;
use base64::Engine;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use tokio::sync::Mutex;

/// Durée de vie d'un profil trouvé.
pub const TTL: Duration = Duration::from_secs(12 * 3600);
/// Durée de vie des profils de l'équipe (`Skins::longs`), en bas de chaque page.
pub const TTL_LONG: Duration = Duration::from_secs(6 * 24 * 3600);
/// Skin du service de secours (Mojang n'a pas répondu) : on redemande Mojang plus tôt.
const TTL_SECOURS: Duration = Duration::from_secs(3600);
const TTL_MISSING: Duration = Duration::from_secs(600);
/// Délai minimal entre deux rechargements forcés d'un même joueur (bouton « Actualiser »).
const MIN_REFRESH: Duration = Duration::from_secs(20);
const MAX_ENTRIES: usize = 4096;
/// Un skin ou une cape fait quelques Ko ; au-delà, ce n'est pas une texture.
const MAX_BYTES: usize = 512 * 1024;

const MOJANG_PROFILE: &str = "https://api.mojang.com/users/profiles/minecraft";
const MOJANG_SESSION: &str = "https://sessionserver.mojang.com/session/minecraft/profile";

pub struct Profile {
    /// Pseudo avec la bonne casse (celui de Mojang si on l'a).
    pub name: String,
    /// UUID sans tirets, si Mojang a répondu.
    pub uuid: Option<String>,
    /// Bras fins (modèle « Alex »).
    pub slim: bool,
    pub skin: Bytes,
    pub cape: Option<Bytes>,
}

#[derive(Clone)]
pub enum Lookup {
    Found(Arc<Profile>),
    /// Ce pseudo n'existe pas chez Mojang.
    NotFound,
    /// Mojang et le service de secours sont injoignables.
    Unavailable,
    /// Trop de recherches (cette adresse, ou le site entier, ou Mojang a demandé une pause).
    Limited,
}

pub struct Skins {
    fallback: String,
    /// Pseudos (en minuscules) gardés `TTL_LONG`.
    longs: Vec<String>,
    /// Copie sur le disque (un .json et un .png par joueur), None sans dossier utilisable.
    dossier: Option<std::path::PathBuf>,
    /// Profil, date de la recherche (horloge système : relue depuis le disque) et durée de vie.
    cache: Mutex<HashMap<String, Entree>>,
    /// Recherches chez Mojang (hors cache) : par adresse, pour tout le site, et pause après un 429
    quota: std::sync::Mutex<Quota>,
}

/// Une adresse ne lance pas plus de recherches nouvelles par minute (le cache, lui, est libre).
const MAX_PAR_ADRESSE: u32 = 40;
/// Tout le site ne demande pas plus de profils à Mojang par minute (Mojang limite à ~600 / 10 min).
const MAX_GLOBAL: u32 = 50;
/// Pause après un 429 de Mojang : on ne réessaie pas en boucle.
const PAUSE_429: Duration = Duration::from_secs(120);

#[derive(Clone)]
struct Entree {
    at: SystemTime,
    ttl: Duration,
    lookup: Lookup,
}

impl Entree {
    fn frais(&self, ttl: Duration) -> bool {
        self.at.elapsed().map(|d| d < ttl).unwrap_or(true)
    }
}

/// Pourquoi une recherche est refusée.
#[derive(Debug, PartialEq)]
enum Refus {
    /// Cette adresse a trop cherché : anti-abus, pas de secours.
    Adresse,
    /// Le site entier ou Mojang : on passe par le service de secours.
    Site,
}

#[derive(Default)]
struct Quota {
    adresses: HashMap<String, (Instant, u32)>,
    global: Option<(Instant, u32)>,
    pause: Option<Instant>,
}

impl Quota {
    /// Compte une recherche nouvelle ; false si une limite est atteinte.
    fn prendre(&mut self, adresse: Option<&str>) -> Result<(), Refus> {
        if self.pause.is_some_and(|p| p.elapsed() < PAUSE_429) {
            return Err(Refus::Site);
        }
        let minute = Duration::from_secs(60);
        let g = self.global.get_or_insert((Instant::now(), 0));
        if g.0.elapsed() >= minute {
            *g = (Instant::now(), 0);
        }
        if g.1 >= MAX_GLOBAL {
            return Err(Refus::Site);
        }
        if let Some(adresse) = adresse {
            if self.adresses.len() > 20_000 {
                self.adresses.retain(|_, (debut, _)| debut.elapsed() < minute);
            }
            let e = self.adresses.entry(adresse.to_string()).or_insert((Instant::now(), 0));
            if e.0.elapsed() >= minute {
                *e = (Instant::now(), 0);
            }
            if e.1 >= MAX_PAR_ADRESSE {
                return Err(Refus::Adresse);
            }
            e.1 += 1;
        }
        self.global.get_or_insert((Instant::now(), 0)).1 += 1;
        Ok(())
    }
}

/// Ce qui est gardé sur le disque à côté des textures.
#[derive(serde::Serialize, Deserialize)]
struct Disque {
    name: String,
    uuid: Option<String>,
    slim: bool,
    /// Date de la recherche (secondes Unix) et durée de vie.
    at: u64,
    ttl: u64,
}

#[derive(Deserialize)]
struct MojangId {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct SessionProfile {
    properties: Vec<SessionProperty>,
}

#[derive(Deserialize)]
struct SessionProperty {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct TexturesPayload {
    textures: Textures,
}

#[derive(Deserialize)]
struct Textures {
    #[serde(rename = "SKIN")]
    skin: Option<Texture>,
    #[serde(rename = "CAPE")]
    cape: Option<Texture>,
}

#[derive(Deserialize)]
struct Texture {
    url: String,
    metadata: Option<TextureMeta>,
}

#[derive(Deserialize)]
struct TextureMeta {
    model: Option<String>,
}

/// Erreurs internes : « n'existe pas » est distingué de « injoignable ».
enum Fetch {
    NotFound,
    Failed,
}

async fn png(http: &reqwest::Client, url: &str) -> Option<Bytes> {
    // Mojang renvoie des URL en http:// ; textures.minecraft.net sert aussi en https.
    let url = url.replacen("http://", "https://", 1);
    let res = http.get(url).send().await.ok()?.error_for_status().ok()?;
    let bytes = res.bytes().await.ok()?;
    (bytes.len() <= MAX_BYTES && bytes.starts_with(b"\x89PNG")).then_some(bytes)
}

impl Skins {
    /// `longs` : pseudos gardés `TTL_LONG` (ceux de l'équipe).
    pub fn new(fallback: String, longs: &[&str]) -> Self {
        let dossier = std::env::var_os("MISTY_CACHE_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("skins");
        Self {
            fallback: fallback.trim_end_matches('/').to_string(),
            longs: longs.iter().map(|n| n.to_ascii_lowercase()).collect(),
            dossier: std::fs::create_dir_all(&dossier).is_ok().then_some(dossier),
            cache: Mutex::new(HashMap::new()),
            quota: std::sync::Mutex::new(Quota::default()),
        }
    }

    /// Durée de cache (serveur et navigateur) du skin de `name`.
    pub fn ttl(&self, name: &str) -> Duration {
        let name = name.strip_suffix(".png").unwrap_or(name);
        if self.longs.iter().any(|n| n.eq_ignore_ascii_case(name)) {
            TTL_LONG
        } else {
            TTL
        }
    }

    /// Profil de `name` (pseudo déjà validé : 3 à 16 caractères `[A-Za-z0-9_]`).
    /// `fresh` ignore le cache (au plus une fois toutes les 20 s par joueur), pour voir tout de
    /// suite un skin ou une cape qui vient de changer.
    /// `adresse` : celle du visiteur, pour limiter ses recherches (None : l'équipe, dans l'admin).
    pub async fn lookup(&self, http: &reqwest::Client, name: &str, fresh: bool, adresse: Option<&str>) -> Lookup {
        let key = name.to_ascii_lowercase();
        let mut connu = self.cache.lock().await.get(&key).cloned();
        if connu.is_none() {
            connu = self.lire_disque(&key);
            if let Some(e) = &connu {
                self.cache.lock().await.insert(key.clone(), e.clone());
            }
        }
        if let Some(e) = &connu {
            let ttl = if fresh { MIN_REFRESH.min(e.ttl) } else { e.ttl };
            if e.frais(ttl) {
                return e.lookup.clone();
            }
        }
        // la dernière copie connue, même ancienne, vaut mieux qu'une erreur
        let ancien = connu.filter(|e| matches!(e.lookup, Lookup::Found(_))).map(|e| e.lookup);
        let refus = self.quota.lock().unwrap().prendre(adresse);
        let (result, ttl) = match refus {
            Err(Refus::Adresse) => return ancien.unwrap_or(Lookup::Limited),
            Err(Refus::Site) => match ancien {
                Some(l) => return l,
                None => match self.fetch_fallback(http, name).await {
                    Some(p) => (Lookup::Found(Arc::new(p)), TTL_SECOURS),
                    None => return Lookup::Limited,
                },
            },
            Ok(()) => match self.fetch_mojang(http, name).await {
                Ok(p) => (Lookup::Found(Arc::new(p)), self.ttl(name)),
                Err(Fetch::NotFound) => (Lookup::NotFound, TTL_MISSING),
                Err(Fetch::Failed) => match ancien {
                    Some(l) => return l,
                    None => match self.fetch_fallback(http, name).await {
                        Some(p) => (Lookup::Found(Arc::new(p)), TTL_SECOURS),
                        None => return Lookup::Unavailable,
                    },
                },
            },
        };
        let entree = Entree { at: SystemTime::now(), ttl, lookup: result.clone() };
        self.ecrire_disque(&key, &entree);
        let mut cache = self.cache.lock().await;
        if cache.len() >= MAX_ENTRIES {
            cache.retain(|_, e| e.frais(e.ttl));
            if cache.len() >= MAX_ENTRIES {
                cache.clear();
            }
        }
        cache.insert(key, entree);
        result
    }

    /// Profil gardé sur le disque (seulement les profils trouvés).
    fn lire_disque(&self, key: &str) -> Option<Entree> {
        let dossier = self.dossier.as_ref()?;
        let meta: Disque = serde_json::from_slice(&std::fs::read(dossier.join(format!("{key}.json"))).ok()?).ok()?;
        let skin = Bytes::from(std::fs::read(dossier.join(format!("{key}.png"))).ok()?);
        let cape = std::fs::read(dossier.join(format!("{key}.cape.png"))).ok().map(Bytes::from);
        let at = SystemTime::UNIX_EPOCH + Duration::from_secs(meta.at);
        let profil = Profile { name: meta.name, uuid: meta.uuid, slim: meta.slim, skin, cape };
        Some(Entree { at, ttl: Duration::from_secs(meta.ttl), lookup: Lookup::Found(Arc::new(profil)) })
    }

    fn ecrire_disque(&self, key: &str, e: &Entree) {
        let (Some(dossier), Lookup::Found(p)) = (&self.dossier, &e.lookup) else { return };
        let meta = Disque {
            name: p.name.clone(),
            uuid: p.uuid.clone(),
            slim: p.slim,
            at: e.at.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            ttl: e.ttl.as_secs(),
        };
        let _ = std::fs::write(dossier.join(format!("{key}.png")), &p.skin);
        let cape = dossier.join(format!("{key}.cape.png"));
        match &p.cape {
            Some(c) => drop(std::fs::write(&cape, c)),
            None => drop(std::fs::remove_file(&cape)),
        }
        // le .json en dernier : il n'existe qu'avec ses textures
        if let Ok(json) = serde_json::to_vec(&meta) {
            let _ = std::fs::write(dossier.join(format!("{key}.json")), json);
        }
    }

    async fn fetch_mojang(&self, http: &reqwest::Client, name: &str) -> Result<Profile, Fetch> {
        let res = http
            .get(format!("{MOJANG_PROFILE}/{name}"))
            .send()
            .await
            .map_err(|_| Fetch::Failed)?;
        match res.status().as_u16() {
            200 => {}
            204 | 404 => return Err(Fetch::NotFound),
            429 => {
                self.quota.lock().unwrap().pause = Some(Instant::now());
                return Err(Fetch::Failed);
            }
            _ => return Err(Fetch::Failed),
        }
        let id: MojangId = res.json().await.map_err(|_| Fetch::Failed)?;
        let session: SessionProfile = http
            .get(format!("{MOJANG_SESSION}/{}", id.id))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|_| Fetch::Failed)?
            .json()
            .await
            .map_err(|_| Fetch::Failed)?;
        let encoded = session
            .properties
            .iter()
            .find(|p| p.name == "textures")
            .ok_or(Fetch::Failed)?;
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(&encoded.value)
            .map_err(|_| Fetch::Failed)?;
        let payload: TexturesPayload =
            serde_json::from_slice(&decoded).map_err(|_| Fetch::Failed)?;

        // Sans skin personnalisé, Mojang n'envoie pas de texture : on prend celle du service de secours.
        let (skin, slim) = match &payload.textures.skin {
            Some(t) => (
                png(http, &t.url).await.ok_or(Fetch::Failed)?,
                t.metadata.as_ref().and_then(|m| m.model.as_deref()) == Some("slim"),
            ),
            None => (
                self.fallback_skin(http, name).await.ok_or(Fetch::Failed)?,
                false,
            ),
        };
        let cape = match &payload.textures.cape {
            Some(t) => png(http, &t.url).await,
            None => None,
        };
        Ok(Profile {
            name: id.name,
            uuid: Some(id.id),
            slim,
            skin,
            cape,
        })
    }

    async fn fallback_skin(&self, http: &reqwest::Client, name: &str) -> Option<Bytes> {
        png(http, &format!("{}/skin/{name}", self.fallback)).await
    }

    async fn fetch_fallback(&self, http: &reqwest::Client, name: &str) -> Option<Profile> {
        let skin = self.fallback_skin(http, name).await?;
        Some(Profile {
            name: name.to_string(),
            uuid: None,
            slim: false,
            skin,
            cape: None,
        })
    }
}

/// Tête du skin (visage et calque du chapeau), agrandie à `taille` px, en PNG : pour l'image du
/// Rich Presence Discord du launcher, et partout où une tête suffit.
pub fn tete_png(skin: &[u8], taille: u32) -> Option<Vec<u8>> {
    use resvg::tiny_skia::{Pixmap, PremultipliedColorU8};
    let source = Pixmap::decode_png(skin).ok()?;
    if source.width() < 64 || source.height() < 32 || taille == 0 {
        return None;
    }
    let pixel = |x: u32, y: u32| source.pixel(x, y).unwrap_or(PremultipliedColorU8::TRANSPARENT);
    // Anciens skins 64 × 32 : un calque du chapeau sans aucun pixel transparent est ignoré, comme
    // dans Minecraft (sinon la tête de Notch, au chapeau noir opaque, serait toute noire)
    let chapeau = source.height() > 32
        || (32..64).any(|x| (0..16).any(|y| pixel(x, y).alpha() < 128));
    let mut tete = Pixmap::new(taille, taille)?;
    let largeur = taille as usize;
    let pixels = tete.pixels_mut();
    for py in 0..taille {
        for px in 0..taille {
            let (x, y) = (px * 8 / taille, py * 8 / taille);
            let fond = pixel(8 + x, 8 + y);
            let dessus = if chapeau { pixel(40 + x, 8 + y) } else { PremultipliedColorU8::TRANSPARENT };
            // calque du chapeau par-dessus (couleurs prémultipliées : dessus + fond × (1 − alpha))
            let reste = 255 - dessus.alpha() as u32;
            let melange = |d: u8, f: u8| (d as u32 + f as u32 * reste / 255).min(255) as u8;
            let a = melange(dessus.alpha(), 255);
            let c = PremultipliedColorU8::from_rgba(
                melange(dessus.red(), fond.red()).min(a),
                melange(dessus.green(), fond.green()).min(a),
                melange(dessus.blue(), fond.blue()).min(a),
                a,
            )?;
            pixels[py as usize * largeur + px as usize] = c;
        }
    }
    tete.encode_png().ok()
}

/// UUID au format affiché (avec tirets).
pub fn dashed_uuid(id: &str) -> String {
    if id.len() != 32 {
        return id.to_string();
    }
    format!(
        "{}-{}-{}-{}-{}",
        &id[0..8],
        &id[8..12],
        &id[12..16],
        &id[16..20],
        &id[20..32]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tete_du_skin() {
        use resvg::tiny_skia::{Color, Pixmap};
        let mut skin = Pixmap::new(64, 64).unwrap();
        skin.fill(Color::from_rgba8(255, 0, 0, 255));
        let png = tete_png(&skin.encode_png().unwrap(), 128).unwrap();
        let tete = Pixmap::decode_png(&png).unwrap();
        assert_eq!((tete.width(), tete.height()), (128, 128));
        let p = tete.pixel(64, 64).unwrap();
        assert_eq!((p.red(), p.green(), p.alpha()), (255, 0, 255));
        assert!(tete_png(b"pas un png", 128).is_none());
        // ancien skin 64 × 32 au chapeau noir opaque (Notch) : le visage reste visible
        let mut ancien = Pixmap::new(64, 32).unwrap();
        ancien.fill(Color::from_rgba8(0, 0, 0, 255));
        ancien.fill_rect(
            resvg::tiny_skia::Rect::from_xywh(8.0, 8.0, 8.0, 8.0).unwrap(),
            &resvg::tiny_skia::Paint { shader: resvg::tiny_skia::Shader::SolidColor(Color::from_rgba8(0, 200, 0, 255)), ..Default::default() },
            resvg::tiny_skia::Transform::identity(),
            None,
        );
        let tete = Pixmap::decode_png(&tete_png(&ancien.encode_png().unwrap(), 64).unwrap()).unwrap();
        assert_eq!(tete.pixel(32, 32).unwrap().green(), 200);
    }

    #[test]
    fn uuid_dashes() {
        assert_eq!(
            dashed_uuid("1439f2f7a58a4b338949faa4710911c1"),
            "1439f2f7-a58a-4b33-8949-faa4710911c1"
        );
        assert_eq!(dashed_uuid("court"), "court");
    }
}

#[cfg(test)]
mod tests_quota {
    use super::*;

    #[test]
    fn limites_par_adresse_et_globale() {
        let mut q = Quota::default();
        for _ in 0..MAX_PAR_ADRESSE {
            assert!(q.prendre(Some("1.2.3.4")).is_ok());
        }
        assert_eq!(q.prendre(Some("1.2.3.4")), Err(Refus::Adresse));
        // une autre adresse a encore droit à ses recherches, jusqu'à la limite du site
        let mut n = MAX_PAR_ADRESSE;
        let mut i = 0;
        while n < MAX_GLOBAL {
            assert!(q.prendre(Some(&format!("10.0.0.{}", i / MAX_PAR_ADRESSE))).is_ok());
            n += 1;
            i += 1;
        }
        assert_eq!(q.prendre(None), Err(Refus::Site));
        // après un 429 de Mojang, plus rien pendant la pause
        let mut q = Quota { pause: Some(Instant::now()), ..Quota::default() };
        assert_eq!(q.prendre(None), Err(Refus::Site));
    }
}
