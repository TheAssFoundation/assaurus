```text
aur-pkgbuilder/                           Assaurus fork, original checkout location
│   AUR checkout: ~/aur/assaurus/         Published PKGBUILD and .SRCINFO
├── SESSION.md                            Local release checkpoint
├── FILETREE.md                           Release-focused file map
├── .github/README.rst                    GitHub landing page and upstream credit
├── Cargo.toml                            Rust package and build profiles
├── Cargo.lock                            Audited dependency versions
├── LICENSE                               Original MIT terms
├── PKGBUILD                              Arch source package
├── .SRCINFO                              Generated package metadata
├── data/assaurus.desktop                 Desktop launcher
├── dev/upstream-PKGBUILD-bin             Original upstream binary recipe
├── config/locales/                       English and German interface strings
├── src/
│   ├── app.rs                            GTK application setup
│   ├── config.rs                         Preferences and default SSH identity
│   ├── runtime.rs                        Per-task SSH and agent selection
│   ├── ui/signing.rs                     Connection signing panel
│   ├── workflow/signing.rs               GnuPG listing, signing and verification
│   ├── workflow/ssh_setup.rs             SSH key setup and server verification
│   └── workflow/aur_git.rs               AUR repository transport and staging
└── target/release-0.2.0/                 Local release artifacts
    ├── assaurus-0.2.0-1-x86_64.pkg.tar.zst  Published Arch package
    ├── PKGBUILD                          Published source recipe
    ├── SHA256SUMS                        Public checksums
    └── makepkg.log                       Build and test results
```
