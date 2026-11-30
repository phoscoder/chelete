#!/usr/bin/env sh
# Install Chelete for the current user so COSMIC (or any freedesktop
# desktop) shows it in the app library and dock with its icon.
#
#   scripts/install-desktop.sh            build, then install
#   scripts/install-desktop.sh --uninstall
#
# The window's Wayland app_id is "chelete", which matches chelete.desktop,
# so the running window picks up the same icon.
set -eu

root=$(cd "$(dirname "$0")/.." && pwd)
data=${XDG_DATA_HOME:-$HOME/.local/share}
bin=$HOME/.local/bin
sizes="16 24 32 48 64 128 256 512"

refresh() {
    gtk-update-icon-cache -q -t "$data/icons/hicolor" 2>/dev/null || true
    update-desktop-database -q "$data/applications" 2>/dev/null || true
}

if [ "${1:-}" = "--uninstall" ]; then
    rm -f "$bin/chelete" "$data/applications/chelete.desktop"
    for n in $sizes; do rm -f "$data/icons/hicolor/${n}x${n}/apps/chelete.png"; done
    refresh
    echo "Removed Chelete."
    exit 0
fi

cargo build --release --manifest-path "$root/Cargo.toml" --bin chelete
install -Dm755 "$root/target/release/chelete" "$bin/chelete"

for n in $sizes; do
    install -Dm644 "$root/assets/icons/hicolor/${n}x${n}/apps/chelete.png" \
        "$data/icons/hicolor/${n}x${n}/apps/chelete.png"
done

# Point Exec at the installed binary: ~/.local/bin is not always on the
# PATH the desktop session launches apps with.
mkdir -p "$data/applications"
sed "s|^Exec=.*|Exec=$bin/chelete|" "$root/assets/chelete.desktop" > "$data/applications/chelete.desktop"

refresh
echo "Installed Chelete: $bin/chelete"
echo "It is in the app library now; drag it to the dock to pin it."
