#!/usr/bin/env bash
# Installa Rusttop per l'utente corrente (niente sudo):
# programma in ~/.local/bin, lanciatore e icona in ~/.local/share.
# Con --scorciatoia assegna anche Win+T (solo GNOME).
set -euo pipefail
cd "$(dirname "$0")"

ID=io.github.andreae75.Rusttop
DATI="${XDG_DATA_HOME:-$HOME/.local/share}"

cargo install --path . --locked --root "$HOME/.local"
install -Dm644 "data/$ID.desktop" "$DATI/applications/$ID.desktop"
install -Dm644 "data/icons/$ID.svg" "$DATI/icons/hicolor/scalable/apps/$ID.svg"
update-desktop-database "$DATI/applications" 2>/dev/null || true
gtk-update-icon-cache -f -t "$DATI/icons/hicolor" 2>/dev/null || true
echo "Rusttop installato in $HOME/.local/bin/rusttop"

if [[ "${1:-}" == "--scorciatoia" ]]; then
    schema=org.gnome.settings-daemon.plugins.media-keys
    percorso=/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/rusttop/
    elenco=$(gsettings get "$schema" custom-keybindings)
    if [[ "$elenco" != *"'$percorso'"* ]]; then
        # Si aggiunge alle scorciatoie che ci sono già, senza toccarle.
        if [[ "$elenco" == "@as []" || "$elenco" == "[]" ]]; then
            elenco="['$percorso']"
        else
            elenco="${elenco%]}, '$percorso']"
        fi
        gsettings set "$schema" custom-keybindings "$elenco"
    fi
    voce="$schema.custom-keybinding:$percorso"
    gsettings set "$voce" name "Rusttop"
    gsettings set "$voce" command "$HOME/.local/bin/rusttop"
    gsettings set "$voce" binding "<Super>t"
    echo "Win+T apre Rusttop."
fi
