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
//! Bug tracker : les joueurs signalent un bug (`/report-bug`), avec des captures d'écran, et
//! tout le monde voit les bugs signalés et leur avancement (`/bugs`, `/bugs/<n>`). L'équipe les
//! trie depuis le tableau de bord (`/admin/bugs`) : statut, réponse, masquer, supprimer, bannir.
//!
//! Pour signaler, il faut se connecter avec son Mist ID (id.mistly.cc, client `mistly-web` :
//! code d'autorisation + PKCE S256, retour exact sur `<SITE_URL>/bugs/auth/callback`) : chaque
//! rapport a un auteur, qu'on peut bannir en cas d'abus. Le jeton d'accès reçu est vérifié avec la
//! clé publique (`MISTID_PUBLIC_KEY`, voir `mistid.rs`) puis oublié. Sans cette clé, la liste reste
//! visible mais on ne peut pas signaler. Les rapports d'avant (comptes Discord) gardent leur auteur.
//!
//! Sécurité :
//! - pas de base SQL : tout est gardé dans `bugs/bugs.json` (dans `MISTY_CACHE_DIR`), lu et écrit
//!   par serde ; aucune requête n'est construite à partir de ce que le joueur écrit, il n'y a donc
//!   rien à injecter. Les textes sont nettoyés (caractères de contrôle retirés, longueur bornée) et
//!   les pages les échappent (maud) : pas de HTML ni de script possible ;
//! - images : PNG, JPEG ou WebP reconnus à leurs premiers octets (pas au nom ni au type annoncé),
//!   5 Mo chacune, 4 au plus ; enregistrées sous un nom aléatoire, servies avec leur vrai type,
//!   `nosniff` et une CSP qui interdit tout script. Les métadonnées EXIF (position GPS…) des PNG
//!   et JPEG sont retirées ;
//! - session : cookie signé (HMAC-SHA256, clé tirée au hasard et gardée dans `bugs/session.key`),
//!   `HttpOnly`, `Secure`, `SameSite=Lax`, 7 jours ; le jeton Mist ID n'est jamais gardé. Le
//!   paramètre `state` d'OAuth2 empêche une connexion forcée, PKCE le vol du code ;
//!   les formulaires vérifient l'en-tête `Origin` ;
//! - captcha Cloudflare Turnstile à l'envoi du formulaire (`captcha.rs`), s'il est réglé ;
//! - débit : 3 rapports par 10 minutes et 10 par jour pour un compte, 20 par jour pour une adresse.
//!
//! Issues GitHub : chaque nouveau rapport ouvre une issue dans le dépôt de sa partie (launcher,
//! client, site ; « Autre » va au launcher), avec un lien vers le rapport. Elles sont ouvertes par
//! Mistly Bot (GitHub App, voir `bot.rs` : `GITHUB_APP_ID` + `GITHUB_APP_PRIVATE_KEY`), sinon avec un
//! jeton qui peut écrire les issues de ces dépôts : `GITHUB_ISSUES_TOKEN` (sinon `GITHUB_TOKEN`), qui
//! sert aussi de secours si l'App échoue. Sans App ni jeton, ou
//! si GitHub refuse, le rapport reste sur le site comme avant. Les mentions (`@nom`) du texte sont
//! neutralisées : un rapport ne peut notifier personne sur GitHub.

use axum::extract::{Multipart, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::Rng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use crate::AppState;
use crate::captcha::Captcha;
use crate::i18n;
use crate::registre::maintenant;

pub const MAX_TITRE: usize = 120;
pub const MIN_TITRE: usize = 5;
pub const MAX_DESCRIPTION: usize = 5_000;
pub const MIN_DESCRIPTION: usize = 20;
pub const MAX_VERSION: usize = 40;
pub const MAX_REPONSE: usize = 3_000;
pub const MAX_IMAGES: usize = 4;
pub const MAX_IMAGE: usize = 5 * 1024 * 1024;
/// Corps d'un formulaire de rapport (4 images et le texte).
pub const MAX_CORPS: usize = MAX_IMAGES * MAX_IMAGE + 256 * 1024;
/// Au-delà, les nouveaux rapports sont refusés (protection du disque).
const MAX_BUGS: usize = 20_000;
/// Bugs par page dans la liste.
pub const PAR_PAGE: usize = 20;

const COOKIE: &str = "mistly_bugs";
const COOKIE_ETAT: &str = "mistly_bugs_state";
/// Le client du site chez Mistly ID (`APPLICATIONS` de Mistly-ID, `src/oauth.rs`).
const CLIENT_MISTID: &str = "mistly-web";
/// Devant l'identifiant d'un auteur connecté par Mist ID (les anciens sont des identifiants Discord).
pub const PREFIXE_MISTID: &str = "mistid:";
const SESSION: u64 = 7 * 24 * 3600;

// ---------- Données ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Statut {
    Open,
    Confirmed,
    InProgress,
    Fixed,
    Closed,
}

impl Statut {
    pub const TOUS: [Statut; 5] = [Statut::Open, Statut::Confirmed, Statut::InProgress, Statut::Fixed, Statut::Closed];

