#!/bin/sh
# Build target/android-artifacts/release/apk/tessera.apk in Docker.
# Extra arguments go to `cargo quad-apk build --release`, e.g. --nosign.
#
# The debug signing key is kept in $TESSERA_ANDROID_KEYS (default
# ~/.config/tessera-android), so each build installs over the last one on a
# phone. That's the same folder whether or not the script runs under sudo: under
# sudo, ~ means the home of the user who ran sudo, not root's. Files the
# container writes go back to the repo folder's owner.
set -eu
cd "$(dirname "$0")/.."

# The repo folder's owner as uid:gid. `ls -n` prints numeric ids on every POSIX
# system, unlike GNU's `stat -c`, which BSD and macOS don't have.
owner=$(ls -nd . | awk '{print $3 ":" $4}')

# Who ran the script, and their home. Under sudo that's $SUDO_USER, not root.
if [ "$(id -u)" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != root ]; then
    case "$SUDO_USER" in
        -* | *[!A-Za-z0-9._-]*)
            echo "build-apk.sh: unexpected SUDO_USER '$SUDO_USER'" >&2
            exit 1
            ;;
    esac
    # Safe to expand: the name is only letters, digits, dots, dashes and underscores.
    home=$(eval "echo ~$SUDO_USER")
    config="$home/.config"
    me="${SUDO_UID:-$(id -u "$SUDO_USER")}:${SUDO_GID:-$(id -g "$SUDO_USER")}"
else
    home="$HOME"
    config="${XDG_CONFIG_HOME:-$home/.config}"
    me="$(id -u):$(id -g)"
fi
keys="${TESSERA_ANDROID_KEYS:-$config/tessera-android}"

# Make the key folder (and ~/.config if it's missing) as that user's, not root's.
for dir in "$config" "$keys"; do
    if [ ! -d "$dir" ]; then
        mkdir -p "$dir"
        chown "$me" "$dir"
    fi
done

docker build -t tessera-apk android
docker run --rm \
    -v "$PWD":/root/src -v "$keys":/root/.android -w /root/src \
    -e OWNER="$owner" -e KEY_OWNER="$me" \
    tessera-apk \
    sh -c 'cargo quad-apk build --release "$@"; s=$?
           chown -R "$OWNER" target; chown -R "$KEY_OWNER" /root/.android; exit $s' \
    sh "$@"
