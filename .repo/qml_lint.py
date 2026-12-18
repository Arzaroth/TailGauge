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
    "block-scope-var-declaration", "import", "inheritance-cycle",
    "type-instantiated-recursively", "unqualified",
    "unresolved-type", "use-proper-function",
}


BINDING = re.compile(
    r"Binding assigned to |Could not find property |Property \"|Member \"|"
    r"Component is missing required property |Cannot assign binding of type |Type is a list\."
)


def unresolved_types(warnings):
    types = {}
    for warning in warnings:
        if warning.get("id") not in {"import", "unresolved-type", None}:
            continue
        match = re.match(r"(?:(\S+) was not found\.|Type (.*?) is used but it is not resolved)", warning["message"])
        if match and warning.get("line"):
            types[warning["line"]] = match[1] or match[2] or ""
    return types


def desktop_binding(path, message, warning, unresolved, lines):
    member = re.fullmatch(r'Member "[^"]+" not found on type "([^"]*)"', message)
    if member and member[1] in unresolved.values():
        return True
    if message.startswith("Could not find property ") or message == "Cannot assign to non-existent default property":
        line = warning.get("line", 0)
        if 0 < line <= len(lines):
            source = lines[line-1]
            if message == 'Could not find property "text".' and source.lstrip().startswith("PlasmaComponents3.ToolTip.text:"):
                return True
            if line in unresolved:
                return True
            if message.startswith("Could not find property ") and "{" in source[:warning.get("column", 1)-1]:
                return False
            indent = len(source) - len(source.lstrip())
            for index in range(line - 2, -1, -1):
                parent = lines[index]
                if not parent.strip() or parent.lstrip().startswith("//"):
                    continue
                if len(parent) - len(parent.lstrip()) < indent and "{" in parent:
                    if index + 1 in unresolved:
                        return True
                    break
    name = Path(path).name
    if re.fullmatch(r'Member "(Color|Types|AbstractButton)" not found on type "undefined"', message):
        return True
    if name == "Panel.qml" and re.fullmatch(
        r'Could not find property "(foreground|visible|width|accent|fontFamily|cursorIndex|focusable|options|value)"\.'
        r'|Cannot assign binding of type PanelHero to QObject', message
    ):
        return True
    if name == "FullRep.qml" and re.fullmatch(
        r'Member "(contentItem|contentHeight|contentY)" not found on type '
        r'("QQuickItem"|QQuickControl::contentItem with type QQuickItem)', message
    ):
        return True
    return bool(re.fullmatch(
        r"Component is missing required property (index|modelData) from "
        r"(CopyChoice|PanelActionButton|RowView|PlasmaComponents3\.ToolButton)", message
    ))


LEGACY_COMPANION = re.compile(
    r"Unqualified access$|"
    r"(?:Type \S+|'[^']+') is used but it is not resolved$|\S+ was not found\. Did you add all import paths\?$|"
    r"no matching signal found for handler |Warnings occurred while importing (?:module |base modules:)|"
    r"Cannot assign to non-existent default property$|unknown (?:grouped|attached) property scope |"
    r"\S+ is part of an inheritance cycle: |"
    r"Failed to find the following builtins: |Cannot defer property assignment to "
)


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
    diagnostics = []
    unresolved = unresolved_types(entry["warnings"])
    lines = Path(path).read_text().splitlines()
    for warning in entry["warnings"]:
        message = warning["message"]
        category = warning.get("id")
        location = f"{path}:{warning.get('line', '?')}:{warning.get('column', '?')}"
        diagnostic = f"{location}: {message}" + (f" [{category}]" if category else "")
        diagnostics.append(diagnostic)
        if warning["type"] not in {"info", "warning"} or category == "syntax":
            raise SystemExit(diagnostic)
        if ACCESS_ERROR.match(message):
            raise SystemExit(diagnostic)
        if match := re.match(r"Failed to import (\S+)", message):
            if match[1].removesuffix(".") not in DESKTOP:
                raise SystemExit(diagnostic)
            desktop = True
        elif warning["type"] == "warning" and (
            category in {"missing-property", "required", "incompatible-type"}
            or (category is None and BINDING.match(message))
        ):
            if not desktop_binding(path, message, warning, unresolved, lines):
                raise SystemExit(diagnostic)
        elif result.returncode and warning["type"] == "warning" and category not in COMPANIONS:
            if category is not None or report["revision"] != 3 or not LEGACY_COMPANION.match(message):
                raise SystemExit(diagnostic)
    if result.returncode and not desktop:
        diagnostics.append(f"{path}: qmllint exited {result.returncode} without an expected missing desktop import")
        raise SystemExit("\n".join(diagnostics))


for filename in sys.argv[2:]:
    try:
        check(sys.argv[1], filename)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        raise SystemExit(f"{filename}: invalid qmllint report: {error}") from None
