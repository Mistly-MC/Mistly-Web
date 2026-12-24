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
//! La boutique avant son ouverture : une gare sous la neige où la mascotte attend le train des
//! cosmétiques, et « Bientôt ».
//!
//! La scène est un modèle Blockbench rendu en vidéo : `station.webm` et
//! `station.mp4` dans public/assets/shop, avec sa première image (`station.webp`), qui reste seule
//! quand le visiteur demande moins d'animations. gare.js lance et met en pause la vidéo.
//!
//! `SHOP_OPEN=1` ouvre la vraie boutique (shop.rs) à la place de cette page.

use super::icons;
use super::layout::{self, Head, Page};
use maud::{Markup, html};

pub fn render(p: &Page) -> Markup {
    let tr = p.tr;
    let v = layout::ASSET_VERSION.as_str();
    let main = html! {
        section.gare {
            video.gare-scene #gare muted loop playsinline preload="none" aria-hidden="true" width="1920" height="1080"
                poster=(format!("/assets/shop/station.webp?v={v}")) {
                source src=(format!("/assets/shop/station.webm?v={v}")) type="video/webm";
                source src=(format!("/assets/shop/station.mp4?v={v}")) type="video/mp4";
            }
            div.gare-in {
                h1 { (tr.shop_soon) }
                p { (tr.shop_wait_p) }
                div.gare-cta {
                    a.btn.play.lg href=(layout::DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) (tr.discord_join) }
                    a.btn.lg href=(p.lien("/#download")) { (icons::download()) (tr.nav_download) }
                }
            }
            button.gare-pause #gare-pause type="button" hidden data-pause=(tr.anim_pause) data-play=(tr.anim_play) aria-label=(tr.anim_pause) { i aria-hidden="true" {} }
        }
    };
    layout::render(
        p,
        Head { title: &tr.shop_title, description: &tr.shop_wait_desc, jsonld: None, css: &["gare"], scripts: &["/js/gare.js"], body_class: "gare-page" },
        main,
    )
}
