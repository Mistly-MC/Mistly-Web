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
//! Pages du bug tracker : la liste (`/bugs`), un bug (`/bugs/<n>`) et le formulaire
//! (`/report-bug`). Les textes sont en français et en anglais (les autres langues voient
//! l'anglais). Tout ce qu'un joueur a écrit est échappé par maud.

use super::icons;
use super::layout::{self, DISCORD_URL, Head, Page};
use crate::bugs::{self, Auteur, Banni, Bug, Categorie, Statut};
use crate::i18n::Lang;
use maud::{Markup, html};
use std::collections::BTreeMap;

fn t<'a>(p: &Page, fr: &'a str, en: &'a str) -> &'a str {
    if p.lang == Lang::Fr { fr } else { en }
}

fn nom(p: &Page, n: (&'static str, &'static str)) -> &'static str {
    if p.lang == Lang::Fr { n.0 } else { n.1 }
}

/// « il y a 3 h » / « 3 h ago ».
fn il_y_a(p: &Page, secs: u64) -> String {
    let e = crate::registre::maintenant().saturating_sub(secs);
    let (n, u_fr, u_en) = match e {
        0..60 => return t(p, "à l'instant", "just now").into(),
        60..3600 => (e / 60, "min", "min"),
        3600..86_400 => (e / 3600, "h", "h"),
        86_400..2_592_000 => (e / 86_400, "j", "d"),
        _ => (e / 2_592_000, "mois", "mo"),
    };
    if p.lang == Lang::Fr { format!("il y a {n} {u_fr}") } else { format!("{n} {u_en} ago") }
}

fn puce_statut(p: &Page, s: Statut) -> Markup {
    html! { span.bg-status.(s.code()) { i {} (nom(p, s.nom())) } }
}

fn lien_liste(statut: Option<Statut>, categorie: Option<Categorie>, page: usize) -> String {
    let mut q = Vec::new();
    if let Some(s) = statut {
        q.push(format!("status={}", s.code()));
    }
    if let Some(c) = categorie {
        q.push(format!("category={}", c.code()));
    }
    if page > 1 {
        q.push(format!("page={page}"));
    }
    if q.is_empty() { "/bugs".into() } else { format!("/bugs?{}", q.join("&")) }
}

fn rendu(p: &Page, titre: &str, description: &str, main: Markup, scripts: &[&str]) -> Markup {
    layout::render(
        p,
        Head { title: &format!("{titre} – Mistly MC"), description, jsonld: None, css: &["home", "contenu", "bugs"], scripts, body_class: "" },
        main,
    )
}

// ---------- Liste ----------

pub struct Liste<'a> {
    pub bugs: &'a [Bug],
    pub comptes: BTreeMap<&'static str, usize>,
    pub statut: Option<Statut>,
    pub categorie: Option<Categorie>,
    pub page: usize,
    pub pages: usize,
    pub connecte: Option<Auteur>,
}

