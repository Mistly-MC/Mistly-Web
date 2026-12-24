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
# Installe Mistly Launcher sous Windows en une commande (PowerShell) :
#   irm {{SITE}}/install.ps1 | iex
#
# Télécharge l'installateur de la dernière version ({{TAG}}) et le lance : il installe Mistly
# dans %LOCALAPPDATA%\Programs\Misty, sans droits d'administrateur, ou met à jour l'installation.

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'   # Invoke-WebRequest est très lent avec la barre de progression
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

if ($env:OS -ne 'Windows_NT') {
    Write-Host 'Mistly: this script is for Windows. On Linux, run: curl -fsSL {{SITE}}/install.sh | sh' -ForegroundColor Red
    return
}

$installateur = Join-Path $env:TEMP '{{ARCHIVE}}'
# le nuage de Mistly, clair en haut et bleu en bas
$nuage = @(
    '            @@@@@%%##*'
    '          @@@@@@%%%##**+@%%%#'
    '         %@@@@%%%%##**++@@%%##*+'
    '      @@@%%%%%%%###**++@@%%%##*+='
    '    @@@@@%%%%####***++=%%%###*++=-'
    '   %@@@%%%####****++==-####**++=-%%#*'
    '  #%%%%%###***++++==--:#***++==-:%#**+'
    '  ######***+++====--::**+++==--:##**+=-'
    '  ******+++===----::::====---::***+==-:'
    '  =++++===--::::::::::---:::::+++==-:::'
    '   ------::::::::::::::::::::===--:::::'
)
Write-Host ''
for ($i = 0; $i -lt $nuage.Count; $i++) {
    $couleur = if ($i -lt 5) { 'White' } elseif ($i -lt 9) { 'Cyan' } else { 'DarkCyan' }
    Write-Host ('  ' + $nuage[$i]) -ForegroundColor $couleur
    Start-Sleep -Milliseconds 25
}
Write-Host ''
Write-Host '  Mistly Setup {{TAG}}' -ForegroundColor White
Write-Host '  The Minecraft launcher, light as the mist.' -ForegroundColor DarkGray
Write-Host ''
try {
    Invoke-WebRequest -UseBasicParsing -Uri '{{URL}}' -OutFile $installateur
} catch {
    Write-Host "Mistly: download failed ($($_.Exception.Message))." -ForegroundColor Red
    return
}
Write-Host '  Starting the installer...' -ForegroundColor Green
Start-Process -FilePath $installateur
