#!/usr/bin/env bash
set -euo pipefail

check="$PWD/.repo/check-qml"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cd "$tmp"
checker=$(dirname "$check")/qml_lint.py
for qt in qmllint6 /usr/lib/qt6/bin/qmllint qmllint; do
  if version=$("$qt" --version 2>/dev/null) && [[ $version == *" 6."* ]]; then
    printf '%s\n' 'import QtQuick' 'import org.kde.plasma.plasmoid' 'PlasmoidItem {} // [syntax]' >Comment.qml
    python3 "$checker" "$qt" Comment.qml
    printf '%s\n' 'import QtQuick' 'Item {' >Invalid.qml
    if python3 "$checker" "$qt" Invalid.qml >output 2>&1; then exit 1; fi
    break
  fi
done
export PATH="$tmp:$PATH"
mkdir -p build/org.tailgauge.plasmoid/contents/{ui,config} build/arzaroth.tailgauge
touch build/org.tailgauge.plasmoid/contents/{ui/Main,config/config}.qml build/arzaroth.tailgauge/Widget.qml
cat >qmllint6 <<'MOCK'
#!/usr/bin/env python3
import json
import os
from pathlib import Path
import sys

if sys.argv[1:] == ["--version"]:
    print("qmllint 6.4.2" if "LEGACY" in os.environ else "qmllint 6.12.1")
    sys.exit(0)
assert sys.argv[1:3] == ["--json", "-"] and len(sys.argv) == 4
path = Path(sys.argv[3])
with open("inputs", "a") as out:
    print(path, file=out)
case = os.getenv("CASE")
module = os.getenv("MODULE", "org.kde.plasma.core")
warnings = [{"id": "import", "type": "warning", "message": f"Failed to import {module}. Are your import paths set up properly?"}]
if case == "mixed" and path.name == "Widget.qml":
    warnings = []
warnings.append({"id": "incompatible-type", "line": 7, "column": 4, "type": "warning", "message": "Type is a list. You cannot access concat from here."})
revision = 6
if "LEGACY" in os.environ:
    if case == "legacy-unknown":
        warnings.append({"id": "unknown", "type": "warning", "message": "unexpected warning"})
    revision = 3
    for warning in warnings:
        del warning["id"]
if case in ("syntax", "unknown", "critical", "access"):
    warnings.append({"id": case, "type": "critical" if case == "critical" else "warning",
                     "message": "Failed to open file" if case == "access" else "invalid"})
if case == "config":
    print("qmllint: Failed to parse configuration", file=sys.stderr)
if case == "broken":
    print("{")
else:
    print(json.dumps({"revision": revision, "files": [{"filename": str(path.resolve()), "success": False, "warnings": warnings}]}))
sys.exit(int(os.getenv("MOCK_STATUS", "1")))
MOCK
chmod +x qmllint6
"$check" >output
grep -qxF build/org.tailgauge.plasmoid/contents/config/config.qml inputs
LEGACY=1 MOCK_STATUS=255 "$check" >output
if MOCK_STATUS=137 "$check" >output 2>&1; then exit 1; fi
for code in 0 1 255; do
  MOCK_STATUS=$code "$check" >output
  for module in qs.Comons org.kde.plasma.configuraton Quickshell.Ioo unrelated.module QtQuick.Shapes; do
    if MODULE=$module MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  done
  for diagnostic in syntax critical access config broken; do
    if CASE=$diagnostic MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  done
done
for code in 1 255; do
  for diagnostic in unknown mixed; do
    if CASE=$diagnostic MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  done
  grep -qF 'Widget.qml:7:4: Type is a list. You cannot access concat from here. [incompatible-type]' output
  if LEGACY=1 CASE=legacy-unknown MOCK_STATUS=$code "$check" >output 2>&1; then exit 1; fi
  grep -qF 'unexpected warning' output
done
rm inputs
ln -s missing build/arzaroth.tailgauge/Missing.qml
if "$check" >output 2>&1; then exit 1; fi
grep -qF 'Cannot read QML file' output
test ! -e inputs
rm build/arzaroth.tailgauge/Missing.qml
rm build/org.tailgauge.plasmoid/contents/ui/Main.qml
if "$check" >output 2>&1; then exit 1; fi
