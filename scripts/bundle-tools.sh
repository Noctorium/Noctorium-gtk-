#!/bin/sh
# Puts mpv and yt-dlp in <folder>/tools/bin, which the app hands to the engine, so nobody installs either by hand.
#
#   scripts/bundle-tools.sh <folder>
#
# Run on the oldest Linux the app supports (Ubuntu 24.04), with mpv and patchelf installed from it:
#   sudo apt-get install -y mpv patchelf
#
# mpv: the distribution's own build, with every library it needs copied beside it in mpv-libs/ and found from
# there. The libraries every Linux desktop already has, and has to match its own copies of, are left out: the C
# library, the C++ runtime, the graphics drivers, ALSA and PipeWire.
#
# yt-dlp: its own self-contained Linux build, checked against the release's checksums. The engine fetches newer
# ones as YouTube changes, and those take over from this one.
set -eu

folder=${1:?usage: bundle-tools.sh <folder>}
bin="$folder/tools/bin"
rm -rf "$folder/tools"
mkdir -p "$bin/mpv-libs"

mpv=$(command -v mpv) || { echo "mpv is not installed: sudo apt-get install -y mpv patchelf" >&2; exit 1; }
cp -L "$mpv" "$bin/mpv"

# The system's own, by soname.
skip='^(ld-linux.*|libc|libm|libdl|libpthread|librt|libresolv|libutil|libanl|libnsl|libmvec|libstdc\+\+|libgcc_s|libGL.*|libEGL|libGLX.*|libGLdispatch|libOpenGL|libgbm|libdrm.*|libvulkan|libasound|libpipewire-.*)\.so'
ldd "$bin/mpv" | awk '/=> \// { print $1, $3 }' | while read -r name path; do
  if ! echo "$name" | grep -Eq "$skip"; then
    cp -L "$path" "$bin/mpv-libs/$name"
  fi
done
# Found beside each other, never in the system: a library's own search path (libpulse's names a system folder)
# would otherwise send it looking for a version this Linux may not have.
patchelf --force-rpath --set-rpath '$ORIGIN/mpv-libs' "$bin/mpv"
for library in "$bin"/mpv-libs/*; do patchelf --force-rpath --set-rpath '$ORIGIN' "$library"; done

# Every library resolves, and mpv starts.
if ldd "$bin/mpv" | grep -q 'not found'; then ldd "$bin/mpv" | grep 'not found' >&2; exit 1; fi
"$bin/mpv" --version | head -1

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
base=https://github.com/yt-dlp/yt-dlp/releases/latest/download
curl -fsSL --retry 5 -o "$work/yt-dlp_linux" "$base/yt-dlp_linux"
curl -fsSL --retry 5 -o "$work/SHA2-256SUMS" "$base/SHA2-256SUMS"
(cd "$work" && grep ' yt-dlp_linux$' SHA2-256SUMS | sha256sum -c -)
install -m 755 "$work/yt-dlp_linux" "$bin/yt-dlp"
echo "yt-dlp $("$bin/yt-dlp" --version)"
du -sh "$folder/tools"
