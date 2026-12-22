#!/bin/sh
# Builds Hardcut and puts it in the app menu. Run it again after changing the code.
set -e
cd "$(dirname "$0")"
cargo build --release -j 8
S="${XDG_DATA_HOME:-$HOME/.local/share}"; B="$HOME/.local/bin/hardcut"
install -Dm755 target/release/hardcut "$B.new" && mv "$B.new" "$B"
install -Dm644 packaging/hardcut.svg "$S/icons/hicolor/scalable/apps/hardcut.svg"
install -Dm644 packaging/hardcut.xml "$S/mime/packages/hardcut.xml"
mkdir -p "$S/applications"; sed "s|@BIN@|$B|" packaging/hardcut.desktop > "$S/applications/hardcut.desktop"
D="$(xdg-user-dir DESKTOP 2>/dev/null || true)"
if [ -d "$D" ] && [ "$D" != "$HOME" ]; then install -m755 "$S/applications/hardcut.desktop" "$D/hardcut.desktop"; fi
update-mime-database "$S/mime"; update-desktop-database "$S/applications"
if command -v kbuildsycoca6 >/dev/null; then kbuildsycoca6 >/dev/null 2>&1 || true; fi
echo "Hardcut is installed. Open it from the app menu."
