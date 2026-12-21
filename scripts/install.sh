#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
prefix="${SUITE_PREFIX:-$HOME/.local}"
choice="${1:-}"

if [[ -z "$choice" ]]; then
  echo "usage: scripts/install.sh grid-synth|lessorg|northline|trainer|all" >&2
  exit 2
fi

apps=()
case "$choice" in
  all|suite) apps=(lessorg website-builder trainer grid-synth) ;;
  northline|website-builder) apps=(website-builder) ;;
  lessorg|trainer|grid-synth) apps=("$choice") ;;
  *)
    echo "unknown app $choice" >&2
    exit 2
    ;;
esac

bin="$root/target/debug/suite-desktop"
if [[ ! -x "$bin" ]]; then
  bin="$root/target/release/suite-desktop"
fi
if [[ ! -x "$bin" ]]; then
  echo "build the desktop app first: cargo build -p suite-desktop" >&2
  exit 1
fi

mkdir -p "$prefix/bin" "$prefix/share/applications"
for id in "${apps[@]}"; do
  name="$id"
  if [[ "$id" == "website-builder" ]]; then
    name="northline"
  fi
  cat > "$prefix/bin/$name" <<EOF
#!/usr/bin/env bash
cd "$root"
exec "$bin" --app "$id" "\$@"
EOF
  chmod +x "$prefix/bin/$name"
  cat > "$prefix/share/applications/$name.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=$name
Exec=$prefix/bin/$name
Terminal=false
EOF
  echo "installed $name"
done
