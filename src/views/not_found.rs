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
//! Page 404 : un grand « 404 » en pixels, pris dans la brume du paysage. Le zéro est la lune (celle
//! du paysage est masquée). La brume (notfound.js) s'écarte devant la souris ou le doigt ; sans
//! script, le dessin et les liens sont là.

use super::layout::{self, Head, Page};
use maud::{Markup, PreEscaped, html};
use std::fmt::Write;

/// Un « 4 » : `#` pour un bloc.
const QUATRE: [&str; 13] = [
    "......###", ".....####", "....#####", "...###.##", "..###..##", ".###...##", "###....##", "##.....##", "#########", "#########", ".......##", ".......##", ".......##",
];
/// La lune : `#` pour un bloc, `o` pour un cratère.
const LUNE: [&str; 13] = [
    "....#####....", "..#########..", ".###oo######.", ".###oo######.", "#########o###", "#############", "##o##########", "#######oo####", "#######oo####", ".##########o.", ".###o#######.", "..#########..", "....#####....",
];

/// Les blocs `signe` d'un dessin, posé à la colonne `x`, en un seul tracé.
fn blocs(dessin: &[&str], signe: char, x: usize) -> String {
    let mut d = String::new();
    for (y, ligne) in dessin.iter().enumerate() {
        for (i, _) in ligne.chars().enumerate().filter(|(_, c)| *c == signe) {
            let _ = write!(d, "M{} {y}h1v1h-1z", x + i);
        }
    }
    d
}

pub fn render(p: &Page) -> Markup {
    let tr = p.tr;
    let quatre = blocs(&QUATRE, '#', 0) + &blocs(&QUATRE, '#', 26);
    let main = html! {
        section.hero.nf {
            div.nf-sign {
                svg viewBox="0 0 35 14" shape-rendering="crispEdges" role="img" aria-label="404" {
                    path.nf-ombre transform="translate(0 1)" d=(quatre) {}
                    path.nf-4 d=(quatre) {}
                    path.nf-lune d=(PreEscaped(blocs(&LUNE, '#', 11))) {}
                    path.nf-cratere d=(PreEscaped(blocs(&LUNE, 'o', 11))) {}
                }
            }
            canvas.nf-mist aria-hidden="true" {}
            div.nf-copy {
                h1 { (tr.nf_title.split(" – ").next().unwrap_or(&tr.nf_title)) }
                p { (tr.nf_text) }
                a.btn.play href=(p.lien("/")) { (tr.nf_back) }
                nav.nf-links aria-label=(tr.nf_title) {
                    a href=(p.lien("/docs")) { (tr.nav_docs) }
                    a href=(p.lien("/patch-notes")) { (tr.nav_patch_notes) }
                    a href=(p.lien("/shop")) { (tr.nav_shop) }
                    a href=(p.lien("/bugs")) { (tr.nav_bugs) }
                }
            }
        }
    };
    layout::render(
        p,
        Head {
            title: &tr.nf_title,
            description: &tr.nf_text,
            jsonld: None,
            css: &["notfound"],
            scripts: &["/js/notfound.js"],
            body_class: "nf-page",
        },
        main,
    )
}
