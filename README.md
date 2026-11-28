# Noctorium GTK

The whole Noctorium player in a GTK 4 window, for Linux, running on Noctorium's own Kotlin engine. Nothing is cut
down:

- every service: YouTube Music, SoundCloud, Bandcamp, Spotify, VK Music, Apple Music, Deezer and Tidal;
- your sign-ins, library, queue, autoplay and radio;
- lyrics, the equaliser and volume boost, downloads and Connect;
- your Noctorium account and Stats, every theme, and every setting.

It's the same engine as Noctorium on the desktop and the phone, and the same player as `noctorium web`. The window is
GTK's own, with a header bar, and it shows the player with WebKitGTK.

## How it works

1. **The engine starts.** The window runs the Noctorium CLI's engine as `noctorium web --shell`: the Kotlin engine
   that plays, searches, signs in and keeps your library. It listens on this computer only, behind a key, and tells
   the window where it is.
2. **The window opens the player.** It shows a loading screen, then the full player the engine serves.
3. **Links open in your browser,** not in the window.
4. **The engine stops with the window.** That happens whether you close it, press Ctrl+C or log out.
5. **A second launch** brings the first window forward.

Sign-ins and settings are the Noctorium CLI's own.

## What it needs

- **GTK 4 and WebKitGTK 6.0**: `libgtk-4-1 libwebkitgtk-6.0-4` on Debian and Ubuntu, `gtk4 webkitgtk6.0` on
  Fedora, `gtk4 webkitgtk-6.0` on Arch.
- **GStreamer's good, bad and libav plugins**, for the music the page plays.
- **The engine.** The window looks for it in this order:
  1. `NOCTORIUM_CLI`: a launcher named outright.
  2. An `engine/` folder beside the program, or under `/usr/lib/noctorium-gtk` (or `/app/lib/noctorium-gtk` in a
     Flatpak).
  3. A Noctorium CLI installed as `noctorium` on the PATH.

mpv and yt-dlp come with it, in a `tools/` folder beside `engine/`: the engine plays through that mpv, and uses
that yt-dlp until it has fetched a newer one. Nothing to install for either. Without the folder (a build of your
own), the engine looks for them on the computer as usual.

## Building

```bash
sudo apt install libgtk-4-dev libwebkitgtk-6.0-dev     # Debian 13, Ubuntu 24.04 and later
cargo build --release
NOCTORIUM_CLI=/path/to/noctorium target/release/noctorium-gtk
cargo test
```

From Windows or a Mac, Docker builds it and runs its tests on Debian:

```bash
docker build -f Dockerfile.build -t noctorium-gtk-build .
docker run --rm -v "$PWD:/src" noctorium-gtk-build
```

To bring mpv and yt-dlp along, on Ubuntu 24.04 or Debian 13 (it copies the system's mpv with its libraries):

```bash
sudo apt install mpv patchelf
sh scripts/bundle-tools.sh target/release      # makes target/release/tools
```

To install it by hand:

- `target/release/noctorium-gtk` goes in `/usr/bin`;
- `data/app.noctorium.gtk.desktop` goes in `/usr/share/applications`;
- `data/app.noctorium.gtk.png` goes in `/usr/share/icons/hicolor/512x512/apps`;
- `engine/` and `tools/` go in `/usr/lib/noctorium-gtk`.

## License

GPL-3.0, as the rest of Noctorium.
