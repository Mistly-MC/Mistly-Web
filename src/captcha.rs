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
//! Captcha Cloudflare Turnstile du formulaire « Report bug » (Mist ID a le sien, avec ses propres
//! clés). Son script n'est permis que sur la page du formulaire (sa CSP, voir `csp`).
//!
//! `TURNSTILE_SITE_KEY` et `TURNSTILE_SECRET_KEY`, les deux ou aucune : sans elles, pas de captcha.

use serde_json::Value;
use std::time::Duration;

pub const ORIGINE: &str = "https://challenges.cloudflare.com";
/// Une réponse obtenue pour une autre action est refusée.
pub const ACTION: &str = "report-bug";
/// Longueur maximale d'une réponse de Turnstile.
pub const MAX_REPONSE: usize = 2048;

pub struct Captcha {
    pub cle_site: String,
    secret: String,
    /// L'hôte du site (`mistly.cc`)
    hote: String,
    /// Site servi en `http://` : en local, les clés d'essai de Cloudflare sont acceptées
    local: bool,
}

impl Captcha {
    pub fn depuis_env(site_url: &str) -> Option<Self> {
        let lire = |cle: &str| std::env::var(cle).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        match (lire("TURNSTILE_SITE_KEY"), lire("TURNSTILE_SECRET_KEY")) {
            (Some(cle_site), Some(secret)) => Some(Self::new(cle_site, secret, site_url)),
            (None, None) => None,
            _ => {
                eprintln!("Turnstile : TURNSTILE_SITE_KEY et TURNSTILE_SECRET_KEY vont ensemble, pas de captcha");
                None
            }
        }
    }

    pub fn new(cle_site: String, secret: String, site_url: &str) -> Self {
        let hote = site_url.split("://").nth(1).unwrap_or("").split([':', '/']).next().unwrap_or("").to_string();
        Self { cle_site, secret, hote, local: site_url.starts_with("http://") }
    }

    /// Réussi, sur notre site et pour ce formulaire ? Les clés d'essai répondent toujours
    /// `example.com`, sans action.
    fn accepte(&self, v: &Value) -> bool {
        v["success"].as_bool() == Some(true)
            && (self.local || (v["hostname"].as_str() == Some(&self.hote) && v["action"].as_str() == Some(ACTION)))
    }

    /// Cloudflare injoignable : non (sinon le bloquer suffirait à passer). L'adresse du joueur
    /// n'est pas envoyée.
    pub async fn verifier(&self, http: &reqwest::Client, reponse: &str) -> bool {
        if reponse.is_empty() || reponse.len() > MAX_REPONSE {
            return false;
        }
        let envoi = http
            .post(format!("{ORIGINE}/turnstile/v0/siteverify"))
            .json(&serde_json::json!({ "secret": self.secret, "response": reponse }))
            .timeout(Duration::from_secs(8))
            .send()
            .await;
        let v: Value = match envoi {
            Ok(r) => r.json().await.unwrap_or_default(),
            Err(e) => {
                eprintln!("Turnstile injoignable : {}", e.without_url());
                return false;
            }
        };
        // une clé secrète fausse refuserait tout le monde : à voir dans le journal
        if v["error-codes"].as_array().is_some_and(|l| l.iter().any(|e| e == "invalid-input-secret")) {
            eprintln!("Turnstile : TURNSTILE_SECRET_KEY refusée par Cloudflare");
        }
        self.accepte(&v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reponse_de_cloudflare() {
        let site = Captcha::new("k".into(), "s".into(), "https://mistly.cc");
        assert!(site.accepte(&json!({ "success": true, "hostname": "mistly.cc", "action": ACTION })));
        for refus in [
            json!({ "success": true, "hostname": "mistly.cc", "action": "login" }),
            json!({ "success": true, "hostname": "evil.example", "action": ACTION }),
            json!({ "success": true, "hostname": "example.com" }),
            json!({ "success": false, "hostname": "mistly.cc", "action": ACTION }),
            Value::Null,
        ] {
            assert!(!site.accepte(&refus), "{refus}");
        }
        // les clés d'essai : en local seulement
        let local = Captcha::new("k".into(), "s".into(), "http://localhost:3000");
        assert!(local.accepte(&json!({ "success": true, "hostname": "example.com" })) && !local.accepte(&Value::Null));
    }
}
