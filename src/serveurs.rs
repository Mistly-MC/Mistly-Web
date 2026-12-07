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
//! Page Serveurs du launcher : `GET /api/client/servers` rend la liste de `content/servers.json`.
//!
//! Chaque serveur : `name`, `address` (« hôte » ou « hôte:port »), `description`, `category`
//! (`"sponsor"` en haut de la page, `"recommended"` pour la sélection de Mistly, `""` pour les
//! autres), `tags`, `language`, et pour un sponsor `website` (site ou Discord), `icon` (logo carré)
//! et `banner` (bannière 3:1, sur l'accueil du launcher). Les images vont dans `public/assets/servers/`. Pour changer la liste : modifier le
//! fichier et pousser sur main (le site se redéploie). Le launcher garde sa propre copie de la liste
//! quand le site ne répond pas.

use axum::http::{header, HeaderValue};
use axum::response::{IntoResponse, Response};

const LISTE: &str = include_str!("../content/servers.json");

/// `GET /api/client/servers` → `{ "servers": [ … ] }`
pub async fn liste() -> Response {
    let mut reponse = (
        [(header::CONTENT_TYPE, HeaderValue::from_static("application/json"))],
        LISTE,
    )
        .into_response();
    reponse
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=600"));
    reponse
}

#[cfg(test)]
mod tests {
    use super::LISTE;

    #[test]
    fn liste_valide() {
        let v: serde_json::Value = serde_json::from_str(LISTE).unwrap();
        let serveurs = v["servers"].as_array().unwrap();
        assert!(!serveurs.is_empty());
        for s in serveurs {
            let nom = s["name"].as_str().unwrap_or_default();
            let adresse = s["address"].as_str().unwrap_or_default();
            assert!(!nom.trim().is_empty() && !adresse.trim().is_empty(), "{s}");
            assert!(
                matches!(s["category"].as_str().unwrap_or(""), "" | "sponsor" | "recommended"),
                "{s}"
            );
        }
    }
}
