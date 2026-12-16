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
printf '%s' "$MOCK_OUTPUT"
exit "${MOCK_STATUS:-1}"
MOCK
chmod +x qmllint6
export MOCK_OUTPUT='Warning: 3:1: Failed to import org.kde.plasma.core. Are your import paths set up properly? [import]'
"$check" >output
grep -qxF build/org.tailgauge.plasmoid/contents/config/config.qml inputs
MOCK_STATUS=255 "$check" >output
if MOCK_STATUS=137 "$check" >output 2>&1; then exit 1; fi
for code in 0 1 255; do
  MOCK_STATUS=$code "$check" >output
  MOCK_OUTPUT="$MOCK_OUTPUT"$'\nWarning: main.qml:3:1: Unqualified access [unqualified]\n          warning: root.panel.bar.warning\nText { text: "permission denied, unknown option [syntax]" }' MOCK_STATUS=$code "$check" >output
  for module in qs.Comons org.kde.plasma.configuraton Quickshell.Ioo unrelated.module QtQuick.Shapes; do
    if MOCK_OUTPUT="$MOCK_OUTPUT"$'\n'"Warning: Failed to import $module. [import]" MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  done
  for diagnostic in '[syntax]' 'main.qml: Permission denied' 'main.qml:3:1: Unexpected token [syntax]' \
      'qmllint: Unknown option test' 'Error: invalid configuration' 'Warning: bad QML [syntax]' 'Warning: main.qml:: Failed to open file main.qml [import]'; do
    if MOCK_OUTPUT="$MOCK_OUTPUT"$'\n'"$diagnostic" MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
    grep -qF "$diagnostic" output
  done
done
for code in 1 255; do
  if MOCK_OUTPUT="$MOCK_OUTPUT"$'\nWarning: unqualified access' MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  for diagnostic in '' 'Warning: unqualified access' 'Warning: Failed to import unrelated.module [import]'; do
    if MOCK_OUTPUT="$diagnostic" MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  done
done
rm inputs
ln -s missing build/arzaroth.tailgauge/Missing.qml
if "$check" >output 2>&1; then exit 1; fi
grep -qF 'Cannot read QML file' output
test ! -e inputs
rm build/arzaroth.tailgauge/Missing.qml
rm build/org.tailgauge.plasmoid/contents/ui/Main.qml
if "$check" >output 2>&1; then exit 1; fi
