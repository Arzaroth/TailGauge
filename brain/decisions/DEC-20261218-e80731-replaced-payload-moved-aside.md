# DEC-20261218-e80731 A replaced payload is moved aside, not deleted

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commit is the maintainer's with Claude as co-author, and the retired register does not name who chose it.

**When** 2026-09-04

**What** Installing a frontend payload moves the installed copy aside and moves it back if the swap does not happen, instead of deleting it first.

**Why** A failed install leaves the copy that was working. Deleting then moving left a moment with nothing installed, and a failed move, such as on a read-only extensions directory, left it that way.

**Where** `scripts/install.sh` (the GNOME stage-and-swap), and selvedge through `crates/tailgauge/Cargo.toml` for --update.

**Tests** No test in this repository fails a swap. `crates/tailgauge/tests/install.rs` covers a successful piped install only; selvedge tests its own replacement.

**Evidence** Unnumbered bullet under "Distribution and updates" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). b898b71 on 2026-09-04, "the old extension stays until the new one is in place": "The old copy is moved aside instead, and moved back if the swap does not happen."

**Revisit** If payloads move to a package manager that replaces them atomically.
