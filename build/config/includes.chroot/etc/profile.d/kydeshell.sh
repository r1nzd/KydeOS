if [ "$(tty)" = /dev/tty1 ]; then
    KYDESHELL_BACKEND=drm RUST_LOG=info kydeshell >/tmp/kydeshell.log 2>&1
fi
