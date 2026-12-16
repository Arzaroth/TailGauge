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
echo 'Warning: desktop import not found [import]'
if [[ -f mixed ]]; then echo 'Error: invalid configuration'; fi
exit 1
MOCK
chmod +x qmllint6
"$check" >output
grep -qxF build/org.tailgauge.plasmoid/contents/config/config.qml inputs
touch mixed
if "$check" >output 2>&1; then exit 1; fi
grep -qF 'Error: invalid configuration' output
rm mixed build/org.tailgauge.plasmoid/contents/ui/Main.qml
if "$check" >output 2>&1; then exit 1; fi