pub fn liste(p: &Page, l: &Liste) -> Markup {
    let total: usize = l.comptes.values().sum();
    let main = html! {
        section.hero.ct-hero {
            div.col.ct-head {
                span.label { "Bug tracker" }
                h1 { (t(p, "Les bugs", "Known")) " " span.soft { (t(p, "signalés.", "bugs.")) } }
                p.sub { (t(p, "Les problèmes signalés par les joueurs, et où l'équipe en est. Un bug qui n'est pas dans la liste ? Signale-le, avec une capture d'écran.", "Problems reported by players, and where the team is with each one. Not on the list? Report it, with a screenshot.")) }
                div.ct-ctas {
                    a.btn.play href="/report-bug" { (icons::bug()) span { (t(p, "Signaler un bug", "Report a bug")) } }
                    a.btn href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) span { "Discord" } }
                }
            }
        }
        section.blk {
            div.col.bg-wrap {
                nav.bg-filters aria-label=(t(p, "Filtrer par statut", "Filter by status")) {
                    a href=(lien_liste(None, l.categorie, 1)) aria-current=[l.statut.is_none().then_some("page")] { (t(p, "Tous", "All")) span { (total) } }
                    @for s in Statut::TOUS {
                        a href=(lien_liste(Some(s), l.categorie, 1)) aria-current=[(l.statut == Some(s)).then_some("page")] {
                            i.bg-dot.(s.code()) {} (nom(p, s.nom())) span { (l.comptes.get(s.code()).copied().unwrap_or(0)) }
                        }
                    }
                }
                nav.bg-cats aria-label=(t(p, "Filtrer par partie", "Filter by area")) {
                    a href=(lien_liste(l.statut, None, 1)) aria-current=[l.categorie.is_none().then_some("page")] { (t(p, "Partout", "Everywhere")) }
                    @for c in Categorie::TOUTES {
                        a href=(lien_liste(l.statut, Some(c), 1)) aria-current=[(l.categorie == Some(c)).then_some("page")] { (nom(p, c.nom())) }
                    }
                }
                @if l.bugs.is_empty() {
                    div.bg-empty {
                        (icons::check())
                        p { (t(p, "Aucun bug ici pour l'instant.", "No bugs here for now.")) }
                    }
                } @else {
                    ul.bg-list {
                        @for b in l.bugs {
                            li {
                                a.bg-row href=(format!("/bugs/{}", b.id)) {
                                    span.bg-id { "#" (b.id) }
                                    div.bg-main {
                                        h2 { (b.titre) }
                                        div.bg-meta {
                                            (puce_statut(p, b.statut))
                                            span.bg-cat { (nom(p, b.categorie.nom())) }
                                            @if let Some(v) = &b.version { span.bg-ver { (v) } }
                                            span.bg-who { img src=(b.auteur.avatar_url()) alt="" width="18" height="18" loading="lazy" referrerpolicy="no-referrer"; (b.auteur.nom) }
                                            span.bg-when { (il_y_a(p, b.cree)) }
                                        }
                                    }
                                    div.bg-side {
                                        @if !b.images.is_empty() {
                                            img.bg-thumb src=(format!("/bugs/img/{}", b.images[0])) alt="" loading="lazy";
                                            @if b.images.len() > 1 { span.bg-more { "+" (b.images.len() - 1) } }
                                        }
                                        @if b.reponse.is_some() { span.bg-staff title=(t(p, "L'équipe a répondu", "The team replied")) { "Staff" } }
                                    }
                                }
                            }
                        }
                    }
                    @if l.pages > 1 {
                        nav.bg-pages aria-label="Pages" {
                            @if l.page > 1 { a.btn.sm href=(lien_liste(l.statut, l.categorie, l.page - 1)) { (icons::arrow_left()) (t(p, "Précédente", "Previous")) } }
                            span { (l.page) " / " (l.pages) }
                            @if l.page < l.pages { a.btn.sm href=(lien_liste(l.statut, l.categorie, l.page + 1)) { (t(p, "Suivante", "Next")) (icons::arrow_right()) } }
                        }
                    }
                }
                p.ct-note {
                    @if let Some(c) = &l.connecte {
                        (t(p, "Connecté avec Mist ID : ", "Signed in with Mist ID: ")) strong { (c.nom) } ". "
                    }
                    (t(p, "Les rapports abusifs (spam, insultes, faux bugs) mènent à un bannissement du bug tracker.", "Abusive reports (spam, insults, fake bugs) get you banned from the bug tracker."))
                }
            }
        }
    };
    rendu(p, "Bug tracker", t(p, "Les bugs de Mistly Launcher, Mistly Client et du site signalés par les joueurs, et leur avancement.", "Bugs in Mistly Launcher, Mistly Client and the website reported by players, and their progress."), main, &[])
}

// ---------- Un bug ----------

