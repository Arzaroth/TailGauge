from pathlib import Path
from evidence import node_install, run

PATHS = (
    "gnome/",
    "tests/gnome/",
    "tests/qml/fixtures/",
    "package.json",
    "pnpm-lock.yaml",
    "scripts/build.sh",
    "tsconfig.",
)
NODE = True
SCENE = "GNOME popup with the recorded panel"
WORKLOAD = "GNOME extension panel tests including Node startup"


def install():
    pass


def prepare(root):
    node_install(root)
    run("bash", "scripts/build.sh", cwd=root)
    return [
        "node",
        "--import",
        "./tests/gnome/register.js",
        "--test",
        "tests/gnome/panel.test.js",
    ]


def capture(root):
    fixture = Path("tests/qml/fixtures/panel.json").resolve()
    run(
        "bash",
        "tests/gnome/shell/run.sh",
        "--monitor",
        "1280x900",
        "--json",
        fixture,
        "--out",
        root / "shell",
        cwd=root,
    )
    return root / "shell/top.png"


RUST = (
    ("crates/", "Cargo.", "rust-toolchain.toml"),
    "tailgauge",
    "loading_hides_the_panel_until_the_first_snapshot",
    "TUI loading and ready frames including test process startup",
)
