#!/bin/sh
set -e
cd "$(dirname "$(readlink -f "$0")")/.."
cargo build --release
install -D -m755 target/release/kydeshell build/config/includes.chroot/usr/local/bin/kydeshell
install -D -m644 assets/wallpaper.png build/config/includes.chroot/usr/share/kydeos/wallpaper.png
install -D -m644 assets/wallpaper-dark.png build/config/includes.chroot/usr/share/kydeos/wallpaper-dark.png
cd build
sudo lb clean
sudo lb config
sudo lb build 2>&1 | tee /tmp/lb.log
