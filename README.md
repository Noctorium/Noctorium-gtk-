# Noctorium GTK

A front-end of Noctorium: the whole player, every service and setting, in a GTK 4 window. It is not installed on its own: Noctorium downloads it from **Settings › Front end**, for the same version as itself, and opens it from there.

## How it works

1. **Noctorium is the engine.** It plays the music and keeps the sign-ins, the library and the queue. When it opens this front-end it serves the player's page on this computer only, behind a key, and passes the address in `NOCTORIUM_ADDRESS`.
2. **This window shows that page.** Started any other way, it says to open it from Noctorium's Settings › Front end; an address that is not on this computer is refused.
3. **Noctorium waits in the tray** while this is open, and its window comes back when this closes.

## What it needs

- **GTK 4 and WebKitGTK 6.0**: `libgtk-4-1 libwebkitgtk-6.0-4` on Debian and Ubuntu, `gtk4 webkitgtk6.0` on
  Fedora, `gtk4 webkitgtk-6.0` on Arch.
- **GStreamer's good, bad and libav plugins**, for the music the page plays.
- **Noctorium**, which opens it.

## Building

```bash
sudo apt install libgtk-4-dev libwebkitgtk-6.0-dev     # Debian 13, Ubuntu 24.04 and later
cargo build --release
NOCTORIUM_ADDRESS=http://127.0.0.1:7320/?key=… target/release/noctorium-gtk   # against a running Noctorium
cargo test
```

From Windows or a Mac, Docker builds it and runs its tests on Debian:

```bash
docker build -f Dockerfile.build -t noctorium-gtk-build .
docker run --rm -v "$PWD:/src" noctorium-gtk-build
```

Noctorium's release has it as `noctorium-frontend-gtk-linux-x64.zip`, with a `frontend.json` naming the program.

## License

GPL-3.0, as the rest of Noctorium.
