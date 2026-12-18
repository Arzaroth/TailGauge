# DEC-20261218-0f5d6c Open the extension in a real headless GNOME Shell

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author; the harness was ported from TokenGauge.

**When** 2026-10-09

**What** `tests/gnome/shell/run.sh` builds a Fedora image for a chosen GNOME version, loads the built extension, a probe extension and a fake `tailgauge`, opens the menu headless, records its geometry and screenshots it. It is local and opt-in, not in CI.

**Why** GNOME 45 drew every section one pixel tall and no other test could see it: the node tests never load `extension.js`. It stays out of CI because it pulls a Fedora image.

**Where** `tests/gnome/shell/**`

**Tests** `tests/gnome/shell/run.sh` is the test; it fails when the probe never finishes, records an error, or the shell log shows a JS error from the extension.

**Evidence** 0b5d4a9 on 2026-10-09 "a local run in a real, headless GNOME Shell", which reproduced 0.6.0's one-pixel scroll view on GNOME 45 and passed on 45.10 and 50.5. The [testing page](../architecture/testing.md) says to run it at 45 and 50 after any `extension.ts` change.

**Revisit** If a runner can host GNOME Shell cheaply enough to put this in CI.
