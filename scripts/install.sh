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
  all|suite) apps=(lessorg northline trainer grid-synth) ;;
  lessorg|northline|trainer|grid-synth) apps=("$choice") ;;
  website-builder) apps=(northline) ;;
  *)
    echo "unknown app $choice" >&2
    exit 2
    ;;
esac

mkdir -p "$prefix/bin" "$prefix/share/applications"
for name in "${apps[@]}"; do
  bin="$root/target/debug/${name}-desktop"
  if [[ ! -x "$bin" ]]; then
    bin="$root/target/release/${name}-desktop"
  fi
  if [[ ! -x "$bin" ]]; then
    echo "build the app first: (cd $name && npm run build && cargo build -p ${name}-desktop)" >&2
    exit 1
  fi
  dist="$root/$name/dist"
  if [[ ! -f "$dist/index.html" ]]; then
    echo "build the interface first: (cd $name && npm run build)" >&2
    exit 1
  fi
  cat > "$prefix/bin/$name" <<EOF
#!/usr/bin/env bash
cd "$root/$name"
export SUITE_DIST="$dist"
exec "$bin" "\$@"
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
