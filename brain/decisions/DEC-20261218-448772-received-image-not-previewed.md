# DEC-20261218-448772 A received image is never the notification's picture

**Kind** Rule

**Status** active

**Who** Upstream Omarchy dropped the preview first (dc2b1809) and TailGauge followed; when upstream restored it (d743f8e8), TailGauge kept its choice. The commits are the maintainer's with Claude as co-author.

**When** 2026-10-21

**What** `tailgauge receive` announces each file without passing it as the notification image, even for an image.

**Why** One of your own devices can still be compromised, and a click still opens the file, so the preview buys a thumbnail at the price of a decoder running on input nobody opened. Upstream restored it on the grounds that Taildrop only takes files from your own devices.

**Where** `crates/tailgauge/src/receive.rs#deliver` `crates/tailgauge/src/notify.rs#Notification`

**Tests** `crates/tailgauge/src/notify.rs#an_image_is_a_file_url_and_is_absent_when_there_is_none` checks the image hint is absent when none is given. No test asserts that receive passes none.

**Evidence** Unnumbered bullet under "Taildrop" in the retired register `brain/decisions.md` (written in 0207023 on 2026-10-12). c6ae698 on 2026-10-21 "a received image is no longer decoded to preview it", backporting upstream dc2b1809; d94ca06 on 2026-11-04 documents why it stays after upstream's d743f8e8.

**Revisit** If notification daemons decode previews in a sandbox.
