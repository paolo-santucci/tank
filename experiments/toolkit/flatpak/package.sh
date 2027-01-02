#!/bin/bash
# Puts the three release binaries into one Flatpak bundle.
#
# Usage: package.sh DIRECTORY_WITH_BINARIES OUTPUT.flatpak
# The binaries must have been built in org.gnome.Sdk//51, so that they match the libraries of the runtime.
set -euo pipefail
binaries=$(realpath "$1")
output=$(realpath -m "$2")
here=$(dirname "$(realpath "$0")")
id=io.github.paolo_santucci.TankTrial
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

flatpak build-init "$work/app" "$id" org.gnome.Sdk//51 org.gnome.Platform//51
install -Dm755 -t "$work/app/files/bin" "$binaries"/{craft,cosmic,adwaita}-trial "$here/trial-bench"
for entry in "Craft:craft-ui:craft" "Cosmic:libcosmic:cosmic" "Adwaita:libadwaita:adwaita"; do
  IFS=: read -r suffix name binary <<<"$entry"
  install -d "$work/app/files/share/applications"
  cat >"$work/app/files/share/applications/$id.$suffix.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Tank: $name
Comment=M0 toolkit trial
Exec=$binary-trial
Categories=Graphics;Photography;
StartupWMClass=$id.$suffix
DESKTOP
done

# No network and no access to files: a picture is opened with --filesystem=FILE:ro.
flatpak build-finish "$work/app" --command=adwaita-trial \
  --socket=wayland --socket=fallback-x11 --share=ipc --device=dri
flatpak build-export "$work/repo" "$work/app"
flatpak build-bundle --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo "$work/repo" "$output" "$id"
