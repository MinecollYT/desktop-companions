# Releasing and signed updates

Desktop Companions updates itself from GitHub Releases. Every release carries three files:

| File | Content |
|---|---|
| `DesktopCompanions-Setup-<version>.exe` | the installer (Inno Setup) |
| `DesktopCompanions-Setup-<version>.exe.manifest` | one line: `companions-release <version> <sha256 of the installer>` |
| `DesktopCompanions-Setup-<version>.exe.manifest.sig` | SSH signature of the manifest (`ssh-keygen -Y sign`, namespace `companions-release`, ed25519) |

The public key is built into `companions-update.exe` (`RELEASE_PUBKEY` in `crates/updater/src/lib.rs`).
An update is installed only if the signature is valid, the manifest names exactly the downloaded bytes and
exactly the release version, and that version is strictly higher than the installed one (no downgrade).

Releases are built and signed on the maintainer's machine with `scripts/release.ps1`. There is no GitHub
Actions workflow and the signing key is never stored as a GitHub secret.

## One-time setup

1. Signing key: an ed25519 key without a passphrase or with one (`ssh-keygen` asks for it while signing).
   Keep it outside the repository and back it up offline. Its public half must match `RELEASE_PUBKEY`.
2. Environment variables (user scope):
   - `COMPANIONS_SIGN_KEY`: path to the private key file
   - `ISCC`: path to `ISCC.exe` of Inno Setup 6 (or put `iscc` on `PATH`)

## Making a release

1. Set `[workspace.package] version` in `Cargo.toml` to the new version, commit and push.
2. Create the release: `gh release create v<version> --generate-notes`
3. Build, sign and upload: `scripts/release.ps1 -Version <version> -Upload`

The script refuses to run if the version does not match `Cargo.toml` or the key does not match the embedded
public key. It runs clippy and the tests, builds the three exes, builds the installer, writes and signs the
manifest, verifies the signature with the embedded key and uploads the three files.

## Verifying a download yourself

```bat
echo companions-release ssh-ed25519 AAAA...(RELEASE_PUBKEY) > allowed_signers
ssh-keygen -Y verify -f allowed_signers -I companions-release -n companions-release -s DesktopCompanions-Setup-<version>.exe.manifest.sig < DesktopCompanions-Setup-<version>.exe.manifest
certutil -hashfile DesktopCompanions-Setup-<version>.exe SHA256
```

(`cmd.exe`; PowerShell has no `<` redirection.)

The hash must equal the last word of the manifest.

## Replacing the key

If the key is lost or leaked: make a new key, put its public half into `RELEASE_PUBKEY`, release a new
version signed with the **old** key if it still exists (clients only trust the key they have). Without the
old key, users have to install the new version by hand once.
