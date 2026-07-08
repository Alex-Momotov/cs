set script-interpreter := ["bash", "-eo", "pipefail"]

run *ARGS:
    cargo run -- {{ARGS}}

test:
    cargo test

# ── release ───────────────────────────────────────────────────────────────────
# Everything below builds and ships entirely on this machine — no CI runner. macOS
# arm64 builds natively; macOS x86_64 cross-compiles with the system clang; both
# Linux arches cross-compile with zig (`cargo zigbuild`), which bundles its own
# glibc sysroots. Pure Rust, no C dependencies, so no toolchain overrides needed.
# Requires: brew install zig; cargo install cargo-zigbuild; rustup target add
# x86_64-apple-darwin x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu.

[script]
bump:
    if ! git diff --exit-code --quiet || ! git diff --cached --exit-code --quiet; then
        echo "error: uncommitted changes present — commit or stash before bumping"
        exit 1
    fi

    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
    echo "Current version: $version"
    read -p "New version (Enter to keep current): " v
    if [ -n "$v" ]; then
        gsed -i "s/^version = \".*\"/version = \"$v\"/" Cargo.toml
        cargo build --quiet
        echo "Version updated to $v"
    else
        echo "Keeping current version: $version"
        v=$version
    fi

    branch=$(git rev-parse --abbrev-ref HEAD)
    git add Cargo.toml Cargo.lock
    git commit -m "bump version to ${v}"
    git push origin ${branch}

[script]
dist-mac-arm64:
    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
    mkdir -p dist
    cargo build --release --target aarch64-apple-darwin
    cp target/aarch64-apple-darwin/release/cs dist/cs-darwin-arm64

    echo ""
    echo "── mac arm64 artifact (v${version}) ───────────────"
    echo "  dist/cs-darwin-arm64"
    echo "  SHA256: $(shasum -a 256 dist/cs-darwin-arm64 | cut -d' ' -f1)"
    echo "──────────────────────────────────────────────────"

[script]
dist-mac-x86:
    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
    mkdir -p dist
    cargo build --release --target x86_64-apple-darwin
    cp target/x86_64-apple-darwin/release/cs dist/cs-darwin-x86_64

    echo ""
    echo "── mac x86_64 artifact (v${version}) ──────────────"
    echo "  dist/cs-darwin-x86_64"
    echo "  SHA256: $(shasum -a 256 dist/cs-darwin-x86_64 | cut -d' ' -f1)"
    echo "──────────────────────────────────────────────────"

[script]
dist-linux-x86:
    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
    mkdir -p dist
    cargo zigbuild --release --target x86_64-unknown-linux-gnu
    cp target/x86_64-unknown-linux-gnu/release/cs dist/cs-linux-x86_64

    echo ""
    echo "── linux x86_64 artifact (v${version}) ────────────"
    echo "  dist/cs-linux-x86_64"
    echo "  SHA256: $(shasum -a 256 dist/cs-linux-x86_64 | cut -d' ' -f1)"
    echo "──────────────────────────────────────────────────"

[script]
dist-linux-arm64:
    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
    mkdir -p dist
    cargo zigbuild --release --target aarch64-unknown-linux-gnu
    cp target/aarch64-unknown-linux-gnu/release/cs dist/cs-linux-arm64

    echo ""
    echo "── linux arm64 artifact (v${version}) ─────────────"
    echo "  dist/cs-linux-arm64"
    echo "  SHA256: $(shasum -a 256 dist/cs-linux-arm64 | cut -d' ' -f1)"
    echo "──────────────────────────────────────────────────"

[script]
dist: bump
    just dist-mac-arm64
    just dist-mac-x86
    just dist-linux-x86
    just dist-linux-arm64

    echo ""
    echo "── all artifacts ─────────────────────────────────"
    ls dist/cs-* | while read f; do
        echo "  $f"
        echo "  SHA256: $(shasum -a 256 $f | cut -d' ' -f1)"
    done
    echo "──────────────────────────────────────────────────"

[script]
release:
    version=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)

    missing=0
    for f in dist/cs-darwin-arm64 dist/cs-darwin-x86_64 dist/cs-linux-x86_64 dist/cs-linux-arm64; do
        [ ! -f "$f" ] && echo "✗ missing $f — run 'just dist'" && missing=1
    done
    [ "$missing" -eq 1 ] && exit 1

    gh release create v${version} \
        dist/cs-darwin-arm64 dist/cs-darwin-x86_64 \
        dist/cs-linux-x86_64 dist/cs-linux-arm64 \
        --title "v${version}" --notes ""

    echo ""
    echo "── released ──────────────────────────────────────"
    echo "  v${version}"
    echo "──────────────────────────────────────────────────"
