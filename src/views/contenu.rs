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
//! Pages de la roadmap (`/roadmap`) et des articles (`/articles`, `/articles/<slug>`).
//! Les textes de ces pages sont en français et en anglais (les autres langues voient l'anglais).

use super::icons;
use super::layout::{self, DISCORD_URL, Head, Page};
use crate::contenu::{self, Article, Avancement, Chantier, Projet};
use crate::format;
use crate::i18n::Lang;
use maud::{Markup, PreEscaped, html};

/// Dépôt du site, pour le lien « Modifier cette page ».
const WEB_REPO: &str = "Mistly-MC/Mistly-Web";

/// Un texte en français ou en anglais.
fn t<'a>(p: &Page, fr: &'a str, en: &'a str) -> &'a str {
    if p.lang == Lang::Fr { fr } else { en }
}

// ---------- Roadmap ----------

/// Le dessin d'un projet, en 7 × 7 pixels (`#` : plein).
fn motif(projet: Projet) -> Markup {
    let lignes: [&str; 7] = match projet {
        Projet::Launcher => ["#......", "###....", "#####..", "#######", "#####..", "###....", "#......"],
        Projet::Client => ["#######", "#.#.#.#", "#######", "#.....#", "#..#..#", "#.....#", "#######"],
        Projet::Site => ["#######", "#.#...#", "#######", "#.....#", "#.###.#", "#.....#", "#######"],
        Projet::Horizon => ["...#...", ".#...#.", "..###..", ".#####.", "#######", ".......", "#######"],
        Projet::Android => ["#.....#", ".#...#.", ".#####.", "##.#.##", "#######", "#######", "......."],
        Projet::Account => ["..###..", "..###..", "..###..", ".......", ".#####.", "#######", "#######"],
    };
    let mut d = String::new();
    for (y, ligne) in lignes.iter().enumerate() {
        for (x, _) in ligne.bytes().enumerate().filter(|(_, c)| *c == b'#') {
            d.push_str(&format!("M{x} {y}h1v1h-1z"));
        }
    }
    html! { svg.rm-motif viewBox="0 0 7 7" shape-rendering="crispEdges" aria-hidden="true" { path d=(d) {} } }
}

/// La brume en pixels où montent les blocs prévus : dense au
/// pied du ciel, elle se dissipe vers le bas. Le
/// tirage est fixe, la page est la même à chaque visite.
fn brume() -> Markup {
    const L: u32 = 60;
    const H: u32 = 34;
    // un bruit lissé : la moyenne de quatre tirages voisins, sur des bancs plus larges que hauts
    let hasard = |x: u32, y: u32| {
        let n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177);
        f64::from((n ^ (n >> 16)) & 0xffff) / 65535.0
    };
    let bruit = |x: u32, y: u32| {
        let (gx, gy) = (f64::from(x) / 7.0, f64::from(y) / 3.0);
        let (ix, iy) = (gx as u32, gy as u32);
        let (fx, fy) = (gx.fract(), gy.fract());
        let haut = hasard(ix, iy) * (1.0 - fx) + hasard(ix + 1, iy) * fx;
        let bas = hasard(ix, iy + 1) * (1.0 - fx) + hasard(ix + 1, iy + 1) * fx;
        haut * (1.0 - fy) + bas * fy
    };
    let mut tons = [String::new(), String::new(), String::new()];
    for y in 0..H {
        for x in 0..L {
            // le banc le plus épais est au quart de la hauteur, et ses bords s'effilochent
            let h = f64::from(y) / f64::from(H) - 0.27;
            let densite = bruit(x, y) + 0.5 - if h < 0.0 { -3.4 * h } else { 1.25 * h };
            let ton = match densite {
                d if d > 0.95 => 2,
                d if d > 0.72 => 1,
                d if d > 0.5 => 0,
                _ => continue,
            };
            tons[ton].push_str(&format!("M{x} {y}h1v1h-1z"));
        }
    }
    html! {
        svg.rm-brume viewBox=(format!("0 0 {L} {H}")) preserveAspectRatio="none" shape-rendering="crispEdges" aria-hidden="true" {
            @for (i, d) in tons.iter().enumerate() { path.(format!("b{i}")) d=(d) {} }
        }
    }
}

