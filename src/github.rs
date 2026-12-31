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
//! Accès aux releases GitHub du launcher.
//!
//! Les pages ne parlent jamais à GitHub : elles lisent un cache en mémoire, rafraîchi en arrière-plan
//! (`rafraichir_en_boucle`). Ainsi une panne ou une lenteur de GitHub (502, 504, coupure réseau) ne
//! ralentit ni ne bloque le site : on sert la dernière liste connue.
//!
//! - délai maximal par requête, et une seule requête à la fois ;
//! - requêtes conditionnelles (ETag) : « rien n'a changé » ne coûte rien au quota de l'API ;
//! - après un échec, attente croissante avant de réessayer (30 s, 1 min, 2 min… jusqu'à 10 min) ;
//! - la dernière liste est gardée sur le disque : après un redémarrage, le site a ses données même si
//!   GitHub ne répond pas ;
//! - une ligne de journal quand GitHub tombe, une quand il revient (au lieu d'une par visite) ;
//! - token refusé (401/403) : on réessaie sans token ;
//! - API indisponible (quota dépassé, panne) : on lit le flux Atom public des releases
//!   (`github.com/<repo>/releases.atom`, qui n'est pas soumis au quota de l'API), complété par la
//!   liste des fichiers de la page de la release ;
//! - les fichiers de la dernière version sont copiés sur le serveur (`miroir`) : les
//!   téléchargements ne dépendent plus de GitHub.

use serde::{Deserialize, Serialize};
use crate::miroir::Miroir;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const USER_AGENT: &str = "misty-site";
/// Rafraîchissement normal.
const RAFRAICHISSEMENT: Duration = Duration::from_secs(300);
/// Attente maximale après des échecs répétés.
const ATTENTE_MAX: Duration = Duration::from_secs(600);
/// Délai maximal d'une requête vers GitHub.
const DELAI_REQUETE: Duration = Duration::from_secs(8);

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub html_url: String,
    pub published_at: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub assets: Vec<Asset>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    pub content_type: Option<String>,
    /// Téléchargements comptés par GitHub (absent du flux Atom de secours)
    #[serde(default)]
    pub download_count: u64,
}

/// Les fichiers publiés à chaque version.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// `Misty-Setup-<version>.exe` (ou `Mistly-Setup-…`)
    Setup,
    /// `Misty-<version>.zip`
    Portable,
    /// `Misty-<version>-linux-x86_64.tar.gz` (depuis 0.4.0)
    Linux,
    /// L'installateur Linux (repo Mistly-Installer, depuis 1.1.0) :
    /// `Mistly-Setup-<version>-linux-x86_64.tar.gz` ou `Mistly-Setup-linux-x86_64.tar.gz`
    SetupLinux,
    /// L'installateur Windows en paquet MSI (repo Mistly-Installer, depuis 1.3.0) :
    /// `Mistly-Setup-<version>.msi` ou `Mistly-Setup.msi`
    SetupMsi,
    /// `Misty-<version>-macos-universal.tar.gz` (depuis 0.5.4) : ce qu'installent l'installateur
    /// macOS et la mise à jour automatique
    Macos,
    /// `Misty-<version>-macos-universal.dmg` : la même application, à glisser dans Applications
    MacosDmg,
    /// L'installateur macOS (repo Mistly-Installer, depuis 1.4.0) :
    /// `Mistly-Setup-<version>-macos-universal.dmg` ou `Mistly-Setup-macos-universal.dmg`
    SetupMacos,
}

impl Kind {
    pub fn from_slug(s: &str) -> Option<Kind> {
        match s {
            "setup" => Some(Kind::Setup),
            "portable" => Some(Kind::Portable),
            "linux" => Some(Kind::Linux),
            "msi" => Some(Kind::SetupMsi),
            "macos" => Some(Kind::SetupMacos),
            _ => None,
        }
    }

    pub fn matches(self, file: &str) -> bool {
        let f = file.to_ascii_lowercase();
        match self {
            // `Misty-…` ou, depuis le changement de nom, `Mistly-…`
            Kind::Setup => (f.starts_with("misty-setup-") || f.starts_with("mistly-setup-")) && f.ends_with(".exe"),
            Kind::Portable => {
                (f.starts_with("misty-") || f.starts_with("mistly-"))
                    && !f.starts_with("misty-setup")
                    && !f.starts_with("mistly-setup")
                    && f.ends_with(".zip")
            }
            Kind::Linux => {
                (f.starts_with("misty-") || f.starts_with("mistly-"))
                    && !f.starts_with("misty-setup")
                    && !f.starts_with("mistly-setup")
                    && f.ends_with("-linux-x86_64.tar.gz")
            }
            Kind::SetupLinux => f.starts_with("mistly-setup-") && f.ends_with("-linux-x86_64.tar.gz"),
            Kind::SetupMsi => f.starts_with("mistly-setup") && f.ends_with(".msi"),
            Kind::Macos | Kind::MacosDmg => {
                let fin = if self == Kind::Macos { "-macos-universal.tar.gz" } else { "-macos-universal.dmg" };
                (f.starts_with("misty-") || f.starts_with("mistly-")) && !f.starts_with("misty-setup") && !f.starts_with("mistly-setup") && f.ends_with(fin)
            }
            Kind::SetupMacos => f.starts_with("mistly-setup-") && f.ends_with("-macos-universal.dmg"),
        }
    }
}

