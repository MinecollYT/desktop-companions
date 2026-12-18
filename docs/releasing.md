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

## Test build without signing

`scripts/release.ps1 -Version <version> -NoSign` runs the same checks, tests and build but skips the key
and writes only the installer to `dist/`, without manifest and signature. It cannot be combined with
`-Upload`. Use it to try the installer locally.

## The installer

`installer/desktop-companions.iss` (Inno Setup 6), built from the same scheme as rift's installer:

- Per user by default (`PrivilegesRequired=lowest`) to `%LOCALAPPDATA%\Programs\Desktop Companions`,
  no admin rights. The privileges dialog offers an all-users install; the folder can be changed.
- License page (`LICENSE`), Setup languages English, German, Spanish, French, Brazilian Portuguese,
  Russian, Japanese and Korean (Inno Setup has no Chinese messages, so Setup is in English there).
- Options: "Start with Windows" and a desktop shortcut, both off by default. The Start menu entry is
  always created. The autostart checkbox shows the current state on an upgrade. Turning it on writes the
  same Run value the app writes itself (`HKCU\...\Run\DesktopCompanions` = `"<folder>\companions.exe"`)
  and sets `autostart = true` in `config.toml`; otherwise the app would remove the value on its next
  start. Silent updates never change autostart.
- First install: `config.toml` is created with the app language matching the Setup language (German
  gives `de`, everything else `en`).
- Ships `companions.exe`, `companions-settings.exe`, `companions-update.exe`, the sprite PNGs the
  settings window reads from disk (`assets\{animals,accessories,items}`), `LICENSE.txt` and
  `THIRD_PARTY_LICENSES.txt` (license texts of every linked crate and both fonts, written by
  `scripts/third-party-notices.ps1`). Sounds, fonts and the pet sprites are built into the exes.
- Before files are replaced or removed, Setup and the uninstaller ask `companions.exe` from the install
  folder to save and quit (the same message the update helper sends) and close the settings window.
  Processes from other folders, for example a dev build, are left alone. `CloseApplications=yes`
  covers anything else that holds a file.
- `/RELAUNCH=1` (passed by `companions-update.exe`): start the pets again after a silent update, as the
  user who started Setup, never elevated.
- Uninstall (Apps & Features): removes the Run value if it points to this install, the update cache in
  `%LOCALAPPDATA%\DesktopCompanions` and asks whether to remove settings and save game
  (`%APPDATA%\DesktopCompanions` or `DESKTOP_COMPANIONS_DIR`). Only the app's own files are deleted
  there; `mods\` and `memes\` go only when empty. Silent uninstalls keep the data.
- No Authenticode signature yet. Integrity comes from the signed manifest above.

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
