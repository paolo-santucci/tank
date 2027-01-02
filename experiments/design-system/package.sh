#!/bin/bash
# Puts the release binary into a Flatpak bundle with one launcher per proposal.
#
# Usage: package.sh DIRECTORY_WITH_THE_BINARY OUTPUT.flatpak
# The binary must have been built in org.gnome.Sdk//51, so that it matches the libraries of the runtime.
set -euo pipefail
binaries=$(realpath "$1")
output=$(realpath -m "$2")
id=io.github.paolo_santucci.TankTrial.Design
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

flatpak build-init "$work/app" "$id" org.gnome.Sdk//51 org.gnome.Platform//51
install -Dm755 -t "$work/app/files/bin" "$binaries/design-system-trial"
install -d "$work/app/files/share/applications"
for entry in "A:dark:dark panels, mid surround" "B:dark-surround:dark panels, dark surround" "C:mid:earlier greys of UI-2"; do
  IFS=: read -r letter style words <<<"$entry"
  cat >"$work/app/files/share/applications/$id.$letter.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Tank design $letter
Comment=$words
Exec=env TRIAL_STYLE=$style design-system-trial
Categories=Graphics;Photography;
DESKTOP
done

# No network and no access to files: a picture is opened with --filesystem=FILE:ro.
flatpak build-finish "$work/app" --command=design-system-trial \
  --socket=wayland --socket=fallback-x11 --share=ipc --device=dri
flatpak build-export "$work/repo" "$work/app"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$work/repo" "$output" "$id"