impl Release {
    pub fn asset(&self, kind: Kind) -> Option<&Asset> {
        self.assets.iter().find(|a| kind.matches(&a.name))
    }

    pub fn title(&self) -> &str {
        self.name
            .as_deref()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or(&self.tag_name)
    }

    pub fn notes(&self) -> &str {
        self.body.as_deref().unwrap_or("").trim()
    }
}

#[derive(Default)]
struct Etat {
    liste: Option<Arc<Vec<Release>>>,
    etag: Option<String>,
    /// Échecs consécutifs (0 = la dernière tentative a réussi, ou aucune tentative encore)
    echecs: u32,
    /// Dernière lecture réussie chez GitHub (API ou flux Atom), et dernière erreur
    reussite: Option<std::time::SystemTime>,
    erreur: Option<String>,
}

/// L'état des données GitHub, pour la page de diagnostic du tableau de bord.
#[derive(serde::Serialize)]
pub struct Sante {
    pub versions: usize,
    pub derniere: Option<String>,
    pub echecs: u32,
    /// Secondes depuis la dernière lecture réussie
    pub depuis: Option<u64>,
    pub erreur: Option<String>,
    pub jeton: bool,
}

pub struct GitHub {
    http: reqwest::Client,
    api_base: String,
    /// `https://github.com` (flux Atom et pages des releases)
    web_base: String,
    repo: String,
    token: Option<String>,
    etat: Mutex<Etat>,
    /// Une seule requête vers GitHub à la fois
    requete: tokio::sync::Mutex<()>,
    fichier_cache: PathBuf,
    pub miroir: Miroir,
    /// Quels fichiers de la dernière version copier sur le serveur
    copie: Copie,
}

/// Les fichiers d'une release que le site copie chez lui (voir `miroir`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Copie {
    /// Un fichier de chacune de ces sortes
    Sortes(&'static [Kind]),
    /// Tous (Mistly Client : ses jars et `misty-client.json`, que le launcher télécharge ici)
    Tout,
}

enum Reponse {
    Nouvelle(Vec<Release>, Option<String>),
    Inchangee,
}

impl GitHub {
    /// Les releases du launcher (copiées sur le serveur pour les téléchargements).
    pub fn new(api_base: String, web_base: String, repo: String, token: Option<String>) -> Self {
        Self::avec(api_base, web_base, repo, token, "misty-site-releases.json", "misty-site-downloads", Copie::Sortes(&[Kind::Setup, Kind::Portable, Kind::Linux, Kind::Macos]))
    }

    /// Les releases de Mistly Client (le mod en jeu, publié à part) : affichées, et les fichiers de
    /// la dernière copiés ici, d'où le launcher les télécharge (`/api/client/release`).
    pub fn client(api_base: String, web_base: String, repo: String, token: Option<String>) -> Self {
        Self::avec(api_base, web_base, repo, token, "misty-site-client-releases.json", "misty-site-client-downloads", Copie::Tout)
    }

    /// Les releases de l'installateur (Mistly-Installer) : affichées, et les installateurs de la
    /// dernière copiés ici, d'où les visiteurs les téléchargent (`/download/setup`, `msi`, `linux`, `macos`).
    pub fn installateur(api_base: String, web_base: String, repo: String, token: Option<String>) -> Self {
        Self::avec(api_base, web_base, repo, token, "misty-site-installer-releases.json", "misty-site-installer-downloads", Copie::Sortes(&[Kind::Setup, Kind::SetupMsi, Kind::SetupLinux, Kind::SetupMacos]))
    }

