# DEC-20261218-e77b43 Taildrop receive claims each file with a hard link

**Kind** Rule

**Status** active

**Who** Upstream Omarchy's receive helper claimed names with link(2); the port kept it. Who chose to keep it is not recorded beyond the maintainer's commit with Claude as co-author.

**When** 2026-08-29

**What** `tailgauge receive` fetches into a private staging directory beside the destination and claims each file with a hard link into it, numbering collisions, then unlinks the staged copy.

**Why** A hard link refuses an existing name, so there is no check-then-rename race, and it stays on one filesystem.

**Where** `crates/tailgauge/src/receive.rs#claim_path` `crates/tailgauge/src/receive.rs#make_staging`

**Tests** `crates/tailgauge/src/receive.rs#a_taken_name_is_numbered_rather_than_overwritten` `crates/tailgauge/src/receive.rs#a_dangling_symlink_holds_its_name` `crates/tailgauge/src/receive.rs#staging_is_private_even_when_it_already_existed`

**Evidence** Unnumbered bullet under "Taildrop" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). f9bc2eb on 2026-08-29: "Taildrop send and receive keep upstream's staging directory and link(2) name-claiming". The [Taildrop page](../features/taildrop.md) describes receive.

**Revisit** If the destination can be on a different filesystem from the staging directory.
