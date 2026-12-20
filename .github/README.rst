Assaurus
========

A native GTK4 and libadwaita workbench for Arch User Repository maintainers.
Assaurus is TheAssFoundation's fork of
`aur-pkgbuilder by Firstp1ck <https://github.com/Firstp1ck/aur-pkgbuilder>`_.
The original MIT license, attribution and Git history are preserved.

`Download the Arch package <https://github.com/TheAssFoundation/assaurus/releases/latest>`_
or build from a checkout with ``cargo build --release --locked``.
Run ``target/release/assaurus`` from the checkout for local development.

Getting started
---------------

* Import maintained packages with your AUR username. Use Connection to check
  build tools and the SSH identity used for AUR Git operations.
* SSH setup prefers ``~/.ssh/aur``. Only the public half (``aur.pub``)
  belongs in the SSH field of your AUR profile. Check the server fingerprint
  against https://aur.archlinux.org/ before trusting a new host.
* Under **Connection → Release signing**, choose a GPG identity and copy
  its full fingerprint for your AUR profile. The fingerprint is not an SSH key.
* **Sign file** creates an armored detached signature alongside the original
  and checks it immediately. **Verify file** takes the original, not the
  adjacent ``.asc``. GnuPG handles passphrases and hardware tokens.
* To require a signature during an Arch build, include its file in ``source``
  and pin the independently trusted primary fingerprint in ``validpgpkeys``.
  Signing a file does not change a recipe or publish it.

Use Sync, Validate, Build and Publish to review package changes before pushing.
Assaurus keeps separate configuration under ``$XDG_CONFIG_HOME/assaurus``.
The original project's documentation in the source tree describes upstream.

GitHub metrics
==============

.. image:: https://raw.githubusercontent.com/TheAssFoundation/ass-reconnect/refs/heads/metrics/metrics.svg
   :alt: TheAssFoundation GitHub metrics
   :target: https://github.com/TheAssFoundation
