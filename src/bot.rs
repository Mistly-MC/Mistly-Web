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
//! Mistly Bot : une GitHub App qui ouvre les issues des rapports de bug à son nom
//! (`<app>[bot]` sur GitHub) au lieu de celui du propriétaire d'un jeton personnel.
//!
//! Réglages : `GITHUB_APP_ID` (le numéro de l'App) et `GITHUB_APP_PRIVATE_KEY` (sa clé privée
//! `.pem`, telle quelle ; les sauts de ligne peuvent être écrits `\n`). L'App doit être installée
//! sur les dépôts, avec la permission « Issues : Read and write ». Le site signe un JWT (RS256,
//! 9 minutes), trouve l'installation du dépôt, puis demande un jeton d'installation (1 heure),
//! gardé 50 minutes par propriétaire de dépôt.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use ring::rand::SystemRandom;
use ring::signature::{RSA_PKCS1_SHA256, RsaKeyPair};
use std::collections::HashMap;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

/// Durée pendant laquelle un jeton d'installation (valable 1 heure) est réutilisé
const GARDE_JETON: Duration = Duration::from_secs(50 * 60);

pub struct App {
    id: String,
    cle: RsaKeyPair,
    /// Propriétaire du dépôt → jeton d'installation et heure où il a été obtenu
    jetons: Mutex<HashMap<String, (String, Instant)>>,
}

impl App {
    /// L'App des variables d'environnement. None : pas configurée, ou clé illisible (noté).
    pub fn depuis_env() -> Option<Self> {
        let lire = |cle: &str| std::env::var(cle).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let id = lire("GITHUB_APP_ID")?;
        let pem = lire("GITHUB_APP_PRIVATE_KEY")?;
        if !id.bytes().all(|b| b.is_ascii_digit()) {
            eprintln!("GITHUB_APP_ID doit être le numéro (chiffres) de l'App : Mistly Bot désactivé");
            return None;
        }
        match cle_privee(&pem) {
            Some(cle) => Some(Self { id, cle, jetons: Mutex::default() }),
            None => {
                eprintln!("GITHUB_APP_PRIVATE_KEY illisible (clé .pem RSA attendue) : Mistly Bot désactivé");
                None
            }
        }
    }

    /// JWT de l'App (RS256), valable 9 minutes, daté d'une minute avant pour les horloges en avance.
    fn jwt(&self) -> Option<String> {
        let maintenant = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs();
        let entete = URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","typ":"JWT"}"#);
        let contenu = URL_SAFE_NO_PAD.encode(
            serde_json::json!({ "iat": maintenant - 60, "exp": maintenant + 540, "iss": self.id }).to_string(),
        );
        let message = format!("{entete}.{contenu}");
        let mut signature = vec![0; self.cle.public().modulus_len()];
        self.cle.sign(&RSA_PKCS1_SHA256, &SystemRandom::new(), message.as_bytes(), &mut signature).ok()?;
        Some(format!("{message}.{}", URL_SAFE_NO_PAD.encode(signature)))
    }

