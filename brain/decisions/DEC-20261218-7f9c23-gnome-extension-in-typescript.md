# DEC-20261218-7f9c23 Write the GNOME extension in TypeScript, built with pnpm

**Kind** Rule

**Status** active

**Who** Unknown. The implementing commits are the maintainer's with Claude as co-author, and they do not say who chose TypeScript or pnpm.

**When** 2026-09-02

**What** The GNOME extension is TypeScript typed against `@girs/gnome-shell` and compiled to GJS by `scripts/build.sh`, which also assembles the three payloads under `build/`. pnpm, pinned by `packageManager`, installs from a frozen lockfile in CI; `scripts/build.sh` falls back to npm without a lockfile.

**Why** The reason for adopting TypeScript is unknown; the port's commit shows what typing bought (a status became a union of its three real shapes). Separate project configs exist because the sources land in runtimes that cannot share ambient types or a compilation target. npm stays as a fallback because it is the one package manager an end user running the installer from a clone is guaranteed to have.

**Where** `package.json` `pnpm-lock.yaml` `tsconfig.base.json` `tsconfig.gnome.json` `scripts/build.sh`

**Tests** `.github/workflows/ci.yml` runs pnpm typecheck and the node tests from the frozen lockfile. `tests/gnome/panel.test.js` and `tests/gnome/provider.test.js` import the built output, so they fail when the build does.

**Evidence** 10aa96a, d9d1b8a and 58193b3 on 2026-09-02 (`refactor/typescript`) added the toolchain and ported the extension; fc29802 on 2026-09-07 moved to pnpm and explains the npm fallback. The shared model the TypeScript first compiled is gone since DEC-0001; only the GNOME config remains.

**Revisit** When GNOME ships its own type definitions or the extension leaves TypeScript.
