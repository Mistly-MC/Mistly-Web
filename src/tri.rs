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
//! Tri des rapports de logs dans le tableau de bord : la cause probable d'un plantage, lue dans
//! le journal (mêmes règles que le diagnostic du launcher, `misty-core/src/systeme/diagnostic.rs`),
//! et le tri fait à la main par l'équipe (corrigé, inutile).

/// Causes reconnues : code (dans l'adresse) et nom affiché, de la plus précise à la plus vague.
pub const CAUSES: [(&str, &str); 10] = [
    ("incompatible", "Incompatible mods"),
    ("version", "Mod for another version"),
    ("duplicate", "Duplicate mods"),
    ("mixin", "Mixin failed"),
    ("java", "Java too old"),
    ("memory", "Out of memory"),
    ("gpu", "Graphics driver"),
    ("mod", "Mod error"),
    ("missing", "Missing class"),
    ("other", "Other"),
];

/// Tri à la main : code et nom affiché.
pub const TRIS: [(&str, &str); 2] = [("fixed", "Fixed"), ("useless", "Useless")];

#[cfg(test)]
pub fn nom_cause(code: &str) -> &'static str {
    CAUSES.iter().find(|c| c.0 == code).map_or("Other", |c| c.1)
}

pub fn nom_tri(code: &str) -> Option<&'static str> {
    TRIS.iter().find(|t| t.0 == code).map(|t| t.1)
}

fn contient(l: &str, motifs: &[&str]) -> bool {
    motifs.iter().any(|m| l.contains(m))
}

/// La cause probable d'un plantage, et le mod en cause quand le journal le nomme.
pub fn cause(log: &str) -> (&'static str, Option<String>) {
    let lignes: Vec<&str> = log.lines().collect();
    for (i, l) in lignes.iter().enumerate() {
        if contient(l, &["Incompatible mods found!", "Incompatible mod set!", "Mod resolution encountered an incompatible mod set", "Missing or unsupported mandatory dependencies", "Missing mandatory dependencies", "Mod loading has failed"]) {
            let version = lignes.iter().skip(i + 1).take(40).any(|s| s.contains("'minecraft'") || s.to_lowercase().contains("of minecraft"));
            return (if version { "version" } else { "incompatible" }, None);
        }
        if contient(l, &["is not a valid mod file", "needs language provider", "File is not a valid mod"]) {
            return ("version", None);
        }
        if contient(l, &["Found duplicate mods", "duplicate mods found", "Duplicate mods", "Found 2 mods with the same id"]) {
            return ("duplicate", None);
        }
        if contient(l, &["UnsupportedClassVersionError", "has been compiled by a more recent version of the Java Runtime"]) {
            return ("java", None);
        }
        if contient(l, &["java.lang.OutOfMemoryError", "Could not reserve enough space for", "Invalid maximum heap size"]) {
            return ("memory", None);
        }
        if contient(l, &["Mixin apply failed", "MixinApplyError", "InvalidInjectionException", "Mixin prepare failed", "MixinTransformerError"]) {
            let config = lignes[i..].iter().take(10).find_map(|s| {
                let fin = s.find(".json")? + 5;
                let debut = s[..fin].rfind(['[', ' ', '\'', '"', '(']).map_or(0, |d| d + 1);
                Some(s[debut..fin].to_string()).filter(|n| n.len() > 5)
            });
            return ("mixin", config);
        }
        if contient(l, &["GLFW error 65542", "GLFW error 65543", "WGL: The driver does not appear to support OpenGL", "Pixel format not accelerated", "No OpenGL context", "VK_ERROR_DEVICE_LOST", "GpuDeviceLossException", "DXGI_ERROR_DEVICE_REMOVED"]) {
            return ("gpu", None);
        }
    }
    if let Some(m) = mod_en_cause(&lignes) {
        return ("mod", Some(m));
    }
    if lignes.iter().any(|l| contient(l, &["java.lang.NoSuchMethodError", "java.lang.NoClassDefFoundError", "java.lang.NoSuchFieldError", "java.lang.ClassNotFoundException"])) {
        return ("missing", None);
    }
    ("other", None)
}