    fn avec(api_base: String, web_base: String, repo: String, token: Option<String>, cache: &str, copies: &str, copie: Copie) -> Self {
        let http = crate::http()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(5))
            .timeout(DELAI_REQUETE)
            .build()
            .expect("client HTTP");
        let dossier = std::env::var_os("MISTY_CACHE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let fichier_cache = dossier.join(cache);
        let mut etat = Etat::default();
        // Dernière liste connue (redémarrage) : servie tout de suite, rafraîchie ensuite
        if let Some(liste) = std::fs::read(&fichier_cache)
            .ok()
            .and_then(|o| serde_json::from_slice::<Vec<Release>>(&o).ok())
            .filter(|l| !l.is_empty())
        {
            etat.liste = Some(Arc::new(liste));
        }
        Self {
            http,
            api_base,
            web_base,
            repo,
            token,
            etat: Mutex::new(etat),
            requete: tokio::sync::Mutex::new(()),
            fichier_cache,
            // un dossier par repo : chacun n'y garde que les fichiers de sa dernière version
            miroir: Miroir::new(dossier.join(copies)),
            copie,
        }
    }

    pub fn sante(&self) -> Sante {
        let e = self.etat.lock().unwrap();
        Sante {
            versions: e.liste.as_ref().map_or(0, |l| l.len()),
            derniere: e.liste.as_deref().and_then(|l| latest(l)).map(|r| r.tag_name.clone()),
            echecs: e.echecs,
            depuis: e.reussite.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs()),
            erreur: e.erreur.clone(),
            jeton: self.token.is_some(),
        }
    }

    pub fn repo(&self) -> &str {
        &self.repo
    }

    pub fn http(&self) -> &reqwest::Client {
        &self.http
    }

    /// Dernière liste connue, sans jamais contacter GitHub.
    pub fn en_cache(&self) -> Option<Arc<Vec<Release>>> {
        self.etat.lock().unwrap().liste.clone()
    }

    /// Toutes les releases publiées (sans les brouillons), les plus récentes d'abord.
    /// Ne contacte GitHub que si on n'a encore aucune liste et qu'aucun échec n'est en cours
    /// (premier démarrage), et jamais plus longtemps que le délai d'une requête.
    pub async fn releases(&self) -> Option<Arc<Vec<Release>>> {
        let (liste, echecs) = {
            let e = self.etat.lock().unwrap();
            (e.liste.clone(), e.echecs)
        };
        if liste.is_some() || echecs > 0 {
            return liste;
        }
        self.rafraichir().await;
        self.etat.lock().unwrap().liste.clone()
    }

    /// Tâche de fond : rafraîchit la liste toutes les 5 minutes, et attend plus longtemps après des
    /// échecs (sans jamais bloquer les pages).
    pub async fn rafraichir_en_boucle(self: Arc<Self>) {
        loop {
            self.rafraichir().await;
            // copie locale des fichiers de la dernière version (ne télécharge que ce qui manque)
            if let Some(r) = self.en_cache().as_deref().and_then(|l| latest(l)).cloned() {
                let fichiers = match self.copie {
                    Copie::Sortes(sortes) => sortes.iter().filter_map(|k| r.asset(*k)).collect(),
                    Copie::Tout => r.assets.iter().collect(),
                };
                self.miroir.synchroniser(fichiers).await;
            }
            let echecs = self.etat.lock().unwrap().echecs;
            let attente = if echecs == 0 {
                RAFRAICHISSEMENT
            } else {
                (Duration::from_secs(30) * 2u32.pow((echecs - 1).min(6))).min(ATTENTE_MAX)
            };
            tokio::time::sleep(attente).await;
        }
    }

    async fn rafraichir(&self) {
        let Ok(_verrou) = self.requete.try_lock() else {
            // déjà en cours : on attend simplement son résultat
            let _attente = self.requete.lock().await;
            return;
        };
        let etag = self.etat.lock().unwrap().etag.clone();
        let resultat = self.fetch(etag.as_deref()).await;
        let mut e = self.etat.lock().unwrap();
        match resultat {
            Ok(reponse) => {
                if e.echecs > 0 {
                    eprintln!("GitHub de nouveau joignable (après {} échec(s))", e.echecs);
                }
                e.echecs = 0;
                e.reussite = Some(std::time::SystemTime::now());
                e.erreur = None;
                if let Reponse::Nouvelle(liste, etag) = reponse {
                    if let Ok(json) = serde_json::to_vec(&liste) {
                        let _ = std::fs::write(&self.fichier_cache, json);
                    }
                    e.liste = Some(Arc::new(liste));
                    e.etag = etag;
                }
            }
            Err(err) => {
                e.echecs += 1;
                e.erreur = Some(err.to_string());
                // une ligne au premier échec, puis une toutes les 10 tentatives
                if e.echecs == 1 || e.echecs.is_multiple_of(10) {
                    let servie = if e.liste.is_some() {
                        "on sert la dernière liste connue"
                    } else {
                        "aucune liste en cache"
                    };
                    eprintln!(
                        "GitHub indisponible ({} échec(s) d'affilée, {servie}) : {err}",
                        e.echecs
                    );
                }
            }
        }
    }

    /// API (avec token, puis sans si GitHub le refuse), sinon flux Atom public.
    async fn fetch(&self, etag: Option<&str>) -> Result<Reponse, String> {
        let api = match self.fetch_api(etag, true).await {
            Err(e) if self.token.is_some() && matches!(e.status().map(|s| s.as_u16()), Some(401 | 403)) => {
                self.fetch_api(etag, false).await
            }
            r => r,
        };
        match api {
            Ok(r) => Ok(r),
            Err(e_api) => match self.fetch_atom().await {
                Ok(liste) if !liste.is_empty() => Ok(Reponse::Nouvelle(liste, None)),
                Ok(_) => Err(format!("{e_api} ; flux Atom vide")),
                Err(e_atom) => Err(format!("{e_api} ; flux Atom : {e_atom}")),
            },
        }
    }

    async fn fetch_api(&self, etag: Option<&str>, avec_token: bool) -> Result<Reponse, reqwest::Error> {
        let url = format!(
            "{}/repos/{}/releases?per_page=100",
            self.api_base, self.repo
        );
        let mut req = self
            .http
            .get(url)
            .header("Accept", "application/vnd.github+json");
        if let (Some(t), true) = (&self.token, avec_token) {
            req = req.bearer_auth(t);
        }
        if let Some(etag) = etag {
            req = req.header("If-None-Match", etag);
        }
        let reponse = req.send().await?;
        if reponse.status() == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(Reponse::Inchangee);
        }
        let reponse = reponse.error_for_status()?;
        let etag = reponse
            .headers()
            .get("etag")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let mut liste: Vec<Release> = reponse.json().await?;
        liste.retain(|r| !r.draft);
        Ok(Reponse::Nouvelle(liste, etag))
    }

    /// Secours sans API : versions lues dans le flux Atom. Une version déjà connue garde ses
    /// données complètes ; pour une nouvelle, on lit la liste de ses fichiers sur sa page.
    async fn fetch_atom(&self) -> Result<Vec<Release>, reqwest::Error> {
        let url = format!("{}/{}/releases.atom", self.web_base, self.repo);
        let xml = self.http.get(url).send().await?.error_for_status()?.text().await?;
        let connues = self.en_cache();
        let mut liste = Vec::new();
        for (i, mut r) in parse_atom(&xml).into_iter().enumerate() {
            if let Some(c) = connues.as_deref().and_then(|l| l.iter().find(|c| c.tag_name == r.tag_name)) {
                liste.push(c.clone());
                continue;
            }
            // fichiers des 3 versions les plus récentes seulement (une requête chacune)
            if i < 3 {
                r.assets = self.assets_web(&r.tag_name).await.unwrap_or_default();
            }
            liste.push(r);
        }
        Ok(liste)
    }

    /// Fichiers d'une release, lus sur sa page (`expanded_assets`), tailles par requête HEAD.
    async fn assets_web(&self, tag: &str) -> Result<Vec<Asset>, reqwest::Error> {
        let url = format!("{}/{}/releases/expanded_assets/{tag}", self.web_base, self.repo);
        let html = self.http.get(url).send().await?.error_for_status()?.text().await?;
        let mut assets = Vec::new();
        for nom in noms_assets(&html, &self.repo, tag) {
            if Kind::Setup.matches(&nom) || Kind::Portable.matches(&nom) {
                let url = format!("{}/{}/releases/download/{tag}/{nom}", self.web_base, self.repo);
                let size = match self.http.head(&url).send().await {
                    // en-tête lu directement : pour une requête HEAD, le corps est vide
                    Ok(r) if r.status().is_success() => r
                        .headers()
                        .get(reqwest::header::CONTENT_LENGTH)
                        .and_then(|v| v.to_str().ok()?.parse().ok())
                        .unwrap_or(0),
                    _ => 0,
                };
                assets.push(Asset { name: nom, size, browser_download_url: url, content_type: None, download_count: 0 });
            }
        }
        Ok(assets)
    }
}

