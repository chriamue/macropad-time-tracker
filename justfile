build:
    cargo build --workspace

test:
    cargo test --workspace

plugin_dir := "target/streamdeck/io.github.chriamue.macropad-time-tracker.sdPlugin"

bundle features="":
    cargo build --locked --release --target-dir target --package macropad-stream-deck-plugin --features '{{features}}'
    mkdir -p "{{plugin_dir}}/bin"
    cp -R crates/stream-deck-plugin/bundle/. "{{plugin_dir}}"
    cp target/release/macropad-stream-deck-plugin "{{plugin_dir}}/bin/"
    "{{plugin_dir}}/bin/macropad-stream-deck-plugin" --print-manifest > "{{plugin_dir}}/manifest.json"

[private]
require-macos:
    #!/bin/sh
    if [ "$(uname -s)" != "Darwin" ]; then
        printf '%s\n' 'Stream Deck plugin installation is only supported on macOS.' >&2
        exit 1
    fi

install features="toggl": require-macos (bundle features)
    #!/bin/sh
    set -eu
    bundle_path="$PWD/{{plugin_dir}}"
    plugins_dir="$HOME/Library/Application Support/com.elgato.StreamDeck/Plugins"
    destination="$plugins_dir/${bundle_path##*/}"

    if [ -L "$destination" ]; then
        if [ "$(readlink "$destination")" != "$bundle_path" ]; then
            printf 'A link to a different bundle already exists at %s\n' "$destination" >&2
            exit 1
        fi
        unlink "$destination"
    fi

    mkdir -p "$destination"
    cp -R "$bundle_path/." "$destination/"
    printf 'Plugin copied to %s\n' "$destination"
    printf '%s\n' 'Quit and reopen Stream Deck to load the updated plugin.'
