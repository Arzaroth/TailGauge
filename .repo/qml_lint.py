import json
from pathlib import Path
import re
import subprocess
import sys


DESKTOP = {
    "org.kde.kirigami", "org.kde.plasma.components", "org.kde.plasma.configuration",
    "org.kde.plasma.core", "org.kde.plasma.extras", "org.kde.plasma.plasma5support",
    "org.kde.plasma.plasmoid", "qs.Commons", "qs.Ui", "Quickshell", "Quickshell.Io",
}
COMPANIONS = {
    "block-scope-var-declaration", "import", "incompatible-type", "inheritance-cycle",
    "missing-property", "required", "type-instantiated-recursively", "unqualified",
    "unresolved-type", "use-proper-function",
}


ACCESS_ERROR = re.compile(
    r"(?:Failed to|Cannot|Could not|Unable to) (?:open|read|load|access) |Permission denied|No such file or directory",
    re.I,
)


def check(lint, path):
    result = subprocess.run([lint, "--json", "-", path], capture_output=True, text=True)
    if result.stderr.strip() or result.returncode not in (0, 1, 255):
        raise SystemExit(f"{path}: qmllint exited {result.returncode}: {result.stderr.strip()}")
    report = json.loads(result.stdout)
    (entry,) = report["files"]
    if Path(entry["filename"]).resolve() != Path(path).resolve():
        raise ValueError("unexpected filename")
    desktop = False
    for warning in entry["warnings"]:
        message = warning["message"]
        category = warning.get("id")
        if warning["type"] not in {"info", "warning"} or category == "syntax":
            raise SystemExit(f"{path}: {message}")
        if ACCESS_ERROR.match(message):
            raise SystemExit(f"{path}: {message}")
        if match := re.match(r"Failed to import (\S+)", message):
            if match[1].removesuffix(".") not in DESKTOP:
                raise SystemExit(f"{path}: {message}")
            desktop = True
        elif result.returncode and warning["type"] == "warning" and category not in COMPANIONS:
            if category is not None or report["revision"] > 3:
                raise SystemExit(f"{path}: {message}")
    if result.returncode and not desktop:
        raise SystemExit(f"{path}: qmllint exited {result.returncode} without an expected missing desktop import")


for filename in sys.argv[2:]:
    try:
        check(sys.argv[1], filename)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        raise SystemExit(f"{filename}: invalid qmllint report: {error}") from None
