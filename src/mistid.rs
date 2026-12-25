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
//! Jetons Mist ID (`id.mistly.cc`, repo Mistly-MC/Mistly-ID) : les comptes Minecraft hors ligne
//! rattachés à un Mist ID ont le réseau Mistly.
//!
//! Le site n'a que la **clé publique** de Mistly ID (`MISTID_PUBLIC_KEY`, Ed25519 en base64url),
//! réglée à la main : il vérifie la signature d'un jeton d'accès sans jamais pouvoir en créer un.
//! Sans cette variable, la connexion par Mist ID est fermée. Seul `alg: EdDSA` est accepté ;
//! l'émetteur (`MISTID_ISSUER`, `https://id.mistly.cc` par défaut), l'audience (`mistly`),
//! l'expiration et la date d'émission sont vérifiés.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ring::signature::{ED25519, UnparsedPublicKey};
use serde_json::Value;

pub const AUDIENCE: &str = "mistly";

pub struct MistId {
    publique: Option<Vec<u8>>,
    emetteur: String,
}

/// Un compte Minecraft hors ligne prouvé par un jeton Mist ID.
#[derive(Debug, PartialEq, Eq)]
pub struct CompteHorsLigne {
    /// Mist ID du joueur
    pub mist_id: String,
    pub pseudo: String,
    /// UUID hors ligne, 32 chiffres hexadécimaux en minuscules (version 3)
    pub uuid: String,
}

