//! Release signatures are independent of AUR SSH authentication.
use anyhow::{Context, Result, ensure};
use std::{path::Path, process::Stdio};
use tokio::{io::AsyncWriteExt, process::Command};

fn gpg() -> Command {
    let mut cmd = Command::new("gpg");
    cmd.args(["--batch", "--no-auto-key-retrieve"])
        .stdin(Stdio::null())
        .kill_on_drop(true);
    cmd
}

/// Public information for a signing-capable primary key.
pub struct Identity {
    /// Full primary fingerprint, never a short key ID.
    pub fingerprint: String,
    /// First user ID, for display only.
    pub label: String,
    /// A local agent or card advertises this key.
    pub local: bool,
}

fn fingerprints(list: &str) -> Vec<Identity> {
    let mut primary = false;
    let mut local = false;
    let mut needs_label = false;
    let mut keys = vec![];
    for line in list.lines() {
        let fields: Vec<_> = line.split(':').collect();
        match fields.first().copied() {
            Some("pub") => {
                needs_label = false;
                local = fields.get(14).is_some_and(|s| !s.is_empty() && *s != "#");
                primary = !matches!(fields.get(1), Some(&"r" | &"e" | &"d" | &"i"))
                    && fields
                        .get(11)
                        .is_some_and(|caps| caps.contains('S') && !caps.contains('D'))
            }
            Some("sub") => primary = false,
            Some("fpr") if primary => {
                primary = false;
                if let Some(fp) = fields.get(9)
                    && matches!(fp.len(), 40 | 64)
                    && fp.bytes().all(|b| b.is_ascii_hexdigit())
                {
                    keys.push(Identity {
                        fingerprint: fp.to_string(),
                        label: String::new(),
                        local,
                    });
                    needs_label = true;
                }
            }
            Some("uid") if needs_label => {
                if let Some(key) = keys.last_mut() {
                    key.label = fields.get(9).copied().unwrap_or_default().to_string();
                }
                needs_label = false;
            }
            _ => {}
        }
    }
    keys.sort_by_key(|key| !key.local);
    keys
}

/// What: list active signing identities from the local GnuPG keyring.
/// Inputs: none. Output: primary fingerprints, including keys with signing subkeys.
/// Details: GnuPG owns the agent, hardware tokens and passphrase prompts.
pub async fn identities() -> Result<Vec<Identity>> {
    let output = gpg()
        .args([
            "--with-colons",
            "--with-secret",
            "--fingerprint",
            "--list-keys",
        ])
        .output()
        .await
        .context("Cannot start gpg. Install with pacman -S --needed gnupg")?;
    ensure!(
        output.status.success(),
        "Check your keyring with gpg --list-keys"
    );
    Ok(fingerprints(&String::from_utf8_lossy(&output.stdout)))
}

fn matches_signer(status: &str, fingerprint: &str) -> bool {
    status.lines().any(|line| {
        let parts: Vec<_> = line.split_whitespace().collect();
        parts.starts_with(&["[GNUPG:]", "VALIDSIG"])
            && (parts.get(2) == Some(&fingerprint) || parts.get(11) == Some(&fingerprint))
    })
}

/// What: create or check an armored signature next to a selected release file.
/// Inputs: original file, primary fingerprint and whether to sign first.
/// Output: success only for a verified signature from the selected identity.
/// Details: create_new protects existing signatures. No shell or password handling.
pub async fn process(file: &Path, fingerprint: &str, sign: bool) -> Result<()> {
    ensure!(
        file.is_absolute() && file.is_file(),
        "Choose a regular local file"
    );
    let mut name = file.as_os_str().to_owned();
    name.push(".asc");
    let sig = Path::new(&name);
    if sign {
        ensure!(
            !sig.try_exists()?,
            "Signature exists. Choose Verify or move the .asc file first."
        );
        let signed = gpg()
            .args([
                "--local-user",
                fingerprint,
                "--armor",
                "--detach-sign",
                "--output",
                "-",
                "--",
            ])
            .arg(file)
            .output()
            .await
            .context("Cannot start gpg; install gnupg")?;
        ensure!(
            signed.status.success() && signed.stdout.starts_with(b"-----BEGIN PGP SIGNATURE-----"),
            "Signing failed. Check your secret key and GPG pinentry, then retry."
        );
        let mut out = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(sig)
            .await
            .context("Cannot create .asc beside the file; check write permissions")?;
        out.write_all(&signed.stdout).await?;
        out.flush().await?;
    }
    ensure!(
        sig.is_file(),
        "Select the original file with its .asc signature alongside it"
    );
    let result = gpg()
        .args(["--status-fd=1", "--verify", "--"])
        .arg(sig)
        .arg(file)
        .output()
        .await?;
    ensure!(
        result.status.success()
            && matches_signer(&String::from_utf8_lossy(&result.stdout), fingerprint),
        "Verification failed. Check the selected fingerprint, file and matching .asc."
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_expired_and_subkeys() {
        let fp = "A".repeat(40);
        let list = format!(
            "pub:u::::::::::scSC:\nfpr:::::::::{fp}:\nsub:u::::::::::s:\nfpr:::::::::{fp}:\npub:e::::::::::S:\nfpr:::::::::{fp}:"
        );
        let keys = fingerprints(&list);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].fingerprint, fp);
    }

    #[test]
    fn only_accepts_expected_primary_or_signer() {
        let status = "[GNUPG:] VALIDSIG SUB date time 0 4 0 22 8 00 PRIMARY";
        assert!(matches_signer(status, "PRIMARY"));
        assert!(matches_signer(status, "SUB"));
        assert!(!matches_signer(status, "OTHER"));
        assert!(!matches_signer("[GNUPG:] GOODSIG PRIMARY", "PRIMARY"));
    }
}