    /// Jeton d'installation qui peut écrire dans `depot` (`propriétaire/nom`).
    pub async fn jeton(&self, http: &reqwest::Client, api: &str, depot: &str) -> Result<String, String> {
        let proprietaire = depot.split('/').next().unwrap_or(depot).to_ascii_lowercase();
        let mut jetons = self.jetons.lock().await;
        if let Some((jeton, quand)) = jetons.get(&proprietaire)
            && quand.elapsed() < GARDE_JETON
        {
            return Ok(jeton.clone());
        }
        let jwt = self.jwt().ok_or("JWT impossible à signer")?;
        let appel = |url: String| {
            http.get(url)
                .bearer_auth(&jwt)
                .header(reqwest::header::ACCEPT, "application/vnd.github+json")
                .header("X-GitHub-Api-Version", "2022-11-28")
        };
        // 404 : l'App n'est pas installée sur ce dépôt (GitHub → Settings → GitHub Apps → Configure)
        let installation: serde_json::Value = verifier(appel(format!("{api}/repos/{depot}/installation")).send().await, "installation")
            .await
            .map_err(|e| if e.contains("404") { format!("{e} (l'App n'est pas installée sur {depot} : l'installer sur l'organisation, avec accès à ce dépôt)") } else { e })?;
        let numero = installation["id"].as_u64().ok_or("installation sans numéro")?;
        let reponse = http
            .post(format!("{api}/app/installations/{numero}/access_tokens"))
            .bearer_auth(&jwt)
            .header(reqwest::header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28")
            .send()
            .await;
        let acces: serde_json::Value = verifier(reponse, "jeton d'installation").await?;
        let jeton = acces["token"].as_str().ok_or("réponse sans jeton")?.to_string();
        jetons.insert(proprietaire, (jeton.clone(), Instant::now()));
        Ok(jeton)
    }
}

async fn verifier(reponse: reqwest::Result<reqwest::Response>, quoi: &str) -> Result<serde_json::Value, String> {
    match reponse {
        Ok(r) if r.status().is_success() => r.json().await.map_err(|e| format!("{quoi} : {e}")),
        Ok(r) => Err(format!("{quoi} : réponse {}", r.status())),
        Err(e) => Err(format!("{quoi} : {e}")),
    }
}

/// Clé RSA d'un `.pem` (PKCS#1 « RSA PRIVATE KEY », celui que donne GitHub, ou PKCS#8).
/// Accepte aussi la clé collée sur une ligne : retours à la ligne écrits `\n`, ou remplacés par des
/// espaces (ce que font certains champs de variables, Coolify compris).
fn cle_privee(pem: &str) -> Option<RsaKeyPair> {
    let pem = pem.replace("\\n", "\n");
    // le contenu entre « -----BEGIN … KEY----- » et « -----END … KEY----- », sans les espaces
    let debut = pem.find("-----BEGIN").and_then(|i| pem[i + 10..].find("-----").map(|j| i + 10 + j + 5)).unwrap_or(0);
    let fin = pem.find("-----END").unwrap_or(pem.len());
    let base64: String = pem.get(debut..fin)?.chars().filter(|c| !c.is_whitespace()).collect();
    let der = STANDARD.decode(base64).ok()?;
    RsaKeyPair::from_der(&der).or_else(|_| RsaKeyPair::from_pkcs8(&der)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cle_illisible() {
        assert!(cle_privee("pas une clé").is_none());
        assert!(cle_privee("-----BEGIN RSA PRIVATE KEY-----\\nAAAA\\n-----END RSA PRIVATE KEY-----").is_none());
    }
    /// Clé RSA générée par `openssl` pour ce test (PKCS#1, comme celle de GitHub), écrite comme
    /// dans une variable d'environnement d'une ligne : le JWT signé est vérifié avec sa clé publique.
    /// Sans `openssl`, le test ne vérifie rien.
    #[test]
    fn jwt_signe() {
        use ring::signature::{KeyPair, RSA_PKCS1_2048_8192_SHA256, UnparsedPublicKey};
        let Ok(sortie) = std::process::Command::new("openssl").args(["genrsa", "-traditional", "2048"]).output() else {
            return;
        };
        let pem = String::from_utf8(sortie.stdout).unwrap().trim().replace('\n', "\\n");
        let cle = cle_privee(&pem).expect("clé PKCS#1");
        // collée sur une ligne, retours à la ligne devenus des espaces (Coolify)
        assert!(cle_privee(&pem.replace("\\n", " ")).is_some());
        let publique = cle.public_key().as_ref().to_vec();
        let app = App { id: "123".into(), cle, jetons: Mutex::default() };
        let jwt = app.jwt().unwrap();
        let parties: Vec<&str> = jwt.split('.').collect();
        assert_eq!(parties.len(), 3);
        let contenu: serde_json::Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(parties[1]).unwrap()).unwrap();
        assert_eq!(contenu["iss"], "123");
        assert_eq!(contenu["exp"].as_u64().unwrap() - contenu["iat"].as_u64().unwrap(), 600);
        let signature = URL_SAFE_NO_PAD.decode(parties[2]).unwrap();
        UnparsedPublicKey::new(&RSA_PKCS1_2048_8192_SHA256, publique)
            .verify(format!("{}.{}", parties[0], parties[1]).as_bytes(), &signature)
            .expect("signature valide");
    }
}
