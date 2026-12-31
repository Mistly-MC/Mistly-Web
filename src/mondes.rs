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
//! Les mondes hébergés : un joueur ouvre son monde solo aux autres joueurs Mistly, qui passent par
//! un relais à part (`relay.mistly.cc`, repo Mistly-MC/Mistly-Relay).
//!
//! `POST /api/client/world` (jeton) : `{}` pour ouvrir son monde, `{ "world": "<pseudo>" }` pour
//! demander celui d'un autre. Rend un ticket de 60 s signé (Ed25519), qui dit au relais qui est là
//! et s'il est ami de l'hôte. Le site ne sait pas qui joue avec qui : le relais ne lui dit rien.
//!
//! `RELAY_SIGNING_KEY` (graine de 32 octets en base64url, `mistly-relay --keygen`) ; sans elle, les
//! mondes hébergés sont fermés. `RELAY_URL` si le relais n'est pas à `https://relay.mistly.cc`.

use axum::Json;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::Rng;
use ring::signature::Ed25519KeyPair;
use serde_json::{Value, json};
use std::sync::Arc;

use crate::AppState;

const DUREE: u64 = 60;

pub struct Tickets {
    cle: Option<Ed25519KeyPair>,
    relais: String,
}

impl Tickets {
    pub fn new() -> Self {
        let cle = std::env::var("RELAY_SIGNING_KEY").ok().and_then(|k| Self::lire(&k));
        let relais = std::env::var("RELAY_URL").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "https://relay.mistly.cc".into());
        Self { cle, relais: relais.trim_end_matches('/').to_string() }
    }

    fn lire(texte: &str) -> Option<Ed25519KeyPair> {
        let graine = URL_SAFE_NO_PAD.decode(texte.trim().trim_end_matches('=')).ok()?;
        Ed25519KeyPair::from_seed_unchecked(&graine).ok()
    }

    /// Le ticket de `moi` pour le monde de `hote` (le sien : il l'ouvre).
    fn signer(&self, moi: &str, nom: &str, hote: &str, ami: bool, maintenant: u64) -> Option<String> {
        let mut jti = [0u8; 16];
        rand::rng().fill(&mut jti);
        let corps = json!({
            "aud": "mistly-relay", "iat": maintenant, "exp": maintenant + DUREE, "jti": URL_SAFE_NO_PAD.encode(jti),
            "role": if moi == hote { "host" } else { "guest" },
            "sub": moi, "name": nom, "world": hote, "friend": ami,
        });
        let corps = URL_SAFE_NO_PAD.encode(corps.to_string());
        let signature = self.cle.as_ref()?.sign(corps.as_bytes());
        Some(format!("{corps}.{}", URL_SAFE_NO_PAD.encode(signature.as_ref())))
    }
}

fn erreur(code: StatusCode, texte: &str) -> Response {
    (code, Json(json!({ "error": texte }))).into_response()
}

pub async fn ticket(State(state): State<Arc<AppState>>, entetes: HeaderMap, Json(corps): Json<Value>) -> Response {
    if !state.client.autorise_public(&crate::presence::adresse(&entetes)) {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let Some(moi) = state.client.compte_public(&entetes) else {
        return StatusCode::UNAUTHORIZED.into_response();
    };
    if state.registre.banni(&moi) {
        return erreur(StatusCode::FORBIDDEN, "banned");
    }
    let nom = state.registre.fiche(&moi).and_then(|f| f.name).unwrap_or_default();
    let hote = match corps["world"].as_str() {
        None => moi.clone(),
        // le même refus pour un joueur inconnu ou banni : on ne dit pas qui a Mistly
        Some(pseudo) => match state.registre.compte_de(pseudo).filter(|h| *h != moi && !state.registre.banni(h)) {
            Some(h) => h,
            None => return erreur(StatusCode::NOT_FOUND, "closed"),
        },
    };
    let ami = hote != moi && state.amis.sont_amis(&moi, &hote);
    match state.mondes.signer(&moi, &nom, &hote, ami, crate::registre::maintenant()) {
        Some(t) => Json(json!({ "ticket": t, "relay": state.mondes.relais })).into_response(),
        None => erreur(StatusCode::SERVICE_UNAVAILABLE, "worlds off"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{ED25519, KeyPair, UnparsedPublicKey};

    #[test]
    fn ticket_signe_pour_le_relais() {
        let t = Tickets { cle: Tickets::lire(&URL_SAFE_NO_PAD.encode([7u8; 32])), relais: String::new() };
        let (moi, hote) = ("a".repeat(32), "b".repeat(32));
        let texte = t.signer(&moi, "Alex", &hote, true, 1000).unwrap();
        let (corps, signature) = texte.split_once('.').unwrap();
        let publique = t.cle.as_ref().unwrap().public_key().as_ref().to_vec();
        UnparsedPublicKey::new(&ED25519, publique).verify(corps.as_bytes(), &URL_SAFE_NO_PAD.decode(signature).unwrap()).unwrap();
        let r: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(corps).unwrap()).unwrap();
        assert_eq!((r["role"].as_str(), r["friend"].as_bool(), r["exp"].as_u64()), (Some("guest"), Some(true), Some(1060)));
        assert_eq!((r["sub"].as_str(), r["world"].as_str()), (Some(moi.as_str()), Some(hote.as_str())));
        // chez soi, on est l'hôte ; deux tickets ne sont jamais les mêmes
        let a = t.signer(&moi, "Alex", &moi, false, 1000).unwrap();
        assert_ne!(a, t.signer(&moi, "Alex", &moi, false, 1000).unwrap());
        let r: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(a.split_once('.').unwrap().0).unwrap()).unwrap();
        assert_eq!(r["role"], "host");
        // sans clé, fermé
        assert!(Tickets { cle: None, relais: String::new() }.signer(&moi, "Alex", &hote, true, 1000).is_none());
        assert!(Tickets::lire("trop court").is_none());
    }
}
