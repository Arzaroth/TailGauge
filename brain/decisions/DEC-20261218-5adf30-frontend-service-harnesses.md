# DEC-20261218-5adf30 Test each frontend's service against a recorded panel with the desktop stubbed

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and they do not say who asked for the harnesses.

**When** 2026-09-16

**What** The Plasma and Omarchy services run in a plain `qml` runtime with their desktop imports stubbed, and the GNOME extension's logic runs under Node with `gi://` imports answered by mocks. Each is fed `tests/qml/fixtures/panel.json`, a hand-recorded `tailgauge panel --json` output, and checked on what it parses and what it sends back.

**Why** The bindings, the JSON a frontend reads back and what it hands the binary on the next call are the half neither a syntax check nor the Rust tests reach. GJS is not installable on a runner, so GNOME's logic runs under Node instead.

**Where** `tests/qml/run.sh` `tests/qml/Check.qml` `tests/qml/fixtures/panel.json` `tests/qml/stubs/**` `tests/gnome/register.js` `tests/gnome/gi-loader.js` `tests/gnome/mocks/*`

**Tests** `tests/qml/plasma.qml` `tests/qml/omarchy.qml` `tests/qml/plasma-view.qml` `tests/gnome/panel.test.js` `tests/gnome/provider.test.js`, run by `.github/workflows/ci.yml`.

**Evidence** a2f4f77 on 2026-09-16 "drive the QML frontends against a recorded panel" found a broken optimistic toggle on its first run. 404f955 on 2026-09-16 "the extension's logic, with GJS mocked". 991ee56 on 2026-12-09 added the Plasma popup view test. The [testing page](../architecture/testing.md) describes the harnesses.

**Revisit** When the panel JSON changes shape: `tests/qml/fixtures/panel.json` is re-recorded by hand.
