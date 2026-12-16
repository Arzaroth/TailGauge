#!/usr/bin/env bash
set -euo pipefail

check="$PWD/.repo/check-qml"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
export PATH="$tmp:$PATH"
mkdir -p build/org.tailgauge.plasmoid/contents/{ui,config} build/arzaroth.tailgauge
touch build/org.tailgauge.plasmoid/contents/{ui/Main,config/config}.qml build/arzaroth.tailgauge/Widget.qml
cat >qmllint6 <<'MOCK'
#!/usr/bin/env bash
if [[ $1 == --version ]]; then echo "qmllint 6.8.1"; exit 0; fi
printf '%s\n' "$@" >inputs
echo 'Warning: 3:1: Failed to import org.kde.plasma.core. Are your import paths set up properly? [import]'
if [[ -f mixed ]]; then echo 'Error: invalid configuration'; fi
exit "${MOCK_STATUS:-1}"
MOCK
chmod +x qmllint6
"$check" >output
grep -qxF build/org.tailgauge.plasmoid/contents/config/config.qml inputs
MOCK_STATUS=255 "$check" >output
if MOCK_STATUS=137 "$check" >output 2>&1; then exit 1; fi
touch mixed
for code in 0 1 255; do
  if MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  grep -qF 'Error: invalid configuration' output
done
rm mixed build/org.tailgauge.plasmoid/contents/ui/Main.qml
if "$check" >output 2>&1; then exit 1; fi
