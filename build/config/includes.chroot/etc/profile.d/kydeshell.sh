if [ "$(tty)" = /dev/tty1 ]; then
    mkdir -p "$HOME/.cache/fontconfig"
    tar -xf /usr/lib/kydeos/fontcache.tar -C "$HOME/.cache/fontconfig"
    KYDESHELL_BACKEND=drm RUST_LOG=info kydeshell >/tmp/kydeshell.log 2>&1
fi