/// Les rangées du mur, comme des briques : deux blocs, puis trois, puis deux… La dernière rangée
/// s'étire quand il en manque.
fn rangees<'a>(blocs: &[&'a Chantier], mut par: usize) -> Vec<Vec<&'a Chantier>> {
    let mut reste = blocs;
    let mut rangs = Vec::new();
    while !reste.is_empty() {
        let (rang, suite) = reste.split_at(par.min(reste.len()));
        rangs.push(rang.to_vec());
        reste = suite;
        par = if par == 3 { 2 } else { 3 };
    }
    rangs
}

pub fn roadmap(p: &Page) -> Markup {
    // de haut en bas : ce qui est encore dans la brume, ce qu'on pose, ce qui est posé
    let etages = [
        (Avancement::Planned, t(p, "Ensuite", "Next"), t(p, "Encore dans la brume. Pas de date promise.", "Still in the mist. No promised dates."), 3),
        (Avancement::Progress, t(p, "Maintenant", "Now"), t(p, "Les blocs qu'on pose en ce moment.", "The blocks we're placing right now."), 2),
        (Avancement::Done, t(p, "Déjà sorti", "Shipped"), t(p, "Du plus récent au plus ancien.", "Newest first."), 3),
    ];
    let main = html! {
        section.hero.ct-hero.rm-hero {
            div.col.ct-head {
                h1 { (t(p, "Mistly se construit bloc par bloc", "Mistly is built block by block")) }
                p.sub { (t(p, "En bas, ce qui est déjà sorti. En haut, dans la brume, ce qui arrive.", "At the bottom, what has shipped. At the top, in the mist, what comes next.")) }
                div.ct-ctas {
                    a.btn.play href="/patch-notes" { (icons::notes()) span { (p.tr.nav_patch_notes) } }
                    a.btn href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) span { (t(p, "Proposer une idée", "Suggest an idea")) } }
                }
            }
        }
        section.blk.rm {
            div.col {
                @for (statut, titre, sous, par) in etages {
                    @let mut blocs: Vec<&Chantier> = contenu::roadmap().iter().filter(|c| c.status == statut).collect();
                    // les plus lointains en haut, puis les plus récents
                    @let () = blocs.reverse();
                    @if !blocs.is_empty() {
                        div.rm-etage.(statut.slug()) #(statut.slug()) {
                            @if statut == Avancement::Planned { (brume()) }
                            header.rm-titre {
                                h2 { (titre) }
                                p { (sous) }
                            }
                            div.rm-mur {
                                @for rang in rangees(&blocs, par) {
                                    div.rm-rang.(format!("n{}", rang.len())) {
                                        @for c in rang {
                                            article.rm-bloc.(c.project.slug()) {
                                                div.rm-qui {
                                                    (motif(c.project))
                                                    span { (c.project.nom()) }
                                                    @if let Some(v) = &c.version { span.rm-ver { (v) } }
                                                }
                                                h3 { (c.titre(p.lang)) }
                                                p { (c.description(p.lang)) }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                p.ct-note {
                    (t(p, "L'ordre peut changer. Ce qui sort est détaillé dans les ", "The order can change. What ships is detailed in the "))
                    a href="/patch-notes" { (p.tr.nav_patch_notes) } "."
                }
            }
        }
    };
    layout::render(
        p,
        Head {
            title: &format!("{} – Mistly MC", p.tr.nav_roadmap),
            description: t(p, "La roadmap de Mistly : ce qui est en cours, prévu et terminé pour le launcher, Mistly Client et le site.", "Mistly's roadmap: what's in progress, planned and shipped for the launcher, Mistly Client and the site."),
            jsonld: None,
            css: &["home", "contenu"],
            scripts: &[],
            body_class: "roadmap-page",
        },
        main,
    )
}

// ---------- Articles ----------

fn meta(p: &Page, a: &Article) -> Markup {
    html! {
        span.ar-meta {
            @if let Some(tag) = &a.tag { span.ar-tag { (tag) } }
            time datetime=(a.date.to_string()) { (format::jour(p.tr, a.date, true)) }
            span { "·" }
            span { (a.minutes) " min" }
        }
    }
}

pub fn articles(p: &Page) -> Markup {
    let liste = contenu::articles(p.lang);
    let main = html! {
        section.hero.ct-hero {
            div.col.ct-head {
                span.label { (p.tr.nav_blog) }
                h1 { (t(p, "Les nouvelles", "News from")) " " span.soft { (t(p, "de Mistly.", "Mistly.")) } }
                p.sub { (t(p, "Annonces des nouvelles versions, coulisses du développement et guides.", "Release announcements, behind the scenes and guides.")) }
                div.ct-ctas {
                    a.btn.play href="/roadmap" { (icons::layers()) span { (p.tr.nav_roadmap) } }
                    a.btn href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) span { "Discord" } }
                }
            }
        }
        section.blk {
            div.col {
                h2.blk-title { (p.tr.nav_blog) sup { "(" (liste.len()) ")" } }
                div.cells.c2.ar-grid {
                    @for (i, a) in liste.iter().enumerate() {
                        a.ar-card.une[i == 0] href=(format!("/articles/{}", a.slug)) {
                            (meta(p, a))
                            h3 { (a.title) }
                            p { (a.description) }
                            span.ar-more { (t(p, "Lire l'article", "Read the article")) (icons::arrow_right()) }
                        }
                    }
                }
            }
        }
    };
    layout::render(
        p,
        Head {
            title: &format!("{} – Mistly MC", p.tr.nav_blog),
            description: t(p, "Les articles de Mistly : nouvelles versions, coulisses et guides.", "Mistly articles: new releases, behind the scenes and guides."),
            jsonld: None,
            css: &["home", "contenu"],
            scripts: &[],
            body_class: "articles-page",
        },
        main,
    )
}

pub fn article(p: &Page, a: &Article) -> Markup {
    let tr = p.tr;
    let autres: Vec<&Article> = contenu::articles(p.lang).into_iter().filter(|x| x.slug != a.slug).take(3).collect();
    let main = html! {
        div.col.docs-grid {
            aside.docs-side aria-label=(tr.nav_blog) {
                nav.docs-nav {
                    div.nav-sec {
                        span.small { (tr.nav_blog) }
                        ul {
                            @for x in contenu::articles(p.lang) {
                                li { a href=(format!("/articles/{}", x.slug)) aria-current=[(x.slug == a.slug).then_some("page")] { (x.title) } }
                            }
                        }
                    }
                }
            }
            article.doc {
                nav.crumbs aria-label="Breadcrumb" {
                    a href="/" { "Mistly" }
                    span { "/" }
                    a href="/articles" { (tr.nav_blog) }
                }
                @if a.lang_dir != p.lang.code() && !tr.legal_untranslated.is_empty() {
                    p.untranslated { (icons::globe()) (tr.legal_untranslated) }
                }
                (meta(p, a))
                h1 { (a.title) }
                p.lead { (a.description) }
                div.md-doc { (PreEscaped(&a.html)) }
                @if !autres.is_empty() {
                    div.ar-next {
                        span.small { (t(p, "À lire aussi", "Read next")) }
                        @for x in autres {
                            a href=(format!("/articles/{}", x.slug)) { strong { (x.title) } (icons::arrow_right()) }
                        }
                    }
                }
                div.doc-foot {
                    a href=(format!("https://github.com/{WEB_REPO}/blob/main/{}", a.path)) target="_blank" rel="noopener" { (icons::github()) (tr.docs_edit) }
                }
            }
            @if !a.toc.is_empty() {
                aside.docs-toc {
                    span.small { (tr.docs_on_page) }
                    ul {
                        @for e in &a.toc {
                            li.lvl3[e.level == 3] { a href=(format!("#{}", e.id)) { (e.text) } }
                        }
                    }
                }
            }
        }
    };
    layout::render(
        p,
        Head {
            title: &format!("{} – Mistly MC", a.title),
            description: &a.description,
            jsonld: None,
            css: &["docs", "contenu"],
            scripts: &[],
            body_class: "docs",
        },
        main,
    )
}
