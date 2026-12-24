#!/bin/sh
#  ███╗   ███╗██╗███████╗████████╗██╗     ██╗   ██╗
#  ████╗ ████║██║██╔════╝╚══██╔══╝██║     ╚██╗ ██╔╝
#  ██╔████╔██║██║███████╗   ██║   ██║      ╚████╔╝
#  ██║╚██╔╝██║██║╚════██║   ██║   ██║       ╚██╔╝
#  ██║ ╚═╝ ██║██║███████║   ██║   ███████╗   ██║
#  ╚═╝     ╚═╝╚═╝╚══════╝   ╚═╝   ╚══════╝   ╚═╝
#
#  Mistly Launcher · https://mistly.cc
#  Code : https://github.com/Mistly-MC/Mistly-Web
#  Discord : https://discord.mistly.cc
#  Contact : hi@mistly.cc
#  Misty License 1.0 : free to use, modify and share, not to sell (LICENSE.txt)
#
# Installe Mistly Launcher sous Linux en une commande :
#   curl -fsSL {{SITE}}/install.sh | sh
#
# Le site remplit la version ({{TAG}}) au moment de la demande. L'archive est vérifiée avec son
# empreinte SHA-256 (publiée avec la release), puis extraite dans MISTLY_DIR (par défaut
# ~/.local/share/Mistly-Launcher). Au premier démarrage, Mistly s'ajoute au menu des applications
# et se met ensuite à jour tout seul. Relancer la commande installe la dernière version.
set -eu

version='{{TAG}}'
archive='{{ARCHIVE}}'
url='{{URL}}'
dossier="${MISTLY_DIR:-${XDG_DATA_HOME:-$HOME/.local/share}/Mistly-Launcher}"

erreur() { printf '\033[31mMistly: %s\033[0m\n' "$1" >&2; exit 1; }

[ "$(uname -s)" = Darwin ] && erreur "on a Mac, download the app from {{SITE}}/#download"
[ "$(uname -s)" = Linux ] || erreur "this script is for Linux. On Windows, run in PowerShell: irm {{SITE}}/install.ps1 | iex"
case "$(uname -m)" in x86_64|amd64) ;; *) erreur "only x86_64 is supported for now ($(uname -m))." ;; esac
command -v tar >/dev/null 2>&1 || erreur "tar is required."
if command -v curl >/dev/null 2>&1; then
    telecharger() { curl -fL --progress-bar -o "$2" "$1"; }
    lire() { curl -fsSL "$1"; }
elif command -v wget >/dev/null 2>&1; then
    telecharger() { wget -q --show-progress -O "$2" "$1"; }
    lire() { wget -qO- "$1"; }
else
    erreur "curl or wget is required."
fi

temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT INT TERM

# le nuage de Mistly, clair en haut et bleu en bas (sans couleur si la sortie n'est pas un terminal)
nuage() {
    n=0
    while IFS= read -r ligne; do
        n=$((n + 1))
        if [ "$n" -le 5 ]; then c=97; elif [ "$n" -le 9 ]; then c=96; else c=36; fi
        if [ -t 1 ]; then printf '  \033[%sm%s\033[0m\n' "$c" "$ligne"; else printf '  %s\n' "$ligne"; fi
    done <<'NUAGE'
            @@@@@%%##*
          @@@@@@%%%##**+@%%%#
         %@@@@%%%%##**++@@%%##*+
      @@@%%%%%%%###**++@@%%%##*+=
    @@@@@%%%%####***++=%%%###*++=-
   %@@@%%%####****++==-####**++=-%%#*
  #%%%%%###***++++==--:#***++==-:%#**+
  ######***+++====--::**+++==--:##**+=-
  ******+++===----::::====---::***+==-:
  =++++===--::::::::::---:::::+++==-:::
   ------::::::::::::::::::::===--:::::
NUAGE
}
echo
nuage
printf '\n  Mistly Launcher %s\n  The Minecraft launcher, light as the mist.\n\n' "$version"
telecharger "$url" "$temp/$archive" || erreur "download failed."

# empreinte publiée avec la release : « <sha256>  <fichier> »
attendu="$(lire "$url.sha256" | cut -d' ' -f1)" || erreur "could not read the checksum."
if command -v sha256sum >/dev/null 2>&1; then
    obtenu="$(sha256sum "$temp/$archive" | cut -d' ' -f1)"
else
    obtenu="$(shasum -a 256 "$temp/$archive" | cut -d' ' -f1)"
fi
[ -n "$attendu" ] && [ "$attendu" = "$obtenu" ] || erreur "checksum mismatch, nothing was installed."

mkdir -p "$dossier"
tar --no-same-owner -xzf "$temp/$archive" -C "$dossier" || erreur "could not extract the archive."
exe="$dossier/Misty-$version/Misty"
[ -x "$exe" ] || erreur "Misty was not found in the archive."

printf '\033[32mInstalled in %s\033[0m\n' "$dossier/Misty-$version"
if [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
    # premier démarrage : entrée du menu des applications et lanceur fixe ($dossier/Misty)
    (cd "$dossier/Misty-$version" && nohup "$exe" >/dev/null 2>&1 &)
    echo "Starting Mistly Launcher. Next time, open it from your applications menu."
else
    echo "Run it with: $exe"
fi
