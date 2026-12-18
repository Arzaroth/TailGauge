# DEC-0102 Resolve the panel in the binary

**Kind** ADR

**Status** active

**Who** Original decision maker unknown. Codex recorded the surviving evidence on 2026-12-18.

**When** unknown

**What** One panel call returns labels, rows, visibility and cursor order for the frontends.

**Why** Each frontend used to parse several calls differently. A single core result avoids duplicate probes and inconsistent rendering.

**Where** `crates/tailgauge-core/src/panel.rs` `crates/tailgauge-core/src/panel_state.rs`

**Tests** `crates/tailgauge-core/tests/parity.rs` `crates/tailgauge-core/tests/specification.rs`

**Evidence** [Original decision 0001](../decisions.md#0001-the-panel-is-resolved-in-the-binary)

**Revisit** When a frontend needs information the shared panel cannot represent.

**Alternatives** Each frontend could probe and compose its own panel, repeating the earlier work.

**Consequences** Changes to the panel schema require checking every consumer.
