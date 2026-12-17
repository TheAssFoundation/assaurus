# Assaurus — 2026-12-17

Published GitHub v0.2.0 at 18a00f7. Source recipe pins d3fe432.
Upstream Firstp1ck/aur-pkgbuilder history and MIT credit retained.
SSH host trust restored against Arch's published Ed25519 fingerprint.
Git and probes use the selected identity. Connection lists OpenPGP
fingerprints and supports detached file signing and verification.

Local format, Clippy, check, makepkg and 130 tests passed. Tested real
read-only AUR access and disposable-key signing, duplicate refusal,
tampering and wrong signer. Connection controls and connected state
confirmed in a test build. Packaged executable registered without GTK
errors. Source CI cargo audit, deny and secret scanning passed. Public
release assets matched local bytes. Accessibility service restored.

Published AUR assaurus 0.2.0-1 as 66de738 on owner request. Fresh public
clone matched the release recipe and passed makepkg --verifysource.
Next: owner desktop trial; optional signing for a future release.
The x86_64 release is checksummed, not GPG-signed. No host installation.