/// Texte entre la première occurrence de `debut` et le `fin` suivant.
fn entre<'a>(s: &'a str, debut: &str, fin: &str) -> Option<&'a str> {
    let i = s.find(debut)? + debut.len();
    let j = s[i..].find(fin)? + i;
    Some(&s[i..j])
}

fn deseschapper(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&amp;", "&")
}

/// HTML des notes (flux Atom) → Markdown simple : titres, listes, gras, code, liens.
fn html_vers_markdown(html: &str) -> String {
    let mut s = html.replace('\n', " ");
    for (a, b) in [
        ("<h1>", "\n\n# "), ("<h2>", "\n\n## "), ("<h3>", "\n\n### "), ("<h4>", "\n\n#### "),
        ("</h1>", "\n"), ("</h2>", "\n"), ("</h3>", "\n"), ("</h4>", "\n"),
        ("<li>", "\n- "), ("</ul>", "\n"), ("</ol>", "\n"), ("<p>", "\n\n"), ("</p>", "\n"),
        ("<br>", "\n"), ("<strong>", "**"), ("</strong>", "**"), ("<em>", "*"), ("</em>", "*"),
        ("<code>", "`"), ("</code>", "`"), ("<hr>", "\n\n---\n"),
    ] {
        s = s.replace(a, b);
    }
    // liens : <a href="url">texte</a> → [texte](url)
    let mut out = String::new();
    let mut reste = s.as_str();
    while let Some(i) = reste.find("<a ") {
        out.push_str(&reste[..i]);
        let bloc = &reste[i..];
        let href = entre(bloc, "href=\"", "\"").unwrap_or("");
        let (texte, suite) = match (bloc.find('>'), bloc.find("</a>")) {
            (Some(o), Some(f)) if o < f => (&bloc[o + 1..f], &bloc[f + 4..]),
            _ => ("", &bloc[3..]),
        };
        out.push_str(&format!("[{texte}]({href})"));
        reste = suite;
    }
    out.push_str(reste);
    // autres balises : retirées
    let mut texte = String::new();
    let mut dans_balise = false;
    for c in out.chars() {
        match c {
            '<' => dans_balise = true,
            '>' if dans_balise => dans_balise = false,
            _ if !dans_balise => texte.push(c),
            _ => {}
        }
    }
    let texte = deseschapper(&texte);
    let lignes: Vec<&str> = texte.lines().map(str::trim).collect();
    let mut md = lignes.join("\n");
    while md.contains("\n\n\n") {
        md = md.replace("\n\n\n", "\n\n");
    }
    md.trim().to_string()
}