impl MistId {
    pub fn new() -> Self {
        let publique = std::env::var("MISTID_PUBLIC_KEY").ok().and_then(|k| URL_SAFE_NO_PAD.decode(k.trim().trim_end_matches('=')).ok()).filter(|k| k.len() == 32);
        let emetteur = std::env::var("MISTID_ISSUER").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "https://id.mistly.cc".into());
        Self { publique, emetteur }
    }

    #[cfg(test)]
    pub fn avec(publique: Vec<u8>, emetteur: &str) -> Self {
        Self { publique: Some(publique), emetteur: emetteur.into() }
    }

    pub fn actif(&self) -> bool {
        self.publique.is_some()
    }

    /// Les revendications d'un jeton d'accès Mist ID valide.
    pub fn verifier(&self, jeton: &str, maintenant: u64) -> Option<Value> {
        self.verifier_pour(jeton, AUDIENCE, maintenant)
    }

    /// Les revendications d'un jeton signé par Mistly ID pour cette audience exactement.
    pub fn verifier_pour(&self, jeton: &str, audience: &str, maintenant: u64) -> Option<Value> {
        let publique = self.publique.as_ref()?;
        if jeton.len() > 8192 {
            return None;
        }
        let mut parties = jeton.split('.');
        let (entete, corps, sig) = (parties.next()?, parties.next()?, parties.next()?);
        if parties.next().is_some() {
            return None;
        }
        let e: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(entete).ok()?).ok()?;
        if e["alg"].as_str() != Some("EdDSA") {
            return None;
        }
        let sig = URL_SAFE_NO_PAD.decode(sig).ok()?;
        UnparsedPublicKey::new(&ED25519, publique).verify(format!("{entete}.{corps}").as_bytes(), &sig).ok()?;
        let r: Value = serde_json::from_slice(&URL_SAFE_NO_PAD.decode(corps).ok()?).ok()?;
        let valide = r["iss"].as_str() == Some(self.emetteur.as_str())
            && r["aud"].as_str() == Some(audience)
            && r["exp"].as_u64().is_some_and(|x| x > maintenant)
            && r["iat"].as_u64().is_some_and(|x| x <= maintenant + 60);
        valide.then_some(r)
    }

    /// Le compte hors ligne `pseudo` de ce jeton, s'il y est rattaché.
    pub fn compte(&self, jeton: &str, pseudo: &str, maintenant: u64) -> Option<CompteHorsLigne> {
        let r = self.verifier(jeton, maintenant)?;
        let mist_id = r["sub"].as_str().filter(|s| !s.is_empty() && s.len() <= 64)?.to_string();
        let mc = r["mc"].as_array()?.iter().find(|m| m["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(pseudo)))?;
        let nom = mc["name"].as_str()?;
        let uuid = crate::client::uuid_normalise(mc["uuid"].as_str()?)?;
        // jamais l'UUID d'un compte premium (version 4) : seulement des comptes hors ligne (version 3)
        if uuid.as_bytes()[12] != b'3' {
            return None;
        }
        Some(CompteHorsLigne { mist_id, pseudo: nom.to_string(), uuid })
    }
}

impl MistId {
    /// Le compte Minecraft `pseudo` de ce jeton : hors ligne (`mc`, version 3) ou premium
    /// prouvé chez Mojang par Mistly ID (`premium`, version 4). Rend son UUID (32 hex).
    pub fn minecraft(&self, jeton: &str, pseudo: &str, maintenant: u64) -> Option<String> {
        let r = self.verifier(jeton, maintenant)?;
        for (liste, version) in [("mc", b'3'), ("premium", b'4')] {
            let Some(l) = r[liste].as_array() else { continue };
            if let Some(m) = l.iter().find(|m| m["name"].as_str().is_some_and(|n| n.eq_ignore_ascii_case(pseudo))) {
                let uuid = crate::client::uuid_normalise(m["uuid"].as_str()?)?;
                return (uuid.as_bytes()[12] == version).then_some(uuid);
            }
        }
        None
    }
}

/// Un UUID de compte hors ligne (version 3) ; les comptes premium sont en version 4.
pub fn hors_ligne(uuid_hex: &str) -> bool {
    uuid_hex.len() == 32 && uuid_hex.as_bytes()[12] == b'3'
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    use serde_json::json;

    fn signer(paire: &Ed25519KeyPair, alg: &str, r: &Value) -> String {
        let corps = format!("{}.{}", URL_SAFE_NO_PAD.encode(json!({ "alg": alg, "typ": "JWT" }).to_string()), URL_SAFE_NO_PAD.encode(r.to_string()));
        format!("{corps}.{}", URL_SAFE_NO_PAD.encode(paire.sign(corps.as_bytes()).as_ref()))
    }

    fn revendications() -> Value {
        json!({
            "iss": "https://id.example", "aud": "mistly", "sub": "abc", "iat": 100, "exp": 1000,
            "mc": [{ "name": "Alex_hl", "uuid": "b50ad385-829d-3141-a216-7e7d7539ba7f" }]
        })
    }

    #[test]
    fn jeton_verifie() {
        let paire = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        let m = MistId::avec(paire.public_key().as_ref().to_vec(), "https://id.example");
        let j = signer(&paire, "EdDSA", &revendications());
        let c = m.compte(&j, "alex_HL", 500).unwrap();
        assert_eq!(c.uuid, "b50ad385829d3141a2167e7d7539ba7f");
        assert_eq!(c.pseudo, "Alex_hl");
        assert_eq!(c.mist_id, "abc");
        // pas rattaché, expiré, émis dans le futur
        assert!(m.compte(&j, "Autre", 500).is_none());
        assert!(m.compte(&j, "Alex_hl", 1000).is_none());
        assert!(m.compte(&j, "Alex_hl", 10).is_none());
    }

    #[test]
    fn comptes_minecraft_du_jeton() {
        let paire = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        let m = MistId::avec(paire.public_key().as_ref().to_vec(), "https://id.example");
        let mut r = revendications();
        r["premium"] = json!([{ "name": "Notch", "uuid": "069a79f4-44e9-4726-a5be-fca90e38aaf5" }]);
        let j = signer(&paire, "EdDSA", &r);
        assert_eq!(m.minecraft(&j, "alex_hl", 500).as_deref(), Some("b50ad385829d3141a2167e7d7539ba7f"));
        assert_eq!(m.minecraft(&j, "notch", 500).as_deref(), Some("069a79f444e94726a5befca90e38aaf5"));
        assert!(m.minecraft(&j, "Autre", 500).is_none());
        // un premium n'ouvre pas le réseau par la porte des comptes hors ligne
        assert!(m.compte(&j, "Notch", 500).is_none());
        // une version d'UUID qui ne va pas avec sa liste est refusée
        r["premium"] = json!([{ "name": "Faux", "uuid": "b50ad385-829d-3141-a216-7e7d7539ba7f" }]);
        assert!(m.minecraft(&signer(&paire, "EdDSA", &r), "Faux", 500).is_none());
    }

    #[test]
    fn jetons_refuses() {
        let paire = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        let autre = Ed25519KeyPair::from_seed_unchecked(&[8u8; 32]).unwrap();
        let m = MistId::avec(paire.public_key().as_ref().to_vec(), "https://id.example");
        // signé par une autre clé
        assert!(m.verifier(&signer(&autre, "EdDSA", &revendications()), 500).is_none());
        // autre algorithme annoncé
        assert!(m.verifier(&signer(&paire, "HS256", &revendications()), 500).is_none());
        // alg none, sans signature
        let none = format!("{}.{}.", URL_SAFE_NO_PAD.encode(r#"{"alg":"none"}"#), URL_SAFE_NO_PAD.encode(revendications().to_string()));
        assert!(m.verifier(&none, 500).is_none());
        // autre émetteur, autre audience
        let mut r = revendications();
        r["iss"] = json!("https://evil.example");
        assert!(m.verifier(&signer(&paire, "EdDSA", &r), 500).is_none());
        let mut r = revendications();
        r["aud"] = json!("autre");
        assert!(m.verifier(&signer(&paire, "EdDSA", &r), 500).is_none());
        // un UUID premium (version 4) n'est jamais accepté
        let mut r = revendications();
        r["mc"][0]["uuid"] = json!("069a79f4-44e9-4726-a5be-fca90e38aaf5");
        assert!(m.compte(&signer(&paire, "EdDSA", &r), "Alex_hl", 500).is_none());
        // corps modifié après signature
        let j = signer(&paire, "EdDSA", &revendications());
        let p: Vec<&str> = j.split('.').collect();
        let mut r = revendications();
        r["sub"] = json!("quelqu-un-d-autre");
        let faux = format!("{}.{}.{}", p[0], URL_SAFE_NO_PAD.encode(r.to_string()), p[2]);
        assert!(m.verifier(&faux, 500).is_none());
    }

    #[test]
    fn sans_cle_ferme() {
        let m = MistId { publique: None, emetteur: "https://id.example".into() };
        assert!(!m.actif());
        let paire = Ed25519KeyPair::from_seed_unchecked(&[7u8; 32]).unwrap();
        assert!(m.verifier(&signer(&paire, "EdDSA", &revendications()), 500).is_none());
    }

    #[test]
    fn ordres_de_l_equipe_a_part() {
        let paire = Ed25519KeyPair::from_seed_unchecked(&[9; 32]).unwrap();
        let m = MistId::avec(paire.public_key().as_ref().to_vec(), "https://id.mistly.cc");
        let jeton = |aud: &str| signer(&paire, "EdDSA", &json!({ "iss": "https://id.mistly.cc", "aud": aud, "sub": "x", "iat": 100, "exp": 200 }));
        // le jeton d'un joueur n'ouvre pas les données de l'équipe, et l'inverse
        assert!(m.verifier_pour(&jeton(AUDIENCE), crate::admin::AUDIENCE, 150).is_none());
        assert!(m.verifier(&jeton(crate::admin::AUDIENCE), 150).is_none());
        assert!(m.verifier_pour(&jeton(crate::admin::AUDIENCE), crate::admin::AUDIENCE, 150).is_some());
    }
}
