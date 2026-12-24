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
//! Traductions : un fichier TOML par langue dans `locales/`, intégré au binaire à la compilation.
//! Chaque clé est obligatoire : une clé manquante fait échouer `cargo test` (et le démarrage).

use axum::http::{HeaderMap, header};
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Fr,
    En,
    Es,
    Ru,
    It,
    Pt,
    Zh,
    Ja,
    De,
    Nl,
    Pl,
    Tr,
    Uk,
    Ko,
    Id,
}

impl Lang {
    pub const ALL: [Lang; 15] = [
        Lang::Fr, Lang::En, Lang::De, Lang::Es, Lang::Pt, Lang::It, Lang::Nl, Lang::Pl, Lang::Tr, Lang::Ru, Lang::Uk, Lang::Zh, Lang::Ja, Lang::Ko, Lang::Id,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Fr => "fr",
            Lang::En => "en",
            Lang::Es => "es",
            Lang::Ru => "ru",
            Lang::It => "it",
            Lang::Pt => "pt",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::De => "de",
            Lang::Nl => "nl",
            Lang::Pl => "pl",
            Lang::Tr => "tr",
            Lang::Uk => "uk",
            Lang::Ko => "ko",
            Lang::Id => "id",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        let code = code.get(..2)?.to_ascii_lowercase();
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// L'application n'existe qu'en FR et EN : les autres langues utilisent les captures anglaises.
    pub fn screens_dir(self) -> &'static str {
        if self == Lang::Fr { "fr" } else { "en" }
    }

    pub fn tr(self) -> &'static Tr {
        &TRANSLATIONS[Lang::ALL.iter().position(|l| *l == self).unwrap()]
    }
}

