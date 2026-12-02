#!/usr/bin/env bash
#
# Install the hd2-macro hotkey editor (hd2-macro-gui): the binary goes to
# ~/.local/bin and a launcher entry to ~/.local/share/applications, so it shows
# up in the Omarchy app launcher as "HD2 Macro Hotkeys".
#
#   gui/install.sh               # install the prebuilt binary (builds if none for this CPU)
#   gui/install.sh --build       # rebuild from source, refresh gui/bin/, then install
#   gui/install.sh --uninstall   # remove the binary and launcher entry

set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ARCH="$(uname -m)"
PREBUILT="$HERE/bin/hd2-macro-gui-$ARCH"
DEST="$HOME/.local/bin/hd2-macro-gui"
ENTRY="${XDG_DATA_HOME:-$HOME/.local/share}/applications/hd2-macro-gui.desktop"

die() { printf '[XX] %s\n' "$*" >&2; exit 1; }
ok()  { printf '    [ok] %s\n' "$*"; }

build() {
  command -v cargo >/dev/null || die "cargo not found (pacman -S rust, or rustup) to build from source"
  (cd "$HERE" && cargo build --release --locked)
  mkdir -p "$HERE/bin"
  install -m 755 "$HERE/target/release/hd2-macro-gui" "$PREBUILT"
  ok "built $PREBUILT"
}

case "${1:-}" in
  --uninstall)
    rm -f "$DEST" "$ENTRY"
    command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$ENTRY")" 2>/dev/null || true
    ok "removed $DEST and the launcher entry"
    exit 0 ;;
  --build) build ;;
  "")      [[ -f $PREBUILT ]] || { printf '    no prebuilt binary for %s, building\n' "$ARCH"; build; } ;;
  *)       die "unknown option: $1  (try --build or --uninstall)" ;;
esac

mkdir -p "$(dirname "$DEST")" "$(dirname "$ENTRY")"
install -m 755 "$PREBUILT" "$DEST"
ok "installed $DEST"

cat > "$ENTRY" <<DESKTOP
[Desktop Entry]
Type=Application
Name=HD2 Macro Hotkeys
Comment=Choose what keys 0-9 do in hd2-macro
Exec=$DEST
Icon=input-gaming
Terminal=false
Categories=Utility;
Keywords=helldivers;macro;stratagem;xbox;hotkeys;
StartupWMClass=hd2-macro-gui
DESKTOP
ok "launcher entry $ENTRY"
command -v update-desktop-database >/dev/null && update-desktop-database "$(dirname "$ENTRY")" 2>/dev/null || true

case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) printf '    [--] ~/.local/bin is not on PATH; the launcher entry still works\n' ;;
esac