/// Versions du flux Atom de GitHub, les plus récentes d'abord.
fn parse_atom(xml: &str) -> Vec<Release> {
    xml.split("<entry>")
        .skip(1)
        .filter_map(|e| {
            let lien = entre(e, "<link rel=\"alternate\" type=\"text/html\" href=\"", "\"")?;
            let tag = lien.rsplit("/releases/tag/").next().filter(|t| *t != lien)?.to_string();
            let titre = entre(e, "<title>", "</title>").map(deseschapper);
            let notes = entre(e, "<content type=\"html\">", "</content>").map(|h| html_vers_markdown(&deseschapper(h)));
            Some(Release {
                html_url: lien.to_string(),
                name: titre.filter(|t| !t.trim().is_empty()),
                body: notes,
                published_at: entre(e, "<updated>", "</updated>").map(str::to_string),
                prerelease: false,
                draft: false,
                assets: Vec::new(),
                tag_name: tag,
            })
        })
        .collect()
}

/// Noms des fichiers d'une release dans le HTML de sa page.
fn noms_assets(html: &str, repo: &str, tag: &str) -> Vec<String> {
    let motif = format!("/{repo}/releases/download/{tag}/");
    let mut noms: Vec<String> = Vec::new();
    for morceau in html.split(&motif).skip(1) {
        let nom: String = morceau.chars().take_while(|c| !matches!(c, '"' | '\'' | '<' | ' ' | '?')).collect();
        if !nom.is_empty() && !noms.contains(&nom) {
            noms.push(nom);
        }
    }
    noms
}

/// Téléchargements de l'installeur, de la version portable et de la version Linux, toutes versions
/// confondues, sans ceux faits par le site lui-même (`copies`, voir `miroir`).
pub fn total_downloads(list: &[Release], copies: impl Fn(&str) -> u64) -> u64 {
    list.iter()
        .flat_map(|r| &r.assets)
        .filter(|a| [Kind::Setup, Kind::Portable, Kind::Linux].iter().any(|k| k.matches(&a.name)))
        .map(|a| a.download_count.saturating_sub(copies(&a.name)))
        .sum()
}

