# DEC-0105 Check frontend sources and shell helpers

**Kind** Rule

**Status** active

**Who** The maintainer requested CI tooling. Codex selected these project checks.

**When** 2026-12-16

**What** Lint the frontend and helper scripts. Use structured Qt diagnostics to distinguish syntax failures from environmental warnings.

**Why** The test host may lack desktop imports. Treating every warning as a syntax error blocks valid changes while ignoring the exit result entirely can hide a broken input.

**Where** `.repo/check-qml` `.repo/qml_lint.py` `.repo/check-assets` `.repo/check-helpers`

**Tests** `.repo/lint` `tests/qml/lint.sh`

**Evidence** The [test setup](../architecture/testing.md) describes the local and CI checks.

On 2026-12-18 the maintainer requested a fix for the [mixed diagnostics case](https://github.com/Arzaroth/TailGauge/pull/35#discussion_r4953249413). Codex narrowed binding exceptions to known diagnostics because one missing module could hide an unrelated invalid property even when Qt returned success.

**Revisit** When the supported Qt versions or desktop imports change.