/// Paquets du jeu, de Java et des loaders : jamais « le mod en cause ».
const PAQUETS_DU_JEU: [&str; 22] = [
    "net.minecraft.", "com.mojang.", "java.", "javax.", "jdk.", "sun.", "com.sun.", "net.fabricmc.", "org.quiltmc.", "net.neoforged.", "net.minecraftforge.", "cpw.mods.", "org.spongepowered.", "com.llamalad7.mixinextras.", "org.lwjgl.", "it.unimi.", "com.google.", "io.netty.", "org.apache.", "org.slf4j.", "kotlin.", "org.joml.",
];

/// Préfixes des méthodes ajoutées par un mixin : `handler$abc000$modid$nom`.
const MIXINS: [&str; 9] = ["handler", "redirect", "wrapOperation", "wrapMethod", "modify", "modifyExpressionValue", "modifyReturnValue", "localvar", "constant"];

/// Le mod d'une ligne de pile `at knot//com.exemple.Classe.methode(…)`.
fn mod_de_la_ligne(ligne: &str) -> Option<String> {
    let t = ligne.trim().strip_prefix("at ")?;
    let t = t.rsplit_once("//").map_or(t, |(_, r)| r);
    let t = t.split('(').next()?;
    let (classe, methode) = t.rsplit_once('.')?;
    let parts: Vec<&str> = methode.split('$').collect();
    if parts.len() >= 4 && MIXINS.contains(&parts[0]) && !parts[2].is_empty() {
        return Some(parts[2].to_string());
    }
    if PAQUETS_DU_JEU.iter().any(|p| classe.starts_with(p)) {
        return None;
    }
    let morceaux: Vec<&str> = classe.split('.').collect();
    let n = morceaux
        .iter()
        .position(|m| m.chars().next().is_some_and(char::is_uppercase) || matches!(*m, "client" | "mixin" | "mixins" | "common" | "impl" | "api"))
        .unwrap_or(morceaux.len())
        .clamp(1, 3);
    Some(morceaux[..n].join("."))
}

/// Le mod par lequel passe la dernière cause (`Caused by:`) du plantage.
fn mod_en_cause(lignes: &[&str]) -> Option<String> {
    let debut = lignes.iter().position(|l| contient(l, &["Reported exception thrown", "---- Minecraft Crash Report ----", "Exception in thread \"main\""]))?;
    let fin = lignes[debut..].iter().skip(1).position(|l| l.contains("---- Minecraft Crash Report ----")).map_or(lignes.len(), |i| debut + 1 + i);
    let zone = &lignes[debut..fin.min(debut + 200)];
    let cause = zone.iter().rposition(|l| l.trim_start().starts_with("Caused by:")).unwrap_or(0);
    let pile = |l: &&&str| l.trim_start().starts_with("at ") || l.trim_start().starts_with("...");
    zone[cause + 1..].iter().skip_while(|l| !pile(l)).take_while(|l| pile(l)).take(25).find_map(|l| mod_de_la_ligne(l))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causes() {
        assert_eq!(cause("[main/ERROR]: Incompatible mods found!\n - Mod 'Sodium' requires any version of fabric-api").0, "incompatible");
        assert_eq!(cause("Incompatible mods found!\n - Replace 'x' with a version compatible with 1.21 of 'minecraft'").0, "version");
        assert_eq!(cause("Caused by: com.mojang.blaze3d.GpuDeviceLossException: VK_ERROR_DEVICE_LOST").0, "gpu");
        assert_eq!(cause("java.lang.OutOfMemoryError: Java heap space").0, "memory");
        let gpu_booster = "[Render thread/FATAL]: Reported exception thrown!\nnet.minecraft.class_148: Rendering\n\tat knot//net.minecraft.class_898.a(class_898.java:1)\nCaused by: java.lang.ArrayIndexOutOfBoundsException: Index 36\n\tat knot//com.mr_toad.gpu_booster.client.rendering.RenderTypesCache.get(RenderTypesCache.java:44)";
        assert_eq!(cause(gpu_booster), ("mod", Some("com.mr_toad.gpu_booster".to_string())));
        assert_eq!(cause("[12:00] Setting user: Misty").0, "other");
        assert_eq!(nom_cause("gpu"), "Graphics driver");
        assert_eq!(nom_tri("fixed"), Some("Fixed"));
    }
}