/// La version mise en avant : la plus récente stable, sinon la plus récente tout court.
pub fn latest(list: &[Release]) -> Option<&Release> {
    list.iter().find(|r| !r.prerelease).or_else(|| list.first())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    #[test]
    fn flux_atom() {
        let xml = r#"<?xml version="1.0"?><feed><title>Release notes from Misty</title>
  <entry>
    <id>tag:github.com,2008:Repository/1/v0.3.4</id>
    <updated>2026-10-20T12:00:00Z</updated>
    <link rel="alternate" type="text/html" href="https://github.com/Misty-MC/Misty/releases/tag/v0.3.4"/>
    <title>Misty 0.3.4</title>
    <content type="html">&lt;h2&gt;Nouveautés&lt;/h2&gt;
&lt;ul&gt;
&lt;li&gt;Thème &lt;strong&gt;nuit&lt;/strong&gt; &amp;amp; paysage&lt;/li&gt;
&lt;li&gt;Voir &lt;a href=&quot;https://misty-launcher.online&quot;&gt;le site&lt;/a&gt;&lt;/li&gt;
&lt;/ul&gt;</content>
  </entry>
  <entry>
    <updated>2026-10-01T12:00:00Z</updated>
    <link rel="alternate" type="text/html" href="https://github.com/Misty-MC/Misty/releases/tag/v0.3.3"/>
    <title>v0.3.3</title>
    <content type="html"></content>
  </entry></feed>"#;
        let l = parse_atom(xml);
        assert_eq!(l.len(), 2);
        assert_eq!(l[0].tag_name, "v0.3.4");
        assert_eq!(l[0].title(), "Misty 0.3.4");
        assert_eq!(l[0].published_at.as_deref(), Some("2026-10-20T12:00:00Z"));
        assert_eq!(l[0].notes(), "## Nouveautés\n\n- Thème **nuit** & paysage\n- Voir [le site](https://misty-launcher.online)");
        assert_eq!(l[1].tag_name, "v0.3.3");
    }

    #[test]
    fn fichiers_de_la_page() {
        let html = r#"<a href="/Misty-MC/Misty/releases/download/v0.3.4/Misty-Setup-0.3.4.exe" rel="nofollow">
            <a href="/Misty-MC/Misty/releases/download/v0.3.4/Misty-0.3.4.zip">
            <a href="/Misty-MC/Misty/releases/download/v0.3.4/Misty-0.3.4.zip">
            <a href="/Misty-MC/Misty/archive/refs/tags/v0.3.4.zip">"#;
        assert_eq!(noms_assets(html, "Misty-MC/Misty", "v0.3.4"), ["Misty-Setup-0.3.4.exe", "Misty-0.3.4.zip"]);
    }

    #[test]
    fn asset_names() {
        assert!(Kind::Setup.matches("Misty-Setup-0.3.1.exe"));
        assert!(!Kind::Setup.matches("Misty-0.3.1.zip"));
        assert!(Kind::Portable.matches("Misty-0.3.1.zip"));
        assert!(!Kind::Portable.matches("Misty-Setup-0.3.1.zip"));
        assert!(Kind::Linux.matches("Misty-0.4.0-linux-x86_64.tar.gz"));
        assert!(!Kind::Linux.matches("Misty-0.4.0-linux-x86_64.tar.gz.sha256"));
        assert!(!Kind::Linux.matches("Mistly-Setup-1.1.0-linux-x86_64.tar.gz"));
        assert!(Kind::SetupLinux.matches("Mistly-Setup-1.1.0-linux-x86_64.tar.gz"));
        assert!(Kind::SetupLinux.matches("Mistly-Setup-linux-x86_64.tar.gz"));
        assert!(!Kind::SetupLinux.matches("Mistly-Setup-1.1.0.exe"));
        assert!(Kind::SetupMacos.matches("Mistly-Setup-1.4.0-macos-universal.dmg"));
        assert!(Kind::SetupMacos.matches("Mistly-Setup-macos-universal.dmg"));
        assert!(!Kind::SetupMacos.matches("Misty-0.5.4-macos-universal.dmg"));
        assert!(Kind::Macos.matches("Misty-0.5.4-macos-universal.tar.gz"));
        assert!(!Kind::Macos.matches("Misty-0.5.4-macos-universal.dmg"));
        assert!(!Kind::Macos.matches("Misty-0.5.4-linux-x86_64.tar.gz"));
        assert!(Kind::MacosDmg.matches("Misty-0.5.4-macos-universal.dmg"));
        assert!(!Kind::MacosDmg.matches("Mistly-Setup-1.4.0-macos-universal.dmg"));
        assert!(!Kind::MacosDmg.matches("Misty-0.5.4-macos-universal.dmg.minisig"));
        assert!(!Kind::Setup.matches("Mistly-Setup-1.1.0-linux-x86_64.tar.gz"));
        assert!(!Kind::Portable.matches("Misty-0.4.0-linux-x86_64.tar.gz"));
        assert!(!Kind::Portable.matches("Misty-0.4.0.zip.minisig"));
        assert_eq!(Kind::from_slug("linux"), Some(Kind::Linux));
    }

    #[test]
    fn total_sans_les_copies_du_site() {
        let asset = |name: &str, n| Asset { name: name.into(), size: 1, browser_download_url: String::new(), content_type: None, download_count: n };
        let r = Release {
            tag_name: "0.4.0".into(), name: None, body: None, html_url: String::new(), published_at: None,
            prerelease: false, draft: false,
            assets: vec![asset("Misty-Setup-0.4.0.exe", 10), asset("Misty-0.4.0.zip", 5), asset("Misty-0.4.0.zip.minisig", 7)],
        };
        let liste = [r];
        assert_eq!(total_downloads(&liste, |_| 0), 15);
        assert_eq!(total_downloads(&liste, |n| if n == "Misty-0.4.0.zip" { 3 } else { 0 }), 12);
        // jamais en dessous de zéro
        assert_eq!(total_downloads(&liste, |_| 100), 0);
    }

    /// Des fichiers de Mistly-Installer 1.4.0, avec les types que GitHub leur donne.
    const FICHIERS: [(&str, &str); 7] = [
        ("Mistly-Setup-1.4.0-linux-x86_64.tar.gz", "application/x-gtar"),
        ("Mistly-Setup-1.4.0-macos-universal.dmg", "application/x-apple-diskimage"),
        ("Mistly-Setup-1.4.0-macos-universal.tar.gz", "application/x-gtar"),
        ("Mistly-Setup-1.4.0.exe", "application/x-msdownload"),
        ("Mistly-Setup-1.4.0.exe.sha256", "application/octet-stream"),
        ("Mistly-Setup-1.4.0.msi", "application/octet-stream"),
        ("Mistly-Setup.exe", "application/x-msdownload"),
    ];

    /// Le fichier que donne chaque bouton de l'accueil (`/download/<bouton>`).
    const BOUTONS: [(&str, &str); 4] = [
        ("setup", "Mistly-Setup-1.4.0.exe"),
        ("msi", "Mistly-Setup-1.4.0.msi"),
        ("linux", "Mistly-Setup-1.4.0-linux-x86_64.tar.gz"),
        ("macos", "Mistly-Setup-1.4.0-macos-universal.dmg"),
    ];

    fn contenu(nom: &str) -> String {
        format!("Contenu de {nom}. ").repeat(10)
    }

    /// Les téléchargements du site, une fois les installateurs d'un faux GitHub copiés ici.
    async fn site(essai: &str) -> axum::Router {
        use axum::{Json, Router, extract::Path, routing::get};
        let ecoute = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let adresse = format!("http://{}", ecoute.local_addr().unwrap());
        let fichiers = FICHIERS.map(|(nom, genre)| {
            serde_json::json!({ "name": nom, "size": contenu(nom).len(), "browser_download_url": format!("{adresse}/{nom}"), "content_type": genre })
        });
        let liste = serde_json::json!([{ "tag_name": "1.4.0", "html_url": "", "assets": fichiers }]);
        let faux_github = Router::new()
            .route("/repos/x/installateur/releases", get(|| async { Json(liste) }))
            .route("/{nom}", get(|Path(nom): Path<String>| async move { contenu(&nom) }));
        tokio::spawn(async { axum::serve(ecoute, faux_github).await });

        let dossier = std::env::temp_dir().join(format!("misty-site-test-{essai}"));
        let _ = std::fs::remove_dir_all(&dossier);
        let installateurs = Arc::new(GitHub {
            fichier_cache: dossier.join("releases.json"),
            miroir: Miroir::new(dossier.join("copies")),
            etat: Mutex::default(),
            ..GitHub::installateur(adresse.clone(), adresse.clone(), "x/installateur".into(), None)
        });
        tokio::spawn(installateurs.clone().rafraichir_en_boucle());
        let copie = |nom: &str| {
            let liste = installateurs.en_cache()?;
            installateurs.miroir.fichier(liste[0].assets.iter().find(|a| a.name == nom)?)
        };
        tokio::time::timeout(Duration::from_secs(5), async {
            while !BOUTONS.iter().all(|(_, nom)| copie(nom).is_some()) {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("installateurs non copiés sur le serveur");

        let etat = crate::AppState {
            github: Arc::new(GitHub::new(adresse.clone(), adresse.clone(), "x/launcher".into(), None)),
            client_releases: Arc::new(GitHub::client(adresse.clone(), adresse, "x/client".into(), None)),
            installer_releases: installateurs,
            telemetrie: Arc::new(crate::telemetrie::Telemetrie::new()),
            presence: Arc::new(crate::presence::Presence::new()),
            packs: Arc::new(crate::packs::Packs::new()),
            client: crate::client::Client::new(),
            mistid: crate::mistid::MistId::new(),
            mondes: crate::mondes::Tickets::new(),
            amis: crate::amis::Amis::new(),
            messages: crate::messages::Messages::new(),
            succes: crate::succes::Succes::new(),
            registre: Arc::new(crate::registre::Registre::new()),
            admin: crate::admin::Admin::new(),
            discord: Arc::new(crate::discord::Discord::new()),
            bugs: crate::bugs::Bugs::new(""),
            skins: crate::skins::Skins::new(String::new(), &[]),
            scene: String::new(),
            site_url: String::new(),
        };
        Router::new().route("/download/{kind}", get(crate::routes::download)).layer(crate::compression()).with_state(Arc::new(etat))
    }

    /// Demande `/download/<bouton>` avec ces en-têtes : le statut, les en-têtes et le contenu reçus.
    async fn telecharger(site: &axum::Router, bouton: &str, entetes: &[(&str, &str)]) -> (u16, axum::http::HeaderMap, String) {
        use tower::ServiceExt;
        let mut req = axum::http::Request::get(format!("/download/{bouton}"));
        for (nom, valeur) in entetes {
            req = req.header(*nom, *valeur);
        }
        let rep = site.clone().oneshot(req.body(axum::body::Body::empty()).unwrap()).await.unwrap();
        let (tete, corps) = rep.into_parts();
        let corps = axum::body::to_bytes(corps, usize::MAX).await.unwrap();
        (tete.status.as_u16(), tete.headers, String::from_utf8_lossy(&corps).into_owned())
    }

    /// Un téléchargement coupé reprend comme le fait un navigateur : la suite, si c'est toujours le
    /// même fichier.
    #[tokio::test]
    async fn installateur_coupe_reprend() {
        let site = site("reprise").await;
        for (bouton, nom) in BOUTONS {
            let (_, debut, _) = telecharger(&site, bouton, &[]).await;
            for repere in ["etag", "last-modified"] {
                let repere = debut.get(repere).map_or("", |v| v.to_str().unwrap());
                let (statut, _, suite) = telecharger(&site, bouton, &[("range", "bytes=50-"), ("if-range", repere)]).await;
                assert_eq!((statut, suite.as_str()), (206, &contenu(nom)[50..]), "{bouton}, repère {repere:?}");
            }
        }
    }

    /// Une nouvelle version est sortie pendant la coupure : le navigateur reçoit le fichier entier, pas
    /// la fin du nouveau à la suite du début de l'ancien.
    #[tokio::test]
    async fn reprise_apres_une_nouvelle_version() {
        let site = site("nouvelle-version").await;
        for ancien in ["\"1.3.0\"", "Mon, 21 Dec 2026 18:16:09 GMT"] {
            let (statut, _, recu) = telecharger(&site, "setup", &[("range", "bytes=50-"), ("if-range", ancien)]).await;
            assert_eq!((statut, recu), (200, contenu("Mistly-Setup-1.4.0.exe")), "repère {ancien:?}");
        }
    }

    /// Le navigateur connaît la taille du fichier et peut le reprendre, même s'il accepte les réponses
    /// compressées.
    #[tokio::test]
    async fn taille_de_l_installateur_annoncee() {
        let site = site("taille").await;
        for (bouton, nom) in BOUTONS {
            let (_, entetes, _) = telecharger(&site, bouton, &[("accept-encoding", "gzip, deflate, br, zstd")]).await;
            let valeur = |cle: &str| entetes.get(cle).map_or("", |v| v.to_str().unwrap());
            assert_eq!((valeur("content-length"), valeur("accept-ranges")), (contenu(nom).len().to_string().as_str(), "bytes"), "{bouton}");
        }
    }

    /// GitHub injoignable : la première page attend au plus le délai d'une requête, les suivantes
    /// répondent tout de suite (pas de nouvel essai à chaque visite).
    #[tokio::test]
    async fn panne_ne_bloque_pas_les_pages() {
        let dossier = std::env::temp_dir().join("misty-site-test-panne");
        let _ = std::fs::create_dir_all(&dossier);
        let _ = std::fs::remove_file(dossier.join("misty-site-releases.json"));
        // SAFETY : variable lue seulement par ce test, avant toute autre tâche.
        unsafe { std::env::set_var("MISTY_CACHE_DIR", &dossier) };
        let gh = GitHub::new("http://127.0.0.1:9".into(), "http://127.0.0.1:9".into(), "x/y".into(), None);
        let debut = Instant::now();
        assert!(gh.releases().await.is_none());
        assert!(debut.elapsed() < DELAI_REQUETE + Duration::from_secs(2));
        let debut = Instant::now();
        for _ in 0..50 {
            assert!(gh.releases().await.is_none());
        }
        assert!(debut.elapsed() < Duration::from_millis(50));
    }
}