/// Déclare `Tr` (un champ par clé des fichiers `locales/*.toml`) et sa lecture.
///
/// Pas de `#[derive(Deserialize)]` : avec plus de 300 champs, serde générait une fonction géante
/// (et en trois exemplaires) que LLVM mettait plus de dix minutes à optimiser en release. Ici, la
/// lecture est une suite d'affectations simples, avec les mêmes garanties : une clé manquante,
/// inconnue ou du mauvais type fait échouer le démarrage et `cargo test`.
macro_rules! traductions {
    ($($(#[$m:meta])* pub $champ:ident : $t:ty,)*) => {
        #[derive(Default)]
        pub struct Tr {
            $($(#[$m])* pub $champ: $t,)*
        }

        impl Tr {
            fn depuis(mut table: toml::Table, code: &str) -> Tr {
                let mut tr = Tr::default();
                $( tr.$champ = Lire::lire(table.remove(stringify!($champ)), code, stringify!($champ)); )*
                if let Some(cle) = table.keys().next() {
                    panic!("locales/{code}.toml : clé inconnue `{cle}`");
                }
                tr
            }
        }
    };
}

/// Lecture d'une valeur de traduction (texte, ou liste de 12 mois).
trait Lire: Sized {
    fn lire(valeur: Option<toml::Value>, code: &str, cle: &str) -> Self;
}

impl Lire for String {
    #[inline(never)]
    fn lire(valeur: Option<toml::Value>, code: &str, cle: &str) -> Self {
        match valeur {
            Some(toml::Value::String(s)) => s,
            Some(_) => panic!("locales/{code}.toml : `{cle}` doit être un texte"),
            None => panic!("locales/{code}.toml : clé `{cle}` manquante"),
        }
    }
}

impl Lire for [String; 12] {
    #[inline(never)]
    fn lire(valeur: Option<toml::Value>, code: &str, cle: &str) -> Self {
        let textes: Vec<String> = match valeur {
            Some(toml::Value::Array(a)) => a.into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect(),
            None => panic!("locales/{code}.toml : clé `{cle}` manquante"),
            Some(_) => Vec::new(),
        };
        textes.try_into().unwrap_or_else(|_| panic!("locales/{code}.toml : `{cle}` doit contenir 12 textes"))
    }
}

traductions! {
    pub code: String,
    pub lang_name: String,
    pub title: String,
    pub description: String,
    pub date_order: String,
    pub months: [String; 12],
    pub decimal_sep: String,
    pub mb: String,
    pub og_locale: String,
    pub nav_features: String,
    pub nav_loaders: String,
    pub nav_faq: String,
    pub nav_patch_notes: String,
    pub nav_download: String,
    pub nav_language: String,
    pub hero_tag_mc: String,
    pub hero_tag_rust: String,
    pub hero_title_1: String,
    pub hero_title_2: String,
    pub hero_sub: String,
    pub hero_cta_download: String,
    pub hero_cta_notes: String,
    pub hero_free: String,
    pub nav_theme: String,
    pub nav_season: String,
    pub mega_new: String,
    pub mega_client_p: String,
    pub mega_horizon_p: String,
    pub mega_all: String,
    pub st_role_client: String,
    pub pn_project: String,
    pub os_soon: String,
    pub os_macos_p: String,
    pub os_linux_p: String,
    pub dlx_title: String,
    pub dlx_sub: String,
    pub dlx_preparing: String,
    pub dlx_started: String,
    pub dlx_s1: String,
    pub dlx_s2_setup: String,
    pub dlx_s2_port: String,
    pub dlx_s2_linux: String,
    pub dlx_s3: String,
    pub dlx_retry: String,
    pub dlx_retry_link: String,
    pub dlx_close: String,
    pub dlx_guide: String,
    pub dlx_unsigned: String,
    pub dlx_smartscreen: String,
    pub dl_exe_t: String,
    pub dl_msi_t: String,
    pub dl_format: String,
    pub docs_read: String,
    pub shop_cat_tags: String,
    pub shop_cat_tags_p: String,
    pub shop_click_hint: String,
    pub shop_close: String,
    pub shop_try_on: String,
    pub shop_hat_note: String,
    pub stat_downloads: String,
    pub stack_loaders: String,
    pub stack_system: String,
    pub stack_langs: String,
    pub gal_home_t: String,
    pub gal_home_p: String,
    pub gal_versions_t: String,
    pub gal_versions_p: String,
    pub gal_profiles_t: String,
    pub gal_profiles_p: String,
    pub gal_skin_t: String,
    pub gal_skin_p: String,
    pub gal_discover_t: String,
    pub gal_discover_p: String,
    pub gal_servers_t: String,
    pub gal_servers_p: String,
    pub gal_settings_t: String,
    pub gal_settings_p: String,
    pub gal_gallery_t: String,
    pub gal_gallery_p: String,
    pub gal_friends_t: String,
    pub gal_friends_p: String,
    pub prev_hint: String,
    pub shop_featured: String,
    pub shop_free_client: String,
    pub shop_try: String,
    pub shop_available: String,
    pub shop_cape_p: String,
    pub shop_elytra_p: String,
    pub shop_early_t: String,
    pub shop_early_p: String,
    pub shop_cloudly_t: String,
    pub shop_cloudly_p: String,
    pub shop_wings_t: String,
    pub shop_wings_p: String,
    pub shop_wings_color: String,
    pub shop_wings_membrane: String,
    pub shop_wings_bones: String,
    pub shop_tint_misty: String,
    pub shop_tint_crimson: String,
    pub shop_tint_amethyst: String,
    pub shop_tint_jade: String,
    pub shop_tint_gold: String,
    pub shop_tint_shadow: String,
    pub shop_tint_snow: String,
    pub shop_coming_t: String,
    pub shop_collection: String,
    pub shop_early_badge: String,
    pub shop_try_p: String,
    pub hero_out: String,
    pub hero_see_features: String,
    pub hero_downloads: String,
    pub hero_download_win: String,
    pub hero_download_linux: String,
    pub stat_title: String,
    pub stat_loaders: String,
    pub stat_langs: String,
    pub stat_releases: String,
    pub stat_size: String,
    pub card_label: String,
    pub card_whats_new: String,
    pub card_more: String,
    pub card_unavailable: String,
    pub card_no_notes: String,
    pub prev_label: String,
    pub prev_title: String,
    pub prev_text: String,
    pub alt_home: String,
    pub alt_versions: String,
    pub alt_skin: String,
    pub alt_horizon: String,
    pub hz_label: String,
    pub hz_title: String,
    pub hz_text: String,
    pub hz_p1: String,
    pub hz_p2: String,
    pub hz_p3: String,
    pub hz_site: String,
    pub hz_note: String,
    pub f1_t: String,
    pub f1_p: String,
    pub f2_t: String,
    pub f2_p: String,
    pub f3_t: String,
    pub f3_p: String,
    pub experimental: String,
    pub feat_label: String,
    pub feat_title: String,
    pub feat_text: String,
    pub c1_t: String,
    pub c1_p: String,
    pub c2_t: String,
    pub c2_p: String,
    pub c3_t: String,
    pub c3_p: String,
    pub c4_t: String,
    pub c4_p: String,
    pub c5_t: String,
    pub c5_p: String,
    pub c6_t: String,
    pub c6_p: String,
    pub load_label: String,
    pub load_caption: String,
    pub load_title: String,
    pub load_text: String,
    pub load_item: String,
    pub load_sources: String,
    pub dl_label: String,
    pub dl_title: String,
    pub dl_text: String,
    pub cli_title: String,
    pub cli_text: String,
    pub cli_copy: String,
    pub cli_copied: String,
    pub recommended: String,
    pub inst_t: String,
    pub inst_p: String,
    pub port_t: String,
    pub port_p: String,
    pub notes_t: String,
    pub notes_p: String,
    pub github_t: String,
    pub github_p: String,
    pub partners_title: String,
    pub faq_label: String,
    pub faq_title: String,
    pub q1: String,
    pub a1: String,
    pub q2: String,
    pub a2: String,
    pub q3: String,
    pub a3: String,
    pub q4: String,
    pub a4: String,
    pub q5: String,
    pub a5: String,
    pub cta_title: String,
    pub cta_text: String,
    pub ft_tag: String,
    pub ft_nav: String,
    pub ft_about_t: String,
    pub discord_join: String,
    pub discord_sub: String,
    pub ft_about_p: String,
    pub ft_disclaimer: String,
    pub ft_made: String,
    pub ft_credit: String,
    pub ft_credit_claude: String,
    pub ft_top: String,
    pub ft_legal_t: String,
    pub legal_notice: String,
    pub legal_privacy: String,
    pub legal_terms: String,
    pub legal_license: String,
    pub legal_updated: String,
    pub legal_untranslated: String,
    pub pn_title: String,
    pub pn_label: String,
    pub pn_h1_1: String,
    pub pn_h1_2: String,
    pub pn_sub: String,
    pub pn_browse: String,
    pub pn_all_github: String,
    pub pn_filter_all: String,
    pub pn_filter_stable: String,
    pub pn_filter_pre: String,
    pub pn_badge_latest: String,
    pub pn_badge_stable: String,
    pub pn_badge_pre: String,
    pub pn_empty: String,
    pub pn_files: String,
    pub pn_client_note: String,
    pub pn_view_github: String,
    pub pn_details: String,
    pub pn_changes: String,
    pub pn_one_change: String,
    pub pn_back: String,
    pub pn_older: String,
    pub pn_newer: String,
    pub pn_unavailable: String,
    pub nf_title: String,
    pub nf_text: String,
    pub nf_back: String,
    pub nav_docs: String,
    pub docs_title: String,
    pub docs_label: String,
    pub docs_h1_1: String,
    pub docs_h1_2: String,
    pub docs_sub: String,
    pub docs_search: String,
    pub docs_no_results: String,
    pub docs_on_page: String,
    pub docs_prev: String,
    pub docs_next: String,
    pub docs_edit: String,
    pub docs_report: String,
    pub docs_untranslated: String,
    pub docs_menu: String,
    pub docs_sec_start: String,
    pub docs_sec_play: String,
    pub docs_sec_tools: String,
    pub docs_sec_help: String,
    pub docs_sec_dev: String,
    pub nav_shop: String,
    pub shop_title: String,
    pub shop_wishlist: String,
    pub shop_wish_add: String,
    pub shop_wish_remove: String,
    pub shop_wish_empty: String,
    pub shop_wish_added: String,
    pub shop_wish_removed: String,
    pub shop_looking: String,
    pub shop_looking_p: String,
    pub shop_all_cosmetics: String,
    pub shop_popular: String,
    pub shop_popular_p: String,
    pub shop_recent: String,
    pub shop_sort: String,
    pub shop_sort_reco: String,
    pub shop_sort_az: String,
    pub shop_sort_avail: String,
    pub shop_filter_all: String,
    pub shop_share: String,
    pub shop_link_copied: String,
    pub shop_prev: String,
    pub shop_next: String,
    pub shop_search: String,
    pub shop_tab_featured: String,
    pub shop_new_t: String,
    pub shop_discover: String,
    pub shop_customize: String,
    pub shop_get: String,
    pub shop_more: String,
    pub shop_no_result: String,
    pub shop_view_all: String,
    pub shop_mega_p: String,
    pub shop_mega_all: String,
    pub shop_mega_try: String,
    pub shop_trust_1: String,
    pub shop_trust_3: String,
    pub shop_categories: String,
    pub shop_items: String,
    pub shop_label: String,
    pub shop_h1_1: String,
    pub shop_h1_2: String,
    pub shop_sub: String,
    pub shop_username: String,
    pub shop_placeholder: String,
    pub shop_continue: String,
    pub shop_invalid: String,
    pub shop_hint: String,
    pub shop_soon: String,
    pub shop_change: String,
    pub shop_badge: String,
    pub shop_cat_capes: String,
    pub shop_cat_capes_p: String,
    pub shop_cat_hats: String,
    pub shop_cat_hats_p: String,
    pub shop_cat_wings: String,
    pub shop_cat_wings_p: String,
    pub shop_cat_effects: String,
    pub shop_cat_effects_p: String,
    pub shop_preview: String,
    pub shop_drag: String,
    pub shop_view: String,
    pub shop_view_front: String,
    pub shop_view_side: String,
    pub shop_view_back: String,
    pub shop_anim: String,
    pub shop_anim_idle: String,
    pub shop_anim_walk: String,
    pub shop_anim_run: String,
    pub shop_anim_fly: String,
    pub shop_anim_crouch: String,
    pub shop_anim_hug: String,
    pub shop_emote_stop: String,
    pub shop_emote_hug_p: String,
    pub shop_emote_wave: String,
    pub shop_emote_wave_p: String,
    pub shop_emote_clap: String,
    pub shop_emote_clap_p: String,
    pub shop_emote_dance: String,
    pub shop_emote_dance_p: String,
    pub shop_emote_cheer: String,
    pub shop_emote_cheer_p: String,
    pub shop_emote_facepalm: String,
    pub shop_emote_facepalm_p: String,
    pub shop_trending: String,
    pub shop_new: String,
    pub shop_emotes_lead: String,
    pub shop_partner: String,
    pub shop_capes_lead: String,
    pub shop_hats_lead: String,
    pub shop_back: String,
    pub shop_bunny_t: String,
    pub shop_bunny_p: String,
    pub shop_xmas_t: String,
    pub shop_xmas_p: String,
    pub shop_witch_t: String,
    pub shop_witch_p: String,
    pub shop_size: String,
    pub shop_minime_t: String,
    pub shop_minime_p: String,
    pub shop_minime_name: String,
    pub shop_show_name: String,
    pub shop_partner_name: String,
    pub shop_carrier: String,
    pub shop_pets_lead: String,
    pub shop_shoulder: String,
    pub shop_shoulder_left: String,
    pub shop_shoulder_right: String,
    pub shop_emote_piggyback: String,
    pub shop_emote_piggyback_p: String,
    pub shop_own_cape: String,
    pub shop_elytra: String,
    pub shop_rotate: String,
    pub shop_reload: String,
    pub shop_reload_hint: String,
    pub shop_model_classic: String,
    pub shop_model_slim: String,
    pub shop_copy_uuid: String,
    pub shop_copied: String,
    pub shop_namemc: String,
    pub shop_cosmetics_t: String,
    pub shop_cosmetics_p: String,
    pub shop_not_found: String,
    pub shop_no_cape: String,
    pub shop_item_cape: String,
    pub shop_item_elytra: String,
    pub shop_equip: String,
    pub shop_unequip: String,
    pub shop_unsupported: String,
    pub shop_cat_bodywear: String,
    pub shop_cat_bodywear_p: String,
    pub shop_cat_pets: String,
    pub shop_cat_pets_p: String,
    pub shop_cat_emotes: String,
    pub shop_cat_emotes_p: String,
    pub shop_cat_bundles: String,
    pub shop_cat_bundles_p: String,
    pub nav_status: String,
    pub nav_donate: String,
    pub nav_brand: String,
    pub st_title: String,
    pub st_sub: String,
    pub st_all_ok: String,
    pub st_some_slow: String,
    pub st_some_down: String,
    pub st_waiting: String,
    pub st_waiting_short: String,
    pub st_checked: String,
    pub st_up: String,
    pub st_slow: String,
    pub st_down: String,
    pub st_uptime_30: String,
    pub st_hour_ago: String,
    pub st_now: String,
    pub st_no_data: String,
    pub st_group_misty_desc: String,
    pub st_group_minecraft_desc: String,
    pub st_group_mods_desc: String,
    pub st_role_horizon: String,
    pub st_incidents: String,
    pub st_no_incidents: String,
    pub st_inc_down: String,
    pub st_inc_slow: String,
    pub st_resolved: String,
    pub st_ongoing: String,
    pub st_latency: String,
    pub st_online: String,
    pub st_view_days: String,
    pub st_view_minutes: String,
    pub st_incidents_t: String,
    pub st_deploys: String,
    pub st_deploys_sub: String,
    pub st_run_ok: String,
    pub st_run_fail: String,
    pub st_run_running: String,
    pub st_run_cancel: String,
    pub st_run_queued: String,
    pub st_proj_site: String,
    pub nav_roadmap: String,
    pub nav_bugs: String,
    pub nav_blog: String,
    pub st_group_misty: String,
    pub st_group_minecraft: String,
    pub st_group_mods: String,
    pub st_role_download: String,
    pub st_role_notes: String,
    pub st_role_accounts: String,
    pub st_role_login: String,
    pub st_role_skins: String,
    pub st_role_versions: String,
    pub st_role_assets: String,
    pub st_role_libraries: String,
    pub st_role_mods: String,
    pub st_role_loaders: String,
    pub st_how: String,
}

fn parse(code: &str, src: &str) -> Tr {
    let table: toml::Table =
        toml::from_str(src).unwrap_or_else(|e| panic!("locales/{code}.toml invalide : {e}"));
    let tr = Tr::depuis(table, code);
    assert_eq!(tr.code, code, "locales/{code}.toml : `code` incorrect");
    tr
}

static TRANSLATIONS: LazyLock<[Tr; 15]> = LazyLock::new(|| {
    // Dans l'ordre de `Lang::ALL`
    Lang::ALL.map(|l| parse(l.code(), source(l)))
});

/// Le fichier de traduction d'une langue, intégré au binaire.
fn source(l: Lang) -> &'static str {
    match l {
        Lang::Fr => include_str!("../locales/fr.toml"),
        Lang::En => include_str!("../locales/en.toml"),
        Lang::Es => include_str!("../locales/es.toml"),
        Lang::Pt => include_str!("../locales/pt.toml"),
        Lang::It => include_str!("../locales/it.toml"),
        Lang::Ru => include_str!("../locales/ru.toml"),
        Lang::Zh => include_str!("../locales/zh.toml"),
        Lang::Ja => include_str!("../locales/ja.toml"),
        Lang::De => include_str!("../locales/de.toml"),
        Lang::Nl => include_str!("../locales/nl.toml"),
        Lang::Pl => include_str!("../locales/pl.toml"),
        Lang::Tr => include_str!("../locales/tr.toml"),
        Lang::Uk => include_str!("../locales/uk.toml"),
        Lang::Ko => include_str!("../locales/ko.toml"),
        Lang::Id => include_str!("../locales/id.toml"),
    }
}

/// Force le chargement des traductions (appelé au démarrage pour échouer tôt).
pub fn init() {
    LazyLock::force(&TRANSLATIONS);
}

/// Cookie de langue, partagé par tous les sous-domaines (voir `domaine_cookie`).
pub const COOKIE: &str = "mistly-lang";
/// Ancien cookie : avant le partage entre sous-domaines, chaque sous-domaine posait le sien. Le
/// navigateur l'envoyait avant le cookie partagé, et la langue choisie ailleurs était ignorée.
/// Encore lu (puis remplacé), et effacé quand on choisit une langue.
pub const ANCIEN_COOKIE: &str = "misty-lang";

/// Attribut `Domain` des cookies du site (langue, pseudo) : le domaine de `SITE_URL`, pour que
/// shop., docs. et status. partagent les mêmes réglages. Vide en local (localhost, adresse IP).
pub fn domaine_cookie() -> &'static str {
    static D: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    D.get_or_init(|| {
        let url = std::env::var("SITE_URL").unwrap_or_else(|_| "https://mistly.cc".into());
        let hote = url.split("://").nth(1).unwrap_or(&url).split(['/', ':']).next().unwrap_or("").to_ascii_lowercase();
        let hote = hote.strip_prefix("www.").unwrap_or(&hote).to_string();
        if hote.is_empty() || hote == "localhost" || !hote.contains('.') || hote.chars().all(|c| c.is_ascii_digit() || c == '.') {
            String::new()
        } else {
            format!("; Domain={hote}")
        }
    })
}

/// Choisit la langue : paramètre `?lang=`, puis cookie, puis en-tête `Accept-Language`, sinon anglais.
/// Renvoie aussi `true` si la langue vient du paramètre ou de l'ancien cookie (il faut alors poser
/// le cookie partagé).
pub fn negotiate(query: Option<&str>, headers: &HeaderMap) -> (Lang, bool) {
    if let Some(l) = query.and_then(Lang::from_code) {
        return (l, true);
    }
    let cookie = |nom: &str| {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|v| v.split(';'))
            .filter_map(|c| c.trim().split_once('='))
            .find(|(k, _)| *k == nom)
            .and_then(|(_, v)| Lang::from_code(v))
    };
    if let Some(l) = cookie(COOKIE) {
        return (l, false);
    }
    if let Some(l) = cookie(ANCIEN_COOKIE) {
        return (l, true);
    }
    let accept = headers
        .get(header::ACCEPT_LANGUAGE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let from_header = accept
        .split(',')
        .filter_map(|part| Lang::from_code(part.trim()))
        .next();
    (from_header.unwrap_or(Lang::En), false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une clé manquante, en trop ou du mauvais type est refusée (comme avec serde avant).
    #[test]
    fn locale_incomplete_refusee() {
        let fr = include_str!("../locales/fr.toml");
        let sans_titre: String = fr.lines().filter(|l| !l.starts_with("title =")).collect::<Vec<_>>().join("\n");
        let en_trop = format!("{fr}\nzz_inconnue = \"x\"\n");
        let mauvais_type = fr.replace("title = ", "title = 3 #");
        for (cas, attendu) in [(sans_titre, "clé `title` manquante"), (en_trop, "clé inconnue `zz_inconnue`"), (mauvais_type, "`title` doit être un texte")] {
            let erreur = std::panic::catch_unwind(|| parse("fr", &cas)).err().expect(attendu);
            let message = erreur.downcast_ref::<String>().cloned().unwrap_or_default();
            assert!(message.contains(attendu), "{message}");
        }
    }

    #[test]
    fn all_locales_load() {
        for l in Lang::ALL {
            assert_eq!(l.tr().code, l.code());
        }
    }

    #[test]
    fn negotiation_order() {
        let mut h = HeaderMap::new();
        h.insert(
            header::ACCEPT_LANGUAGE,
            "es-ES,es;q=0.9,en;q=0.8".parse().unwrap(),
        );
        assert_eq!(negotiate(None, &h), (Lang::Es, false));
        // l'ancien cookie est lu, et remplacé par le cookie partagé
        h.insert(header::COOKIE, "a=b; misty-lang=ru".parse().unwrap());
        assert_eq!(negotiate(None, &h), (Lang::Ru, true));
        // le cookie partagé passe avant un ancien cookie d'un sous-domaine
        h.insert(header::COOKIE, "misty-lang=ru; mistly-lang=pl".parse().unwrap());
        assert_eq!(negotiate(None, &h), (Lang::Pl, false));
        assert_eq!(negotiate(Some("it"), &h), (Lang::It, true));
        assert_eq!(negotiate(Some("xx"), &HeaderMap::new()), (Lang::En, false));
    }
}