pub fn detail(p: &Page, b: &Bug, msg: Option<&str>) -> Markup {
    let main = html! {
        section.hero.ct-hero {
            div.col.ct-head.bg-head {
                a.bg-back href="/bugs" { (icons::arrow_left()) "Bug tracker" }
                @if msg == Some("sent") {
                    div.bg-flash.ok role="status" { (icons::check()) span { (t(p, "Merci ! Ton rapport est arrivé chez l'équipe.", "Thanks! Your report reached the team.")) } }
                }
                span.label { "Bug #" (b.id) }
                h1.bg-title { (b.titre) }
                div.bg-meta.big {
                    (puce_statut(p, b.statut))
                    span.bg-cat { (nom(p, b.categorie.nom())) }
                    @if let Some(v) = &b.version { span.bg-ver { (v) } }
                    span.bg-who { img src=(b.auteur.avatar_url()) alt="" width="20" height="20" referrerpolicy="no-referrer"; (b.auteur.nom) }
                    span.bg-when { (il_y_a(p, b.cree)) }
                    @if let Some(url) = &b.issue {
                        a.bg-issue href=(url) target="_blank" rel="noopener" title=(t(p, "Suivre ce bug sur GitHub", "Follow this bug on GitHub")) {
                            (icons::github()) "Issue #" (url.rsplit('/').next().unwrap_or(""))
                        }
                    }
                }
            }
        }
        section.blk {
            div.col.bg-wrap {
                article.bg-body {
                    p.bg-text { (b.description) }
                    @if !b.images.is_empty() {
                        div.bg-shots {
                            @for n in &b.images {
                                a href=(format!("/bugs/img/{n}")) target="_blank" rel="noopener" {
                                    img src=(format!("/bugs/img/{n}")) alt=(t(p, "Capture jointe au rapport", "Screenshot attached to the report")) loading="lazy";
                                }
                            }
                        }
                    }
                }
                @if let Some(r) = &b.reponse {
                    aside.bg-reply {
                        header { img src="/assets/icone.png" alt="" width="22" height="22"; strong { (t(p, "Réponse de l'équipe Mistly", "Reply from the Mistly team")) } }
                        p.bg-text { (r) }
                    }
                }
                p.ct-note {
                    (t(p, "Tu as le même problème ? Pas besoin d'un nouveau rapport : ajoute les détails sur notre ", "Same problem? No need for a new report: add details on our "))
                    a href=(DISCORD_URL) target="_blank" rel="noopener" { "Discord" } "."
                }
            }
        }
    };
    let titre = format!("Bug #{} · {}", b.id, b.titre);
    rendu(p, &titre, t(p, "Un bug signalé sur le bug tracker de Mistly.", "A bug reported on Mistly's bug tracker."), main, &[])
}

// ---------- Formulaire ----------

fn message(p: &Page, code: &str) -> Option<(bool, &'static str)> {
    let fr = p.lang == Lang::Fr;
    let m = |a: &'static str, b: &'static str| Some((false, if fr { a } else { b }));
    match code {
        "login" => m("Connecte-toi avec ton Mist ID pour signaler un bug.", "Sign in with your Mist ID to report a bug."),
        "login_cancel" => m("Connexion Mist ID annulée.", "Mist ID sign-in cancelled."),
        "login_fail" => m("La connexion avec Mist ID n'a pas marché. Réessaie.", "Signing in with Mist ID failed. Try again."),
        "banned" => m("Ce compte ne peut plus signaler de bugs.", "This account can no longer report bugs."),
        "title" => m("Le titre est trop court (5 caractères au moins).", "The title is too short (at least 5 characters)."),
        "description" => m("Décris le problème un peu plus (20 caractères au moins).", "Describe the problem a bit more (at least 20 characters)."),
        "category" => m("Choisis où le bug se produit.", "Choose where the bug happens."),
        "image_type" => m("Seules les images PNG, JPEG et WebP sont acceptées.", "Only PNG, JPEG and WebP images are accepted."),
        "image_big" => m("Une image dépasse 5 Mo.", "An image is over 5 MB."),
        "image_count" => m("4 images au plus.", "4 images at most."),
        "too_big" => m("Le rapport est trop lourd (4 images de 5 Mo au plus).", "The report is too large (4 images of 5 MB at most)."),
        "captcha" => m("La vérification anti-robots n'est pas passée. Réessaie.", "The anti-bot check didn't go through. Try again."),
        "rate" => m("Tu as envoyé beaucoup de rapports : réessaie un peu plus tard.", "You've sent a lot of reports: try again a bit later."),
        "invalid" | "server" => m("Le rapport n'a pas pu être enregistré. Réessaie.", "The report couldn't be saved. Try again."),
        _ => None,
    }
}

