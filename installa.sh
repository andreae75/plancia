#!/usr/bin/env bash
# Installa la Plancia per Linux per l'utente corrente (niente sudo):
# programma in ~/.local/bin, lanciatore e icona in ~/.local/share.
set -euo pipefail
cd "$(dirname "$0")"

ID=io.github.andreae75.Plancia
DATI="${XDG_DATA_HOME:-$HOME/.local/share}"

cargo install --path gtk --root "$HOME/.local"
install -Dm644 "data/$ID.desktop" "$DATI/applications/$ID.desktop"
install -Dm644 data/plancia.svg "$DATI/icons/hicolor/scalable/apps/$ID.svg"
# Le icone dei programmi che su Linux non hanno ancora un'installazione propria.
for icona in data/icone/*.svg; do
    install -Dm644 "$icona" "$DATI/icons/hicolor/scalable/apps/$(basename "$icona")"
done
update-desktop-database "$DATI/applications" 2>/dev/null || true
gtk-update-icon-cache -f -t "$DATI/icons/hicolor" 2>/dev/null || true
echo "Plancia installata in $HOME/.local/bin/plancia"