    pub fn code(self) -> &'static str {
        match self {
            Statut::Open => "open",
            Statut::Confirmed => "confirmed",
            Statut::InProgress => "in_progress",
            Statut::Fixed => "fixed",
            Statut::Closed => "closed",
        }
    }

    pub fn depuis(code: &str) -> Option<Self> {
        Self::TOUS.into_iter().find(|s| s.code() == code)
    }

    /// (français, anglais)
    pub fn nom(self) -> (&'static str, &'static str) {
        match self {
            Statut::Open => ("Ouvert", "Open"),
            Statut::Confirmed => ("Confirmé", "Confirmed"),
            Statut::InProgress => ("En cours", "In progress"),
            Statut::Fixed => ("Corrigé", "Fixed"),
            Statut::Closed => ("Fermé", "Closed"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Categorie {
    Launcher,
    Client,
    Web,
    Installer,
    Id,
    Other,
}

impl Categorie {
    pub const TOUTES: [Categorie; 6] = [Categorie::Launcher, Categorie::Client, Categorie::Installer, Categorie::Id, Categorie::Web, Categorie::Other];

    pub fn code(self) -> &'static str {
        match self {
            Categorie::Launcher => "launcher",
            Categorie::Client => "client",
            Categorie::Web => "web",
            Categorie::Installer => "installer",
            Categorie::Id => "id",
            Categorie::Other => "other",
        }
    }

    pub fn depuis(code: &str) -> Option<Self> {
        Self::TOUTES.into_iter().find(|c| c.code() == code)
    }

    /// (français, anglais)
    pub fn nom(self) -> (&'static str, &'static str) {
        match self {
            Categorie::Launcher => ("Mistly Launcher", "Mistly Launcher"),
            Categorie::Client => ("Mistly Client (en jeu)", "Mistly Client (in game)"),
            Categorie::Web => ("Site mistly.cc", "mistly.cc website"),
            Categorie::Installer => ("Mistly Installer", "Mistly Installer"),
            Categorie::Id => ("Mist ID (compte Mistly)", "Mist ID (Mistly account)"),
            Categorie::Other => ("Autre", "Other"),
        }
    }
}

/// Un compte Mist ID (`mistid:<id>`), ou Discord pour les rapports d'avant : seulement ce qui sert
/// à l'afficher et à le bannir.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Auteur {
    /// `mistid:<Mist ID>`, ou identifiant Discord (chiffres)
    pub id: String,
    pub nom: String,
    /// Mist ID : pseudo du compte premium (sa tête sert d'avatar). Discord : empreinte de l'avatar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar: Option<String>,
}

impl Auteur {
    /// L'avatar : une adresse de ce site (`/…`) ou de Discord.
    pub fn avatar_url(&self) -> String {
        if self.id.starts_with(PREFIXE_MISTID) {
            return match &self.avatar {
                Some(p) => format!("/head/{p}"),
                None => "/assets/icone.png".into(),
            };
        }
        match &self.avatar {
            Some(a) => format!("https://cdn.discordapp.com/avatars/{}/{a}.png?size=64", self.id),
            None => "https://cdn.discordapp.com/embed/avatars/0.png".into(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Bug {
    pub id: u64,
    pub titre: String,
    pub description: String,
    pub categorie: Categorie,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub statut: Statut,
    pub auteur: Auteur,
    /// Noms des images (dans `bugs/images/`)
    #[serde(default)]
    pub images: Vec<String>,
    /// Secondes Unix
    pub cree: u64,
    pub maj: u64,
    /// Réponse publique de l'équipe
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reponse: Option<String>,
    /// Masqué par l'équipe : n'apparaît plus sur le site
    #[serde(default)]
    pub masque: bool,
    /// Issue GitHub ouverte pour ce rapport (`https://github.com/<dépôt>/issues/<n>`)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Banni {
    pub nom: String,
    pub raison: String,
    pub quand: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct Donnees {
    #[serde(default)]
    bugs: Vec<Bug>,
    /// Identifiant Discord → bannissement
    #[serde(default)]
    bannis: BTreeMap<String, Banni>,
    /// `mistid:<id>` → date de la déconnexion demandée depuis id.mistly.cc : les sessions
    /// ouvertes avant ne valent plus
    #[serde(default)]
    deconnexions: BTreeMap<String, u64>,
}

/// Ouverture des issues GitHub : Mistly Bot ou jeton, et dépôt de chaque partie.
struct Issues {
    api: String,
    /// Mistly Bot (GitHub App), essayé d'abord
    app: Option<crate::bot::App>,
    /// Jeton personnel : sans App, ou si elle échoue
    jeton: Option<String>,
    launcher: String,
    client: String,
    site: String,
    installateur: String,
    id: String,
}

impl Issues {
    fn depuis_env() -> Option<Self> {
        let lire = |cle: &str| std::env::var(cle).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let jeton = lire("GITHUB_ISSUES_TOKEN").or_else(|| lire("GITHUB_TOKEN"));
        let app = crate::bot::App::depuis_env();
        if app.is_none() && jeton.is_none() {
            return None;
        }
        Some(Self {
            app,
            api: lire("GITHUB_API").unwrap_or_else(|| "https://api.github.com".into()).trim_end_matches('/').to_string(),
            jeton,
            launcher: lire("MISTY_REPO").unwrap_or_else(|| "Mistly-MC/Mistly-Launcher".into()),
            client: lire("CLIENT_REPO").unwrap_or_else(|| "Mistly-MC/Mistly-Client".into()),
            site: lire("WEB_REPO").unwrap_or_else(|| "Mistly-MC/Mistly-Web".into()),
            installateur: lire("INSTALLER_REPO").unwrap_or_else(|| "Mistly-MC/Mistly-Installer".into()),
            id: lire("ID_REPO").unwrap_or_else(|| "Mistly-MC/Mistly-ID".into()),
        })
    }

    fn depot(&self, c: Categorie) -> &str {
        match c {
            Categorie::Client => &self.client,
            Categorie::Web => &self.site,
            Categorie::Installer => &self.installateur,
            Categorie::Id => &self.id,
            Categorie::Launcher | Categorie::Other => &self.launcher,
        }
    }
}

/// Texte d'un joueur dans une issue : les mentions (`@nom`) ne notifient personne.
fn sans_mentions(texte: &str) -> String {
    texte.replace('@', "@\u{2060}")
}

/// Titre et corps (Markdown) de l'issue d'un rapport.
fn contenu_issue(b: &Bug, site: &str) -> (String, String) {
    let titre = format!("[Bug #{}] {}", b.id, sans_mentions(&b.titre));
    let auteur: String = sans_mentions(&b.auteur.nom).chars().filter(|c| !"|*_[]<>`\\".contains(*c)).collect();
    let version = b.version.as_deref().map(|v| format!("`{}`", v.replace(['`', '|'], ""))).unwrap_or_else(|| "—".into());
    let mut corps = format!(
        "Reported on the [Mistly bug tracker]({site}/bugs/{id}) by **{auteur}**.\n\n| Area | Version |\n|---|---|\n| {cat} | {version} |\n\n### Description\n\n",
        id = b.id,
        cat = b.categorie.nom().1,
    );
    for ligne in sans_mentions(&b.description).lines() {
        corps.push_str("> ");
        corps.push_str(ligne);
        corps.push('\n');
    }
    if !b.images.is_empty() {
        corps.push_str("\n### Screenshots\n\n");
        for n in &b.images {
            corps.push_str(&format!("![screenshot]({site}/bugs/img/{n})\n"));
        }
    }
    corps.push_str(&format!("\n---\n<sub>Opened automatically by mistly.cc from bug #{}.</sub>\n", b.id));
    (titre, corps)
}

/// La connexion Mist ID.
struct OAuth {
    /// `https://id.mistly.cc` (`MISTID_ISSUER`)
    emetteur: String,
    /// `<SITE_URL>/bugs/auth/callback`
    redirection: String,
}

pub struct Bugs {
    donnees: RwLock<Donnees>,
    /// `bugs/` dans le dossier des données (None : rien n'est écrit, pour les tests)
    dossier: Option<PathBuf>,
    oauth: Option<OAuth>,
    /// Ouverture des issues GitHub (None : pas de jeton)
    issues: Option<Issues>,
    /// Captcha du formulaire (None : pas de clés)
    captcha: Option<Captcha>,
    /// Clé des cookies de session
    cle: Vec<u8>,
    http: reqwest::Client,
    /// Clé (compte ou adresse) → heures de ses derniers rapports
    debit: Mutex<HashMap<String, Vec<Instant>>>,
}

impl Bugs {
    pub fn new(site_url: &str) -> Self {
        let dossier = if cfg!(test) {
            None
        } else {
            Some(
                std::env::var_os("MISTY_CACHE_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| std::env::temp_dir().join("misty-site"))
                    .join("bugs"),
            )
        };
        let lire = |cle: &str| std::env::var(cle).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        // comme `mistid.rs` : sans la clé publique, pas de connexion
        let oauth = lire("MISTID_PUBLIC_KEY").map(|_| OAuth {
            emetteur: lire("MISTID_ISSUER").unwrap_or_else(|| "https://id.mistly.cc".into()).trim_end_matches('/').to_string(),
            redirection: format!("{site_url}/bugs/auth/callback"),
        });
        let mut bugs = Self::avec(dossier, oauth);
        bugs.issues = Issues::depuis_env();
        bugs.captcha = Captcha::depuis_env(site_url);
        bugs
    }

    fn avec(dossier: Option<PathBuf>, oauth: Option<OAuth>) -> Self {
        let donnees = dossier
            .as_ref()
            .and_then(|d| std::fs::read(d.join("bugs.json")).ok())
            .and_then(|o| serde_json::from_slice(&o).ok())
            .unwrap_or_default();
        if let Some(d) = &dossier {
            let _ = std::fs::create_dir_all(d.join("images"));
        }
        let cle = cle_de_session(dossier.as_deref());
        let http = crate::http()
            .user_agent("misty-site (bug tracker)")
            .timeout(Duration::from_secs(15))
            .build()
            .expect("client HTTP");
        Self { donnees: RwLock::new(donnees), dossier, oauth, issues: None, captcha: None, cle, http, debit: Mutex::default() }
    }

    /// La connexion Mist ID est réglée : on peut signaler.
    pub fn actif(&self) -> bool {
        self.oauth.is_some()
    }

    fn ecrire(&self, d: &Donnees) {
        let Some(dossier) = &self.dossier else { return };
        let Ok(json) = serde_json::to_vec_pretty(d) else { return };
        let tmp = dossier.join("bugs.json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, dossier.join("bugs.json"));
        }
    }

    fn modifier<R>(&self, f: impl FnOnce(&mut Donnees) -> R) -> R {
        let mut d = self.donnees.write().unwrap();
        let r = f(&mut d);
        self.ecrire(&d);
        r
    }

    /// Les bugs visibles (ou tous pour l'équipe), du plus récent au plus ancien.
    pub fn liste(&self, tous: bool, statut: Option<Statut>, categorie: Option<Categorie>) -> Vec<Bug> {
        let d = self.donnees.read().unwrap();
        d.bugs
            .iter()
            .rev()
            .filter(|b| tous || !b.masque)
            .filter(|b| statut.is_none_or(|s| b.statut == s))
            .filter(|b| categorie.is_none_or(|c| b.categorie == c))
            .cloned()
            .collect()
    }

    /// Nombre de bugs visibles par statut.
    pub fn comptes(&self) -> BTreeMap<&'static str, usize> {
        let d = self.donnees.read().unwrap();
        let mut c = BTreeMap::new();
        for b in d.bugs.iter().filter(|b| !b.masque) {
            *c.entry(b.statut.code()).or_insert(0) += 1;
        }
        c
    }

    pub fn bug(&self, id: u64) -> Option<Bug> {
        self.donnees.read().unwrap().bugs.iter().find(|b| b.id == id).cloned()
    }

    pub fn bannis(&self) -> Vec<(String, Banni)> {
        self.donnees.read().unwrap().bannis.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    pub fn banni(&self, id: &str) -> Option<Banni> {
        self.donnees.read().unwrap().bannis.get(id).cloned()
    }

    /// Un rapport de plus pour `cles` (compte, adresse) : refusé si l'une a dépassé son débit.
    fn debit_ok(&self, compte: &str, adresse: &str) -> bool {
        let mut d = self.debit.lock().unwrap();
        d.retain(|_, v| {
            v.retain(|t| t.elapsed() < Duration::from_secs(24 * 3600));
            !v.is_empty()
        });
        let compte_cle = format!("u:{compte}");
        let ip_cle = format!("ip:{adresse}");
        let recents = |v: Option<&Vec<Instant>>, fenetre: u64| v.map_or(0, |v| v.iter().filter(|t| t.elapsed() < Duration::from_secs(fenetre)).count());
        if recents(d.get(&compte_cle), 600) >= 3 || recents(d.get(&compte_cle), 86_400) >= 10 || recents(d.get(&ip_cle), 86_400) >= 20 {
            return false;
        }
        d.entry(compte_cle).or_default().push(Instant::now());
        d.entry(ip_cle).or_default().push(Instant::now());
        true
    }

    fn ajouter(&self, mut bug: Bug) -> Option<u64> {
        self.modifier(|d| {
            if d.bugs.len() >= MAX_BUGS {
                return None;
            }
            bug.id = d.bugs.iter().map(|b| b.id).max().unwrap_or(0) + 1;
            let id = bug.id;
            d.bugs.push(bug);
            Some(id)
        })
    }

    /// Changements de l'équipe. Renvoie le titre du bug (pour le journal), None s'il n'existe pas.
    pub fn changer(&self, id: u64, f: impl FnOnce(&mut Bug)) -> Option<String> {
        self.modifier(|d| {
            let b = d.bugs.iter_mut().find(|b| b.id == id)?;
            f(b);
            b.maj = maintenant();
            Some(b.titre.clone())
        })
    }

    /// Supprime un bug et ses images.
    pub fn supprimer(&self, id: u64) -> Option<String> {
        let bug = self.modifier(|d| {
            let i = d.bugs.iter().position(|b| b.id == id)?;
            Some(d.bugs.remove(i))
        })?;
        if let Some(dossier) = &self.dossier {
            for n in &bug.images {
                if nom_image_valide(n) {
                    let _ = std::fs::remove_file(dossier.join("images").join(n));
                }
            }
        }
        Some(bug.titre)
    }

    /// Bannit un compte ; `masquer` : ses rapports disparaissent aussi du site.
    pub fn bannir(&self, id: &str, raison: &str, masquer: bool) -> Option<String> {
        let raison = nettoyer(raison, 300, false);
        self.modifier(|d| {
            let nom = d.bugs.iter().rev().find(|b| b.auteur.id == id).map(|b| b.auteur.nom.clone()).unwrap_or_else(|| id.to_string());
            if masquer {
                for b in d.bugs.iter_mut().filter(|b| b.auteur.id == id) {
                    b.masque = true;
                }
            }
            d.bannis.insert(id.to_string(), Banni { nom: nom.clone(), raison, quand: maintenant() });
            Some(nom)
        })
    }

    pub fn debannir(&self, id: &str) -> Option<String> {
        self.modifier(|d| d.bannis.remove(id).map(|b| b.nom))
    }

    /// Ouvre l'issue GitHub d'un rapport et garde son adresse. Une erreur est seulement notée.
    pub async fn ouvrir_issue(&self, b: &Bug, site: &str) {
        let Some(gh) = &self.issues else { return };
        let depot = gh.depot(b.categorie);
        let (titre, corps) = contenu_issue(b, site);
        let mut jeton = gh.jeton.clone();
        if let Some(app) = &gh.app {
            match app.jeton(&self.http, &gh.api, depot).await {
                Ok(j) => jeton = Some(j),
                Err(e) => eprintln!("Mistly Bot ({depot}) : {e}{}", if jeton.is_some() { ", jeton personnel à la place" } else { "" }),
            }
        }
        let Some(jeton) = jeton else { return };
        let reponse = self
            .http
            .post(format!("{}/repos/{depot}/issues", gh.api))
            .bearer_auth(&jeton)
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .json(&serde_json::json!({ "title": titre, "body": corps, "labels": ["bug"] }))
            .send()
            .await;
        let url = match reponse {
            Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.ok().and_then(|v| v["html_url"].as_str().map(str::to_string)),
            Ok(r) => {
                eprintln!("Issue GitHub du bug #{} ({depot}) : réponse {}", b.id, r.status());
                None
            }
            Err(e) => {
                eprintln!("Issue GitHub du bug #{} ({depot}) : {e}", b.id);
                None
            }
        };
        // seulement une adresse d'issue GitHub (elle est affichée en lien)
        if let Some(url) = url.filter(|u| u.starts_with("https://github.com/") && u.len() < 200) {
            self.modifier(|d| {
                if let Some(bug) = d.bugs.iter_mut().find(|x| x.id == b.id) {
                    bug.issue = Some(url);
                }
            });
        }
    }

    // ---------- Session ----------

    /// Déconnecte ce Mist ID du bug tracker partout (« Sign out » de mistly.cc dans les services
    /// connectés d'id.mistly.cc) : ses sessions ouvertes jusqu'ici ne valent plus.
    pub fn deconnecter_mistid(&self, mistid: &str) {
        let cle = format!("{PREFIXE_MISTID}{mistid}");
        let t = maintenant();
        self.modifier(|d| {
            // les plus vieilles ne servent plus (une session dure SESSION)
            d.deconnexions.retain(|_, v| *v + SESSION > t);
            d.deconnexions.insert(cle, t);
        });
    }

    fn signer(&self, texte: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(&self.cle).expect("HMAC accepte toute clé");
        mac.update(texte.as_bytes());
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
    }

    fn session(&self, a: &Auteur) -> String {
        let corps = serde_json::json!({ "id": a.id, "nom": a.nom, "avatar": a.avatar, "fin": maintenant() + SESSION });
        let b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(corps.to_string());
        format!("{b64}.{}", self.signer(&b64))
    }

    /// Le compte Discord connecté (cookie de session valide).
    pub fn connecte(&self, entetes: &HeaderMap) -> Option<Auteur> {
        if !self.actif() {
            return None;
        }
        let valeur = cookie(entetes, COOKIE)?;
        let (b64, sig) = valeur.split_once('.')?;
        if !egal(&self.signer(b64), sig) {
            return None;
        }
        let corps: serde_json::Value = serde_json::from_slice(&base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(b64).ok()?).ok()?;
        let fin = corps["fin"].as_u64()?;
        if fin <= maintenant() {
            return None;
        }
        let id = corps["id"].as_str()?;
        if self.donnees.read().unwrap().deconnexions.get(id).is_some_and(|&t| fin.saturating_sub(SESSION) <= t) {
            return None;
        }
        Some(Auteur {
            id: corps["id"].as_str()?.to_string(),
            nom: corps["nom"].as_str()?.to_string(),
            avatar: corps["avatar"].as_str().map(str::to_string),
        })
    }
}

// ---------- Outils ----------

/// La clé des sessions : tirée au hasard une fois, gardée dans `bugs/session.key` (les sessions
/// survivent à un redémarrage). Sans dossier (tests) ou illisible : une nouvelle à chaque fois.
fn cle_de_session(dossier: Option<&std::path::Path>) -> Vec<u8> {
    let chemin = dossier.map(|d| d.join("session.key"));
    if let Some(c) = chemin.as_ref().and_then(|c| std::fs::read(c).ok()).filter(|c| c.len() == 32) {
        return c;
    }
    let mut c = vec![0u8; 32];
    rand::rng().fill(&mut c[..]);
    if let Some(chemin) = &chemin {
        let tmp = chemin.with_extension("tmp");
        if std::fs::write(&tmp, &c).is_ok() {
            let _ = std::fs::rename(&tmp, chemin);
        }
    }
    c
}

/// Comparaison en temps constant.
fn egal(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn cookie(entetes: &HeaderMap, nom: &str) -> Option<String> {
    entetes
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == nom)
        .map(|(_, v)| v.to_string())
}

/// Un formulaire envoyé depuis une autre origine est refusé.
fn meme_origine(entetes: &HeaderMap) -> bool {
    let Some(origine) = entetes.get(header::ORIGIN).and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let hote = entetes
        .get("x-forwarded-host")
        .or_else(|| entetes.get(header::HOST))
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    origine.split_once("://").is_some_and(|(_, h)| h == hote)
}

/// Texte nettoyé : caractères de contrôle retirés (sauf les retours à la ligne si `lignes`),
/// espaces en trop enlevés, coupé à `max` caractères.
pub fn nettoyer(texte: &str, max: usize, lignes: bool) -> String {
    let propre: String = texte
        .replace("\r\n", "\n")
        .replace('\t', "    ")
        .chars()
        .filter(|c| (lignes && *c == '\n') || !c.is_control())
        // caractères invisibles qui servent à tromper (sens d'écriture, espaces de largeur nulle)
        .filter(|c| !matches!(*c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}'))
        .collect();
    let propre = if lignes {
        // trois lignes vides au plus d'affilée
        let mut s = String::new();
        let mut vides = 0;
        for l in propre.lines() {
            let l = l.trim_end();
            vides = if l.is_empty() { vides + 1 } else { 0 };
            if vides <= 2 {
                s.push_str(l);
                s.push('\n');
            }
        }
        s.trim().to_string()
    } else {
        propre.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    propre.chars().take(max).collect()
}

/// Nom d'image produit par le site : 32 chiffres hexadécimaux et l'extension.
pub fn nom_image_valide(nom: &str) -> bool {
    let Some((base, ext)) = nom.split_once('.') else { return false };
    base.len() == 32 && base.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()) && matches!(ext, "png" | "jpg" | "webp")
}

/// Type d'image reconnu à ses premiers octets : (extension, type MIME).
pub fn type_image(o: &[u8]) -> Option<(&'static str, &'static str)> {
    if o.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(("png", "image/png"))
    } else if o.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(("jpg", "image/jpeg"))
    } else if o.len() > 12 && &o[0..4] == b"RIFF" && &o[8..12] == b"WEBP" {
        Some(("webp", "image/webp"))
    } else {
        None
    }
}

/// Retire les métadonnées d'un PNG (EXIF, textes) : seuls les morceaux d'image sont gardés.
fn png_sans_metadonnees(o: &[u8]) -> Option<Vec<u8>> {
    let mut sortie = o.get(..8)?.to_vec();
    let mut i = 8;
    while i + 12 <= o.len() {
        let long = u32::from_be_bytes(o[i..i + 4].try_into().ok()?) as usize;
        let fin = i.checked_add(12)?.checked_add(long)?;
        let morceau = o.get(i..fin)?;
        let genre = &morceau[4..8];
        if !matches!(genre, b"eXIf" | b"tEXt" | b"iTXt" | b"zTXt" | b"tIME") {
            sortie.extend_from_slice(morceau);
        }
        i = fin;
        if genre == b"IEND" {
            return Some(sortie);
        }
    }
    None
}

/// Retire les métadonnées d'un JPEG (APP1 : EXIF et XMP, APP13 : IPTC, commentaires).
fn jpeg_sans_metadonnees(o: &[u8]) -> Option<Vec<u8>> {
    let mut sortie = vec![0xFF, 0xD8];
    let mut i = 2;
    loop {
        if *o.get(i)? != 0xFF {
            return None;
        }
        let marque = *o.get(i + 1)?;
        if marque == 0xFF {
            i += 1;
            continue;
        }
        // début des données de l'image : le reste est copié tel quel
        if marque == 0xDA {
            sortie.extend_from_slice(&o[i..]);
            return Some(sortie);
        }
        if (0xD0..=0xD7).contains(&marque) || marque == 0x01 {
            sortie.extend_from_slice(&o[i..i + 2]);
            i += 2;
            continue;
        }
        let long = u16::from_be_bytes([*o.get(i + 2)?, *o.get(i + 3)?]) as usize;
        let fin = i + 2 + long;
        let segment = o.get(i..fin)?;
        if !matches!(marque, 0xE1 | 0xED | 0xFE) {
            sortie.extend_from_slice(segment);
        }
        i = fin;
    }
}

fn redirection(vers: &str) -> Response {
    let mut res = StatusCode::SEE_OTHER.into_response();
    if let Ok(v) = HeaderValue::from_str(vers) {
        res.headers_mut().insert(header::LOCATION, v);
    }
    res.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    res
}

fn ajouter_cookie(res: &mut Response, valeur: String) {
    if let Ok(v) = HeaderValue::from_str(&valeur) {
        res.headers_mut().append(header::SET_COOKIE, v);
    }
}

fn encoder(texte: &str) -> String {
    texte
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Corps `application/x-www-form-urlencoded`.
fn formulaire_url(champs: &[(&str, &str)]) -> String {
    champs.iter().map(|(k, v)| format!("{}={}", encoder(k), encoder(v))).collect::<Vec<_>>().join("&")
}

/// Page interne vers laquelle revenir après la connexion (jamais une autre adresse).
fn retour_valide(chemin: Option<&str>) -> &str {
    match chemin {
        Some(c) if c.starts_with('/') && !c.starts_with("//") && !c.contains('\\') && c.len() < 200 => c,
        _ => "/report-bug",
    }
}

// ---------- Pages publiques ----------

#[derive(Deserialize, Default)]
pub struct Filtres {
    lang: Option<String>,
    status: Option<String>,
    category: Option<String>,
    page: Option<usize>,
    /// Message après une action (`sent`, `login`, `banned`…)
    msg: Option<String>,
    next: Option<String>,
}

fn contexte<'a>(state: &'a AppState, lang: i18n::Lang, chemin: &'a str) -> crate::views::layout::Page<'a> {
    crate::views::layout::Page {
        lang,
        tr: lang.tr(),
        path: chemin,
        release_count: None,
        repo: state.github.repo(),
        scene: &state.scene,
        site_url: &state.site_url,
        base: "",
        boutique: false,
        docs: false,
    }
}

fn html(markup: maud::Markup) -> Response {
    let mut res = markup.into_response();
    let h = res.headers_mut();
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache, private"));
    h.insert(header::VARY, HeaderValue::from_static("Cookie, Accept-Language"));
    res
}

/// `/bugs` : la liste des bugs signalés.
pub async fn liste(State(state): State<Arc<AppState>>, Query(q): Query<Filtres>, entetes: HeaderMap) -> Response {
    let (lang, _) = i18n::negotiate(q.lang.as_deref(), &entetes);
    let statut = q.status.as_deref().and_then(Statut::depuis);
    let categorie = q.category.as_deref().and_then(Categorie::depuis);
    let tous = state.bugs.liste(false, statut, categorie);
    let pages = tous.len().div_ceil(PAR_PAGE).max(1);
    let page = q.page.unwrap_or(1).clamp(1, pages);
    let morceau: Vec<Bug> = tous.into_iter().skip((page - 1) * PAR_PAGE).take(PAR_PAGE).collect();
    let p = contexte(&state, lang, "/bugs");
    let vue = crate::views::bugs::Liste {
        bugs: &morceau,
        comptes: state.bugs.comptes(),
        statut,
        categorie,
        page,
        pages,
        connecte: state.bugs.connecte(&entetes),
    };
    html(crate::views::bugs::liste(&p, &vue))
}

/// `/bugs/<n>` : un bug.
pub async fn detail(State(state): State<Arc<AppState>>, Path(id): Path<String>, Query(q): Query<Filtres>, entetes: HeaderMap, uri: axum::http::Uri) -> Response {
    let bug = id.parse::<u64>().ok().and_then(|id| state.bugs.bug(id)).filter(|b| !b.masque);
    let Some(bug) = bug else {
        return crate::routes::not_found(State(state), uri, entetes).await;
    };
    let (lang, _) = i18n::negotiate(q.lang.as_deref(), &entetes);
    let chemin = format!("/bugs/{}", bug.id);
    let p = contexte(&state, lang, &chemin);
    html(crate::views::bugs::detail(&p, &bug, q.msg.as_deref()))
}

/// `/report-bug` : le formulaire (connexion Discord d'abord).
pub async fn formulaire(State(state): State<Arc<AppState>>, Query(q): Query<Filtres>, entetes: HeaderMap) -> Response {
    let (lang, _) = i18n::negotiate(q.lang.as_deref(), &entetes);
    let p = contexte(&state, lang, "/report-bug");
    let compte = state.bugs.connecte(&entetes);
    let banni = compte.as_ref().and_then(|c| state.bugs.banni(&c.id));
    let cle = state.bugs.captcha.as_ref().map(|c| c.cle_site.as_str());
    let mut res = html(crate::views::bugs::formulaire(&p, state.bugs.actif(), compte.as_ref(), banni.as_ref(), q.msg.as_deref(), cle));
    if cle.is_some() && compte.is_some() {
        res.headers_mut().insert(header::CONTENT_SECURITY_POLICY, crate::csp(true));
    }
    res
}

/// Erreur du formulaire : retour au formulaire avec un message.
fn erreur(code: &str) -> Response {
    redirection(&format!("/report-bug?msg={}", encoder(code)))
}

/// `POST /report-bug` : un nouveau rapport (multipart : texte et images).
pub async fn envoyer(State(state): State<Arc<AppState>>, entetes: HeaderMap, mut corps: Multipart) -> Response {
    if !meme_origine(&entetes) {
        return (StatusCode::FORBIDDEN, "Origin refused").into_response();
    }
    let Some(auteur) = state.bugs.connecte(&entetes) else {
        return erreur("login");
    };
    if state.bugs.banni(&auteur.id).is_some() {
        return erreur("banned");
    }
    let mut titre = String::new();
    let mut description = String::new();
    let mut categorie = None;
    let mut version = String::new();
    let mut captcha = String::new();
    let mut images: Vec<(Vec<u8>, &'static str)> = Vec::new();
    loop {
        let champ = match corps.next_field().await {
            Ok(Some(c)) => c,
            Ok(None) => break,
            Err(_) => return erreur("too_big"),
        };
        let nom = champ.name().unwrap_or("").to_string();
        match nom.as_str() {
            "title" | "description" | "category" | "version" | "cf-turnstile-response" => {
                let Ok(texte) = champ.text().await else { return erreur("invalid") };
                if texte.len() > MAX_DESCRIPTION * 4 {
                    return erreur("invalid");
                }
                match nom.as_str() {
                    "title" => titre = nettoyer(&texte, MAX_TITRE, false),
                    "description" => description = nettoyer(&texte, MAX_DESCRIPTION, true),
                    "category" => categorie = Categorie::depuis(texte.trim()),
                    "cf-turnstile-response" => captcha = texte,
                    _ => version = nettoyer(&texte, MAX_VERSION, false),
                }
            }
            "images" => {
                let mut champ = champ;
                let mut octets = Vec::new();
                loop {
                    match champ.chunk().await {
                        Ok(Some(m)) => {
                            if octets.len() + m.len() > MAX_IMAGE {
                                return erreur("image_big");
                            }
                            octets.extend_from_slice(&m);
                        }
                        Ok(None) => break,
                        Err(_) => return erreur("too_big"),
                    }
                }
                // champ de fichier laissé vide par le navigateur
                if octets.is_empty() {
                    continue;
                }
                if images.len() >= MAX_IMAGES {
                    return erreur("image_count");
                }
                let Some((ext, _)) = type_image(&octets) else { return erreur("image_type") };
                let octets = match ext {
                    "png" => png_sans_metadonnees(&octets),
                    "jpg" => jpeg_sans_metadonnees(&octets),
                    _ => Some(octets),
                };
                let Some(octets) = octets else { return erreur("image_type") };
                images.push((octets, ext));
            }
            _ => {}
        }
    }
    if titre.chars().count() < MIN_TITRE {
        return erreur("title");
    }
    if description.chars().count() < MIN_DESCRIPTION {
        return erreur("description");
    }
    let Some(categorie) = categorie else { return erreur("category") };
    if let Some(c) = &state.bugs.captcha
        && !c.verifier(&state.bugs.http, &captcha).await
    {
        return erreur("captcha");
    }
    if !state.bugs.debit_ok(&auteur.id, &crate::presence::adresse(&entetes)) {
        return erreur("rate");
    }
    // les images d'abord, sous un nom aléatoire
    let mut noms = Vec::new();
    if let Some(dossier) = &state.bugs.dossier {
        for (octets, ext) in images {
            let mut alea = [0u8; 16];
            rand::rng().fill(&mut alea);
            let nom = format!("{}.{ext}", alea.iter().map(|b| format!("{b:02x}")).collect::<String>());
            if tokio::fs::write(dossier.join("images").join(&nom), octets).await.is_err() {
                return erreur("server");
            }
            noms.push(nom);
        }
    }
    let t = maintenant();
    let bug = Bug {
        id: 0,
        titre,
        description,
        categorie,
        version: Some(version).filter(|v| !v.is_empty()),
        statut: Statut::Open,
        auteur,
        images: noms,
        cree: t,
        maj: t,
        reponse: None,
        masque: false,
        issue: None,
    };
    let Some(id) = state.bugs.ajouter(bug.clone()) else { return erreur("server") };
    // l'issue GitHub d'abord, pour que le message Discord donne son lien
    let etat = state.clone();
    tokio::spawn(async move {
        let bug = Bug { id, ..bug };
        etat.bugs.ouvrir_issue(&bug, &etat.site_url).await;
        etat.discord.bug(&etat.bugs.bug(id).unwrap_or(bug), &etat.site_url).await;
    });
    redirection(&format!("/bugs/{id}?msg=sent"))
}

/// `/bugs/img/<nom>` : une image d'un rapport.
pub async fn image(State(state): State<Arc<AppState>>, Path(nom): Path<String>) -> Response {
    if !nom_image_valide(&nom) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(dossier) = &state.bugs.dossier else { return StatusCode::NOT_FOUND.into_response() };
    let Ok(octets) = tokio::fs::read(dossier.join("images").join(&nom)).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // le type vient du contenu, pas de l'extension
    let Some((_, mime)) = type_image(&octets) else { return StatusCode::NOT_FOUND.into_response() };
    let mut res = octets.into_response();
    let h = res.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    h.insert("x-content-type-options", HeaderValue::from_static("nosniff"));
    h.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; img-src 'self'; sandbox"));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=86400"));
    h.insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("inline"));
    res
}

// ---------- Connexion Mist ID ----------

/// Le vérificateur PKCE (RFC 7636) : 43 caractères tirés au hasard, et son défi S256.
fn pkce() -> (String, String) {
    let mut alea = [0u8; 32];
    rand::rng().fill(&mut alea);
    let verifieur = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(alea);
    let defi = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifieur.as_bytes()));
    (verifieur, defi)
}

/// `/bugs/login` : vers la page « Se connecter avec Mist ID » d'id.mistly.cc.
pub async fn connexion(State(state): State<Arc<AppState>>, Query(q): Query<Filtres>) -> Response {
    let Some(o) = &state.bugs.oauth else { return redirection("/report-bug") };
    let mut alea = [0u8; 24];
    rand::rng().fill(&mut alea);
    let etat = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(alea);
    let (verifieur, defi) = pkce();
    let suite = retour_valide(q.next.as_deref()).to_string();
    let url = format!(
        "{}/oauth/authorize?response_type=code&client_id={CLIENT_MISTID}&redirect_uri={}&state={etat}&code_challenge={defi}&code_challenge_method=S256",
        o.emetteur,
        encoder(&o.redirection),
    );
    let mut res = redirection(&url);
    // l'état, le vérificateur PKCE et la page de retour, signés, pour 10 minutes (HttpOnly)
    let valeur = format!("{etat}~{verifieur}~{}", base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&suite));
    let sig = state.bugs.signer(&valeur);
    ajouter_cookie(&mut res, format!("{COOKIE_ETAT}={valeur}.{sig}; Path=/bugs/auth; Max-Age=600; HttpOnly; Secure; SameSite=Lax"));
    res
}

#[derive(Deserialize)]
pub struct Retour {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// L'auteur d'un jeton d'accès Mist ID vérifié : `mistid:<sub>`, son nom, et son compte premium
/// (pour la tête de l'avatar) s'il en a un.
fn auteur_mistid(r: &serde_json::Value) -> Option<Auteur> {
    let sub = r["sub"].as_str().filter(|s| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'))?;
    let nom = r["name"].as_str().or(r["username"].as_str()).unwrap_or("Mist ID");
    let tete = r["premium"].as_array().and_then(|l| l.first()).and_then(|p| p["name"].as_str()).filter(|n| (3..=16).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_'));
    Some(Auteur { id: format!("{PREFIXE_MISTID}{sub}"), nom: nettoyer(nom, 40, false), avatar: tete.map(str::to_string) })
}

/// `/bugs/auth/callback` : Mistly ID revient ici avec un code, échangé contre un jeton d'accès
/// (vérifié avec la clé publique, puis oublié : rien n'est gardé que la session signée).
pub async fn rappel(State(state): State<Arc<AppState>>, Query(r): Query<Retour>, entetes: HeaderMap) -> Response {
    let Some(o) = &state.bugs.oauth else { return redirection("/report-bug") };
    let effacer = |mut res: Response| {
        ajouter_cookie(&mut res, format!("{COOKIE_ETAT}=; Path=/bugs/auth; Max-Age=0; HttpOnly; Secure; SameSite=Lax"));
        res
    };
    if r.error.is_some() {
        return effacer(erreur("login_cancel"));
    }
    let (Some(code), Some(etat)) = (r.code, r.state) else { return effacer(erreur("login_fail")) };
    let Some(valeur) = cookie(&entetes, COOKIE_ETAT) else { return effacer(erreur("login_fail")) };
    let Some((contenu, sig)) = valeur.rsplit_once('.') else { return effacer(erreur("login_fail")) };
    let mut parties = contenu.splitn(3, '~');
    let (Some(etat_attendu), Some(verifieur), Some(suite)) = (parties.next(), parties.next(), parties.next()) else {
        return effacer(erreur("login_fail"));
    };
    if !egal(&state.bugs.signer(contenu), sig) || !egal(etat_attendu, &etat) {
        return effacer(erreur("login_fail"));
    }
    let suite = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(suite)
        .ok()
        .and_then(|o| String::from_utf8(o).ok())
        .unwrap_or_default();
    let suite = retour_valide(Some(&suite)).to_string();
    if code.len() > 200 {
        return effacer(erreur("login_fail"));
    }
    let reponse = state
        .bugs
        .http
        .post(format!("{}/oauth/token", o.emetteur))
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(formulaire_url(&[
            ("grant_type", "authorization_code"),
            ("client_id", CLIENT_MISTID),
            ("code", code.as_str()),
            ("redirect_uri", o.redirection.as_str()),
            ("code_verifier", verifieur),
        ]))
        .send()
        .await;
    let jeton: Option<String> = match reponse {
        Ok(r) if r.status().is_success() => r.json::<serde_json::Value>().await.ok().and_then(|v| v["access_token"].as_str().map(str::to_string)),
        Ok(r) => {
            eprintln!("Mist ID (bugs) : réponse {}", r.status());
            None
        }
        Err(e) => {
            eprintln!("Mist ID (bugs) : {e}");
            None
        }
    };
    let revendications = jeton.and_then(|j| state.mistid.verifier(&j, maintenant()));
    // seulement un jeton délivré à ce site
    let revendications = revendications.filter(|r| r["client_id"].as_str() == Some(CLIENT_MISTID));
    let Some(auteur) = revendications.as_ref().and_then(auteur_mistid) else { return effacer(erreur("login_fail")) };
    let mut res = effacer(redirection(&suite));
    ajouter_cookie(&mut res, format!("{COOKIE}={}; Path=/; Max-Age={SESSION}; HttpOnly; Secure; SameSite=Lax", state.bugs.session(&auteur)));
    res
}

/// `POST /bugs/logout`
pub async fn deconnexion(entetes: HeaderMap) -> Response {
    if !meme_origine(&entetes) {
        return (StatusCode::FORBIDDEN, "Origin refused").into_response();
    }
    let mut res = redirection("/report-bug");
    ajouter_cookie(&mut res, format!("{COOKIE}=; Path=/; Max-Age=0; HttpOnly; Secure; SameSite=Lax"));
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bugs() -> Bugs {
        Bugs::avec(None, Some(OAuth { emetteur: "https://id.example".into(), redirection: "http://localhost/cb".into() }))
    }

    #[test]
    fn auteur_d_un_mist_id() {
        let r = serde_json::json!({ "sub": "Ab_c-1", "name": "Joueur", "premium": [{ "name": "Notch" }] });
        let a = auteur_mistid(&r).unwrap();
        assert_eq!((a.id.as_str(), a.nom.as_str()), ("mistid:Ab_c-1", "Joueur"));
        assert_eq!(a.avatar_url(), "/head/Notch");
        // sans compte premium : le logo du site ; un sub étrange est refusé
        let r = serde_json::json!({ "sub": "x", "username": "moi", "premium": [{ "name": "../x" }] });
        assert_eq!(auteur_mistid(&r).unwrap().avatar_url(), "/assets/icone.png");
        assert!(auteur_mistid(&serde_json::json!({ "sub": "a/b" })).is_none());
        // PKCE : défi = SHA-256 du vérificateur, en base64url
        let (v, d) = pkce();
        assert_eq!(v.len(), 43);
        assert_eq!(d, base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(v.as_bytes())));
    }

    #[test]
    fn nettoyage() {
        assert_eq!(nettoyer("  Le\u{202E} jeu\tplante   ", 100, false), "Le jeu plante");
        assert_eq!(nettoyer("a\r\nb\n\n\n\n\nc\u{0}", 100, true), "a\nb\n\n\nc");
        assert_eq!(nettoyer("'; DROP TABLE bugs; --", 100, false), "'; DROP TABLE bugs; --");
        assert_eq!(nettoyer("ééééé", 3, false), "ééé");
    }

    #[test]
    fn noms_d_images() {
        assert!(nom_image_valide("0123456789abcdef0123456789abcdef.png"));
        assert!(!nom_image_valide("../bugs.json"));
        assert!(!nom_image_valide("0123456789abcdef0123456789abcdef.svg"));
        assert!(!nom_image_valide("0123456789ABCDEF0123456789abcdef.png"));
        assert!(!nom_image_valide("0123456789abcdef0123456789abcde/.png"));
    }

    #[test]
    fn types_d_images() {
        assert_eq!(type_image(b"\x89PNG\r\n\x1a\nxxxx").map(|t| t.0), Some("png"));
        assert_eq!(type_image(&[0xFF, 0xD8, 0xFF, 0xE0]).map(|t| t.0), Some("jpg"));
        assert_eq!(type_image(b"RIFF\0\0\0\0WEBPVP8 ").map(|t| t.0), Some("webp"));
        assert_eq!(type_image(b"<svg onload=alert(1)>"), None);
        assert_eq!(type_image(b"GIF89a"), None);
    }

    #[test]
    fn exif_retire() {
        // SOI, APP0, APP1 (EXIF), SOS, données, EOI
        let mut j = vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xE1, 0, 6, b'E', b'x', b'i', b'f'];
        j.extend_from_slice(&[0xFF, 0xDA, 0, 2, 9, 9, 0xFF, 0xD9]);
        let s = jpeg_sans_metadonnees(&j).unwrap();
        assert_eq!(s, vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 4, 1, 2, 0xFF, 0xDA, 0, 2, 9, 9, 0xFF, 0xD9]);
        let morceau = |genre: &[u8], data: &[u8]| {
            let mut m = (data.len() as u32).to_be_bytes().to_vec();
            m.extend_from_slice(genre);
            m.extend_from_slice(data);
            m.extend_from_slice(&[0; 4]);
            m
        };
        let mut p = b"\x89PNG\r\n\x1a\n".to_vec();
        p.extend(morceau(b"IHDR", &[1; 13]));
        p.extend(morceau(b"eXIf", &[7; 5]));
        p.extend(morceau(b"IDAT", &[2; 3]));
        p.extend(morceau(b"IEND", &[]));
        let s = png_sans_metadonnees(&p).unwrap();
        assert!(!s.windows(4).any(|w| w == b"eXIf"));
        assert!(s.windows(4).any(|w| w == b"IDAT"));
        assert!(png_sans_metadonnees(&p[..20]).is_none());
    }

    #[test]
    fn session_signee() {
        let b = bugs();
        let a = Auteur { id: "123".into(), nom: "Joueur".into(), avatar: None };
        let s = b.session(&a);
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_str(&format!("{COOKIE}={s}")).unwrap());
        assert_eq!(b.connecte(&h), Some(a));
        // contenu modifié : refusé
        let (corps, sig) = s.split_once('.').unwrap();
        let faux = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(r#"{"id":"1","nom":"x","fin":99999999999}"#);
        let mut h = HeaderMap::new();
        h.insert(header::COOKIE, HeaderValue::from_str(&format!("{COOKIE}={faux}.{sig}")).unwrap());
        assert_eq!(b.connecte(&h), None);
        assert!(!corps.is_empty());
    }

    #[test]
    fn deconnexion_depuis_mist_id() {
        let b = bugs();
        let a = Auteur { id: "mistid:Ab_c-1".into(), nom: "Joueur".into(), avatar: None };
        let autre = Auteur { id: "mistid:Autre".into(), nom: "Autre".into(), avatar: None };
        let cookie = |a: &Auteur| {
            let mut h = HeaderMap::new();
            h.insert(header::COOKIE, HeaderValue::from_str(&format!("{COOKIE}={}", b.session(a))).unwrap());
            h
        };
        let (h, h_autre) = (cookie(&a), cookie(&autre));
        b.deconnecter_mistid("Ab_c-1");
        // la session ouverte avant ne vaut plus, celle d'un autre Mist ID si
        assert_eq!(b.connecte(&h), None);
        assert_eq!(b.connecte(&h_autre), Some(autre));
    }

    #[test]
    fn retours_internes_seulement() {
        assert_eq!(retour_valide(Some("/bugs/3")), "/bugs/3");
        assert_eq!(retour_valide(Some("//evil.com")), "/report-bug");
        assert_eq!(retour_valide(Some("https://evil.com")), "/report-bug");
        assert_eq!(retour_valide(Some("/\\evil.com")), "/report-bug");
    }

    #[test]
    fn issue_sans_mentions() {
        let a = Auteur { id: "1".into(), nom: "@everyone".into(), avatar: None };
        let bug = Bug { id: 7, titre: "Crash @someone".into(), description: "ligne 1\nping @team".into(), categorie: Categorie::Client, version: Some("1.0.34".into()), statut: Statut::Open, auteur: a, images: vec!["0123456789abcdef0123456789abcdef.png".into()], cree: 1, maj: 1, reponse: None, masque: false, issue: None };
        let (titre, corps) = contenu_issue(&bug, "https://mistly.cc");
        assert_eq!(titre, "[Bug #7] Crash @\u{2060}someone");
        assert!(!corps.replace("@\u{2060}", "").contains('@'));
        assert!(corps.contains("> ping @\u{2060}team"));
        assert!(corps.contains("https://mistly.cc/bugs/7"));
        assert!(corps.contains("https://mistly.cc/bugs/img/0123456789abcdef0123456789abcdef.png"));
        let issues = Issues { api: String::new(), app: None, jeton: None, launcher: "l".into(), client: "c".into(), site: "s".into(), installateur: "i".into(), id: "m".into() };
        assert_eq!(issues.depot(Categorie::Client), "c");
        assert_eq!(issues.depot(Categorie::Installer), "i");
        assert_eq!(issues.depot(Categorie::Id), "m");
        assert_eq!(Categorie::depuis("installer"), Some(Categorie::Installer));
        assert_eq!(Categorie::depuis("id"), Some(Categorie::Id));
        assert_eq!(issues.depot(Categorie::Other), "l");
    }

    #[test]
    fn bannir_et_debit() {
        let b = bugs();
        let a = Auteur { id: "42".into(), nom: "Abus".into(), avatar: None };
        let bug = Bug { id: 0, titre: "Titre".into(), description: "x".repeat(30), categorie: Categorie::Launcher, version: None, statut: Statut::Open, auteur: a.clone(), images: vec![], cree: 1, maj: 1, reponse: None, masque: false, issue: None };
        assert_eq!(b.ajouter(bug.clone()), Some(1));
        assert_eq!(b.ajouter(bug), Some(2));
        assert_eq!(b.liste(false, None, None).len(), 2);
        assert_eq!(b.bannir("42", "spam", true).as_deref(), Some("Abus"));
        assert!(b.banni("42").is_some());
        assert_eq!(b.liste(false, None, None).len(), 0);
        assert_eq!(b.liste(true, None, None).len(), 2);
        assert!(b.debannir("42").is_some());
        assert!(b.debit_ok("7", "1.2.3.4"));
        assert!(b.debit_ok("7", "1.2.3.4"));
        assert!(b.debit_ok("7", "1.2.3.4"));
        assert!(!b.debit_ok("7", "1.2.3.4"));
        assert!(b.debit_ok("8", "1.2.3.4"));
    }
}
