# DEC-20261218-2cce30 Link the project skills into .agents/skills

**Kind** Rule

**Status** active

**Who** The maintainer's shared new-repo template prescribes the links; the agent applying it created them.

**When** 2026-12-16

**What** `.agents/skills/` holds relative symlinks to the canonical skills under `.claude/skills/`.

**Why** Agents that look for skills in `.agents/skills` find the same instructions without a second copy to keep in step.

**Where** `.agents/skills/*`, pointing at `.claude/skills/brain/SKILL.md` and its sibling skills.

**Tests** No automated test checks that the links resolve; `.claude/skills/brain/SKILL.md` is the target an agent would fail to load.

**Evidence** 4b6853c on 2026-12-16 "share agent instructions and enforce mapped brain updates"; 235136e on 2026-12-18 added the upstream-check link. The new-repo template says to link brain and release into `.agents/skills/` with relative symlinks.

**Revisit** If a host forbids symlinks; the template then uses short Markdown entry points.