pub fn formulaire(p: &Page, actif: bool, compte: Option<&Auteur>, banni: Option<&Banni>, msg: Option<&str>, captcha: Option<&str>) -> Markup {
    let flash = msg.and_then(|m| message(p, m));
    let main = html! {
        section.hero.ct-hero {
            div.col.ct-head {
                span.label { "Report bug" }
                h1 { (t(p, "Signaler", "Report")) " " span.soft { (t(p, "un bug.", "a bug.")) } }
                p.sub { (t(p, "Explique ce qui se passe et joins des captures d'écran : le rapport arrive directement chez l'équipe, et apparaît dans le bug tracker.", "Explain what happens and attach screenshots: the report goes straight to the team, and shows up in the bug tracker.")) }
            }
        }
        section.blk {
            div.col.bg-wrap.bg-form-wrap {
                @if let Some((_, m)) = flash { div.bg-flash.err role="alert" { (icons::alert()) span { (m) } } }
                @if !actif {
                    div.bg-card.center {
                        (icons::bug())
                        h2 { (t(p, "Bientôt disponible", "Coming soon")) }
                        p { (t(p, "Les rapports depuis le site ouvrent très vite. En attendant, signale le bug sur notre Discord.", "Reports from the website open very soon. Meanwhile, report the bug on our Discord.")) }
                        a.btn.play href=(DISCORD_URL) target="_blank" rel="noopener" { (icons::discord()) span { "Discord" } }
                    }
                } @else if let Some(b) = banni {
                    div.bg-card.center {
                        (icons::alert())
                        h2 { (t(p, "Compte banni du bug tracker", "Account banned from the bug tracker")) }
                        @if !b.raison.is_empty() { p { (t(p, "Raison : ", "Reason: ")) (b.raison) } }
                        p.muted { (t(p, "Si c'est une erreur, contacte l'équipe sur Discord.", "If this is a mistake, contact the team on Discord.")) }
                    }
                } @else if let Some(c) = compte {
                    form.bg-form method="post" action="/report-bug" enctype="multipart/form-data" data-bug-form {
                        div.bg-account {
                            img src=(c.avatar_url()) alt="" width="32" height="32" referrerpolicy="no-referrer";
                            span { (t(p, "Connecté avec Mist ID : ", "Signed in with Mist ID: ")) strong { (c.nom) } }
                            button.btn.sm.ghost type="submit" form="bg-logout" { (t(p, "Se déconnecter", "Sign out")) }
                        }
                        label.bg-field {
                            span { (t(p, "Titre", "Title")) }
                            input type="text" name="title" required minlength=(bugs::MIN_TITRE) maxlength=(bugs::MAX_TITRE) placeholder=(t(p, "Ex. : le jeu plante au lancement en 1.21.11", "E.g. the game crashes on launch in 1.21.11")) autocomplete="off";
                        }
                        div.bg-two {
                            label.bg-field {
                                span { (t(p, "Où ?", "Where?")) }
                                select name="category" required {
                                    option value="" { (t(p, "Choisir…", "Choose…")) }
                                    @for c in Categorie::TOUTES { option value=(c.code()) { (nom(p, c.nom())) } }
                                }
                            }
                            label.bg-field {
                                span { (t(p, "Version (facultatif)", "Version (optional)")) }
                                input type="text" name="version" maxlength=(bugs::MAX_VERSION) placeholder="0.5.0 · 1.21.11" autocomplete="off";
                            }
                        }
                        label.bg-field {
                            span { (t(p, "Ce qui se passe", "What happens")) }
                            textarea name="description" required minlength=(bugs::MIN_DESCRIPTION) maxlength=(bugs::MAX_DESCRIPTION) rows="8" placeholder=(t(p, "Ce que tu faisais, ce qui s'est passé, ce que tu attendais. Les étapes pour le refaire aident beaucoup.", "What you were doing, what happened, what you expected. Steps to reproduce help a lot.")) {}
                        }
                        div.bg-field {
                            span { (t(p, "Captures d'écran (4 au plus, 5 Mo chacune)", "Screenshots (4 at most, 5 MB each)")) }
                            label.bg-drop {
                                input type="file" name="images" accept="image/png,image/jpeg,image/webp" multiple data-bug-images;
                                (icons::image())
                                span { (t(p, "Choisir des images ou les glisser ici", "Choose images or drop them here")) }
                                small { "PNG · JPEG · WebP" }
                            }
                            div.bg-previews data-bug-previews {}
                        }
                        // le script de Cloudflare est ajouté par bugs.js, qui donne le thème de la page
                        @if let Some(cle) = captcha {
                            div.bg-captcha.cf-turnstile data-sitekey=(cle) data-action=(crate::captcha::ACTION) data-size="flexible" data-language=(t(p, "fr", "en")) data-bug-captcha=(crate::captcha::ORIGINE) {}
                            noscript { p.muted { (t(p, "Active JavaScript pour passer la vérification anti-robots.", "Turn on JavaScript to pass the anti-bot check.")) } }
                        }
                        p.bg-flash.err role="alert" data-bug-attente hidden { (icons::alert()) span { (t(p, "Attends la fin de la vérification anti-robots, puis renvoie le rapport.", "Wait for the anti-bot check to finish, then send the report again.")) } }
                        div.bg-submit {
                            p.muted { (t(p, "Ton nom Mist ID (et la tête de ton compte premium) est affiché avec le rapport. Les métadonnées des images (position GPS…) sont retirées.", "Your Mist ID name (and your premium account's head) is shown with the report. Image metadata (GPS location…) is removed.")) }
                            button.btn.play type="submit" { (icons::bug()) span { (t(p, "Envoyer le rapport", "Send the report")) } }
                        }
                    }
                    form #bg-logout method="post" action="/bugs/logout" {}
                } @else {
                    div.bg-card.center {
                        (icons::id_card())
                        h2 { (t(p, "Connecte-toi avec ton Mist ID", "Sign in with your Mist ID")) }
                        p { (t(p, "Pour éviter le spam, chaque rapport est lié à un Mist ID, le compte Mistly (Google ou Discord). Mistly ne garde que ton nom.", "To avoid spam, each report is tied to a Mist ID, the Mistly account (Google or Discord). Mistly only keeps your name.")) }
                        a.btn.play href="/bugs/login?next=/report-bug" { (icons::id_card()) span { (t(p, "Continuer avec Mist ID", "Continue with Mist ID")) } }
                    }
                }
                p.ct-note {
                    a href="/bugs" { (t(p, "Voir les bugs déjà signalés", "See bugs already reported")) } " · "
                    (t(p, "Les rapports abusifs mènent à un bannissement.", "Abusive reports lead to a ban."))
                }
            }
        }
    };
    rendu(p, t(p, "Signaler un bug", "Report a bug"), t(p, "Signale un bug de Mistly Launcher, Mistly Client ou du site, avec des captures d'écran.", "Report a bug in Mistly Launcher, Mistly Client or the website, with screenshots."), main, &["/js/bugs.js"])
}
