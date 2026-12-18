# DEC-20261218-34d605 Sign packages and checksums with the committed release key

**Kind** Rule

**Status** active

**Who** Unknown who asked for signing. The implementing commits are the maintainer's with Claude as co-author; the scheme follows the sibling project smith.

**When** 2026-10-21

**What** While `packaging/tailgauge.asc` (Ed25519, sign-only, no expiry) is committed, a tag release must sign the `.rpm`s, the Arch packages and `SHA256SUMS` with the matching secret key and verify each signature. Without the file it would publish unsigned. Pull requests rehearse unsigned.

**Why** Users verify downloads and packages against a key published in the repository, as the README describes. The commit gives no further reason ("so releases go out signed").

**Where** `packaging/tailgauge.asc` `.github/workflows/release.yml`

**Tests** `crates/tailgauge/src/project.rs#the_release_uploads_every_package_and_its_signature`. The release workflow refuses a key that does not match the committed fingerprint and checks each signature before publishing.

**Evidence** 8569e1e "sign the packages and SHA256SUMS once the public key is committed" and 4a048de "TailGauge's release key, so releases go out signed", both on 2026-10-21, released in 0.7.0. The [distribution page](../architecture/distribution.md) describes the scheme.

**Revisit** When the key needs rotation or a distribution changes how it checks signatures.
