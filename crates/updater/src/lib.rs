//! Signed updates from GitHub Releases, modelled on rift's `src/update.rs`.
//!
//! Everything here runs in the short-lived helper process `companions-update.exe`,
//! never in the pet process: the pet process only starts the helper and reads one
//! line from its stdout, so HTTP, TLS and crypto never stay in its memory.
//!
//! 1. [`check`] asks the GitHub API for the latest release and returns it if it is
//!    newer than this build.
//! 2. [`download_to`] loads the installer, its manifest and the signature of the
//!    manifest, verifies them and stores all three in [`cache_dir`].
//! 3. [`launch`] verifies the stored installer once more through a locked handle and
//!    starts it silently (`/SILENT /CLOSEAPPLICATIONS`, optionally `/RELAUNCH=1`).
//!    Setup replaces the files and, with `/RELAUNCH=1`, starts the pets again.
//!
//! The manifest is one line, `companions-release <version> <sha256 of the
//! installer>`, signed with `ssh-keygen -Y sign -n companions-release`. It ties the
//! version to the signature, so an old but genuine installer cannot be passed off as
//! a new release (no downgrade). If any check fails, nothing is installed.

pub mod pets;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use sha2::{Digest, Sha256};
use ssh_key::{PublicKey, SshSig};

pub type Result<T> = std::result::Result<T, String>;

/// The public key that releases are signed with, in OpenSSH format. The private half
/// lives only on the machine that builds releases (see `scripts/release.ps1`).
/// If this line cannot be parsed, [`check`] and [`download_to`] refuse to work.
pub const RELEASE_PUBKEY: &str =
    "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGEAXWxc2fqUyiiHrHb/AKnCYlqkTAUcW1/kr4tq7cU+ companions-release";

/// The purpose a signature was made for. A signature that the same key made for
/// something else has another namespace and is rejected.
pub const NAMESPACE: &str = "companions-release";
/// GitHub answers with the newest release that is neither a draft nor a prerelease.
const LATEST_URL: &str = "https://api.github.com/repos/MinecollYT/desktop-companions/releases/latest";
/// Size limit for the installer. Answers are read into memory, so each has a limit.
pub const MAX_INSTALLER_BYTES: u64 = 200 * 1024 * 1024;
/// Size limit for the answer of the GitHub API.
const MAX_JSON_BYTES: u64 = 2 * 1024 * 1024;
/// Size limit for manifest and signature (both are a few hundred bytes).
const MAX_TEXT_BYTES: u64 = 64 * 1024;
/// GitHub rejects API requests without a user agent. Only the version is sent.
const USER_AGENT: &str = concat!("desktop-companions/", env!("CARGO_PKG_VERSION"));
/// Limit for connecting, the response header and the body of the small files.
const TIMEOUT: Duration = Duration::from_secs(30);
/// Limit for the body of the installer, which may come over a slow line.
const INSTALLER_BODY_TIMEOUT: Duration = Duration::from_secs(20 * 60);

/// Version of this build (all exes of a release share it).
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// File name of the release installer for `version`.
pub fn installer_name(version: &str) -> String {
    format!("DesktopCompanions-Setup-{version}.exe")
}

/// A release that is newer than this build, with the addresses of its three files.
#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    /// Without the leading `v` of the tag.
    pub version: String,
    pub installer_url: String,
    pub manifest_url: String,
    pub sig_url: String,
}

/// Checks `sig`, an armored `SSH SIGNATURE` block, over `data` with the public key
/// `pubkey` (OpenSSH format) and the namespace [`NAMESPACE`].
pub fn verify(data: &[u8], sig: &str, pubkey: &str) -> Result<()> {
    let key = PublicKey::from_openssh(pubkey.trim()).map_err(|e| format!("invalid release public key: {e}"))?;
    let sig = SshSig::from_pem(sig.trim()).map_err(|e| format!("invalid signature: {e}"))?;
    key.verify(NAMESPACE, data, &sig)
        .map_err(|e| format!("signature verification failed: {e}"))
}

/// Whether `candidate` is a higher semver version than `current`. A version that
/// cannot be parsed is never newer, so a broken tag does not trigger an update.
pub fn is_newer(current: &str, candidate: &str) -> bool {
    let parse = |v: &str| semver::Version::parse(v.trim().trim_start_matches('v')).ok();
    match (parse(current), parse(candidate)) {
        (Some(cur), Some(cand)) => cand > cur,
        _ => false,
    }
}

/// SHA-256 as lower-case hex, as the manifest has it.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// The exact manifest text for `version` and the installer bytes.
pub fn manifest_for(version: &str, installer: &[u8]) -> String {
    format!("{NAMESPACE} {version} {}\n", sha256_hex(installer))
}

/// Checks the signature of `manifest` and that it was made for this `version` and
/// for exactly the bytes in `installer`.
pub fn verify_release(installer: &[u8], manifest: &str, sig: &str, pubkey: &str, version: &str) -> Result<()> {
    verify(manifest.as_bytes(), sig, pubkey)?;
    // The whole text is compared, so nothing in the manifest has to be parsed.
    if manifest != manifest_for(version, installer) {
        return Err("manifest does not match version or installer".into());
    }
    Ok(())
}

/// Whether [`RELEASE_PUBKEY`] holds a usable key.
pub fn pubkey_configured() -> bool {
    PublicKey::from_openssh(RELEASE_PUBKEY).is_ok()
}

/// TLS with ring as crypto library. The constructor is only marked deprecated
/// because ring lacks the post-quantum key exchange, which is fine here.
#[allow(deprecated)]
fn tls_config() -> ureq::tls::TlsConfig {
    ureq::tls::TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(rustls::crypto::ring::default_provider()))
        .build()
}

/// An HTTP client that only speaks HTTPS.
fn agent(body_timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .tls_config(tls_config())
        .timeout_connect(Some(TIMEOUT))
        .timeout_recv_response(Some(TIMEOUT))
        .timeout_recv_body(Some(body_timeout))
        .https_only(true)
        .build()
        .into()
}

/// Reads the answer of the GitHub API. `None` if the release is not newer than
/// `current`, is a draft or prerelease, or lacks one of the three files. An error if
/// the JSON is broken or a file is not offered over HTTPS.
pub fn parse_release(json: &str, current: &str) -> Result<Option<Release>> {
    let v: wire::Value = serde_json::from_str(json).map_err(|e| format!("bad release JSON: {e}"))?;
    let tag = v.tag_name.trim_start_matches('v').to_string();
    if v.draft || v.prerelease || !is_newer(current, &tag) {
        return Ok(None);
    }
    let installer = installer_name(&tag);
    let manifest = format!("{installer}.manifest");
    let sig = format!("{manifest}.sig");
    let find = |name: &str| v.assets.iter().find(|a| a.name == name).map(|a| a.browser_download_url.clone());
    let (Some(installer_url), Some(manifest_url), Some(sig_url)) = (find(&installer), find(&manifest), find(&sig)) else {
        return Ok(None);
    };
    if ![&installer_url, &manifest_url, &sig_url].iter().all(|u| u.starts_with("https://")) {
        return Err("release asset is not served over HTTPS".into());
    }
    Ok(Some(Release { version: tag, installer_url, manifest_url, sig_url }))
}

/// Asks GitHub for the latest release. Returns it only if it is newer than
/// `current` and has all three files. Sends nothing but a plain GET with a user
/// agent that holds the version.
pub fn check(current: &str) -> Result<Option<Release>> {
    if !pubkey_configured() {
        return Err("release public key not configured, updates disabled".into());
    }
    let body = agent(TIMEOUT)
        .get(LATEST_URL)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("update check failed: {e}"))?
        .body_mut()
        .with_config()
        .limit(MAX_JSON_BYTES)
        .read_to_string()
        .map_err(|e| format!("update check: unreadable response: {e}"))?;
    parse_release(&body, current)
}

/// Loads `url` into memory. An answer longer than `limit` bytes is an error.
fn download(url: &str, limit: u64, body_timeout: Duration) -> Result<Vec<u8>> {
    let mut resp = agent(body_timeout)
        .get(url)
        .header("User-Agent", USER_AGENT)
        .call()
        .map_err(|e| format!("download failed: {e}"))?;
    let mut buf = Vec::new();
    // One byte more than allowed, to tell "exactly at the limit" from "too long".
    resp.body_mut()
        .as_reader()
        .take(limit + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("download failed: {e}"))?;
    if buf.len() as u64 > limit {
        return Err("download exceeds size limit".into());
    }
    Ok(buf)
}

/// A verified installer stored in the update folder, manifest and signature next to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Ready {
    pub version: String,
    pub installer: PathBuf,
}

impl Ready {
    /// The paths for `version` in `dir`. File names are built from the version only,
    /// which must be valid semver: a name from the network could contain a path.
    pub fn at(dir: &Path, version: &str) -> Result<Self> {
        if semver::Version::parse(version).is_err() {
            return Err("invalid version".into());
        }
        Ok(Self { version: version.to_string(), installer: dir.join(installer_name(version)) })
    }

    /// Local name of the manifest. Not `<exe>.manifest` as on GitHub: Windows reads a
    /// file with that name next to an exe as its side-by-side manifest and refuses to
    /// start the exe (error 14001) when the exe has no embedded one.
    pub fn manifest(&self) -> PathBuf {
        self.installer.with_extension("release")
    }

    pub fn sig(&self) -> PathBuf {
        self.installer.with_extension("release.sig")
    }

    /// Deletes installer, manifest and signature.
    pub fn discard(&self) {
        for p in [self.installer.clone(), self.manifest(), self.sig()] {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// The update folder, `%LOCALAPPDATA%\DesktopCompanions\updates`. Only the user and
/// administrators can write there, unlike a shared temp folder.
pub fn cache_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("DesktopCompanions")
        .join("updates")
}

/// Downloads the three files of `rel`, verifies them and stores them in `dir`, where
/// everything else is deleted first. If verification fails, nothing is written.
pub fn download_to(dir: &Path, rel: &Release) -> Result<Ready> {
    download_with(dir, rel, RELEASE_PUBKEY)
}

fn download_with(dir: &Path, rel: &Release, pubkey: &str) -> Result<Ready> {
    if PublicKey::from_openssh(pubkey).is_err() {
        return Err("release public key not configured, updates disabled".into());
    }
    let ready = Ready::at(dir, &rel.version)?;
    let text = |url: &str| -> Result<String> {
        String::from_utf8(download(url, MAX_TEXT_BYTES, TIMEOUT)?).map_err(|_| "not text".to_string())
    };
    let manifest = text(&rel.manifest_url)?;
    let sig = text(&rel.sig_url)?;
    let installer = download(&rel.installer_url, MAX_INSTALLER_BYTES, INSTALLER_BODY_TIMEOUT)?;
    verify_release(&installer, &manifest, &sig, pubkey, &rel.version)?;
    store(&ready, &installer, &manifest, &sig)?;
    Ok(ready)
}

/// Writes the three files. If one of them fails, all are deleted again.
pub fn store(ready: &Ready, installer: &[u8], manifest: &str, sig: &str) -> Result<()> {
    let dir = ready.installer.parent().ok_or("no update folder")?;
    prune(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("could not create update folder: {e}"))?;
    let files = [(ready.installer.clone(), installer), (ready.manifest(), manifest.as_bytes()), (ready.sig(), sig.as_bytes())];
    for (path, bytes) in files {
        // create_new: fail rather than write into a file that appeared after `prune`.
        let written = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut f| f.write_all(bytes));
        if let Err(e) = written {
            ready.discard();
            return Err(format!("could not store the update: {e}"));
        }
    }
    Ok(())
}

/// Deletes every file in the update folder.
pub fn prune(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        if e.file_type().is_ok_and(|t| t.is_file()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// The version of an installer waiting in `dir`, read from its file name. Not verified:
/// [`open_verified`] does that right before installing.
pub fn pending_version(dir: &Path) -> Option<String> {
    std::fs::read_dir(dir).ok()?.flatten().find_map(|e| {
        let name = e.file_name().into_string().ok()?;
        let v = name.strip_prefix("DesktopCompanions-Setup-")?.strip_suffix(".exe")?;
        semver::Version::parse(v).ok().map(|_| v.to_string())
    })
}

/// The installer of `version` from an earlier download, if it is still in `dir` and
/// still passes the signature check. Files that fail the check are deleted.
pub fn cached(dir: &Path, version: &str) -> Option<Ready> {
    cached_with(dir, version, RELEASE_PUBKEY)
}

fn cached_with(dir: &Path, version: &str, pubkey: &str) -> Option<Ready> {
    let ready = Ready::at(dir, version).ok()?;
    if !ready.installer.is_file() {
        return None;
    }
    match open_verified(&ready, pubkey) {
        Ok(_) => Some(ready),
        Err(_) => {
            ready.discard();
            None
        }
    }
}

/// Opens the installer so that nobody else can write, rename or delete it while the
/// returned handle lives, and verifies the bytes read through that handle. Whoever
/// starts the file before dropping the handle runs exactly what was checked.
pub fn open_verified(ready: &Ready, pubkey: &str) -> Result<std::fs::File> {
    let mut f = open_locked(&ready.installer).map_err(|e| format!("could not open the update: {e}"))?;
    let mut bytes = Vec::new();
    (&mut f)
        .take(MAX_INSTALLER_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("could not read the update: {e}"))?;
    if bytes.len() as u64 > MAX_INSTALLER_BYTES {
        return Err("update exceeds size limit".into());
    }
    let manifest = std::fs::read_to_string(ready.manifest()).map_err(|e| format!("manifest missing: {e}"))?;
    let sig = std::fs::read_to_string(ready.sig()).map_err(|e| format!("signature missing: {e}"))?;
    verify_release(&bytes, &manifest, &sig, pubkey, &ready.version)?;
    Ok(f)
}

/// Verifies the stored installer again and starts it without questions to the user
/// (rift's flags). With `relaunch` Setup starts the pets again at the end, as the
/// user who started it, never elevated (`/RELAUNCH=1`, see the installer script).
/// An installer that fails the check is deleted and not run.
pub fn launch(ready: &Ready, relaunch: bool) -> Result<()> {
    launch_with(ready, relaunch, RELEASE_PUBKEY)
}

fn launch_with(ready: &Ready, relaunch: bool, pubkey: &str) -> Result<()> {
    let lock = match open_verified(ready, pubkey) {
        Ok(f) => f,
        Err(e) => {
            ready.discard();
            return Err(e);
        }
    };
    // No /ALLUSERS or /CURRENTUSER: Setup reuses the mode of the existing install.
    // /CLOSEAPPLICATIONS closes a settings window that still holds its exe open.
    let mut cmd = std::process::Command::new(&ready.installer);
    cmd.args(["/SILENT", "/CLOSEAPPLICATIONS"]);
    // Our stdout is a pipe to the caller; Setup must not keep it open.
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    if relaunch {
        cmd.arg("/RELAUNCH=1");
    }
    cmd.spawn().map_err(|e| format!("could not start installer: {e}"))?;
    // The running image cannot be changed anymore; the lock may go.
    drop(lock);
    Ok(())
}

/// Opens a file so that others can only read it as long as the handle lives.
#[cfg(windows)]
fn open_locked(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 0x1;
    std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path)
}

#[cfg(not(windows))]
fn open_locked(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::File::open(path)
}

/// The fields of the GitHub release JSON that are read.
mod wire {
    use serde::Deserialize;

    #[derive(Deserialize)]
    pub struct Value {
        pub tag_name: String,
        #[serde(default)]
        pub draft: bool,
        #[serde(default)]
        pub prerelease: bool,
        #[serde(default)]
        pub assets: Vec<Asset>,
    }

    #[derive(Deserialize)]
    pub struct Asset {
        pub name: String,
        pub browser_download_url: String,
    }
}

#[cfg(test)]
pub(crate) mod test_keys {
    use ssh_key::private::{Ed25519Keypair, PrivateKey};
    use ssh_key::{HashAlg, LineEnding};

    /// A fixed test key pair (never used for releases).
    pub fn keypair(seed: u8) -> (PrivateKey, String) {
        let key = PrivateKey::from(Ed25519Keypair::from_seed(&[seed; 32]));
        let pubkey = key.public_key().to_openssh().unwrap();
        (key, pubkey)
    }

    pub fn sign(key: &PrivateKey, ns: &str, msg: &[u8]) -> String {
        key.sign(ns, HashAlg::Sha512, msg).unwrap().to_pem(LineEnding::LF).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::test_keys::{keypair, sign};
    use super::*;

    #[test]
    fn embedded_pubkey_parses() {
        assert!(pubkey_configured());
    }

    /// Files made with the real tool: `ssh-keygen -Y sign -n companions-release`
    /// with a throwaway key (`testdata/test-key.pub`, never used for releases).
    #[test]
    fn ssh_keygen_signature_verifies() {
        let pkg = include_bytes!("../testdata/package.bin");
        let manifest = include_str!("../testdata/package.bin.manifest");
        let sig = include_str!("../testdata/package.bin.manifest.sig");
        let pubkey = include_str!("../testdata/test-key.pub");
        verify_release(pkg, manifest, sig, pubkey, "9.9.9").unwrap();
        assert!(verify_release(pkg, manifest, sig, RELEASE_PUBKEY, "9.9.9").is_err(), "other key");
        assert!(verify_release(b"payloaX", manifest, sig, pubkey, "9.9.9").is_err(), "other bytes");
    }

    #[test]
    fn version_compare() {
        assert!(is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("0.1.0", "v0.1.1"));
        assert!(is_newer("0.9.9", "1.0.0"));
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.1.9"), "no downgrade");
        assert!(!is_newer("0.2.0", "latest"));
        assert!(!is_newer("0.2.0", ""));
        assert!(!is_newer("garbage", "9.9.9"));
    }

    #[test]
    fn good_signature_passes() {
        let (key, pubkey) = keypair(1);
        let pkg = b"installer bytes";
        let manifest = manifest_for("1.2.3", pkg);
        let sig = sign(&key, NAMESPACE, manifest.as_bytes());
        verify_release(pkg, &manifest, &sig, &pubkey, "1.2.3").unwrap();
    }

    #[test]
    fn broken_signature_fails() {
        let (key, pubkey) = keypair(1);
        let manifest = manifest_for("1.2.3", b"x");
        let sig = sign(&key, NAMESPACE, manifest.as_bytes());
        // Flip one character inside the base64 body.
        let mut lines: Vec<String> = sig.lines().map(String::from).collect();
        let l = &mut lines[1];
        let c = if l.starts_with('A') { "B" } else { "A" };
        l.replace_range(0..1, c);
        let broken = lines.join("\n");
        assert!(verify_release(b"x", &manifest, &broken, &pubkey, "1.2.3").is_err());
        assert!(verify_release(b"x", &manifest, "garbage", &pubkey, "1.2.3").is_err());
        assert!(verify_release(b"x", &manifest, "", &pubkey, "1.2.3").is_err());
    }

    #[test]
    fn foreign_key_fails() {
        let (other, _) = keypair(2);
        let (_, pubkey) = keypair(1);
        let manifest = manifest_for("1.2.3", b"x");
        let sig = sign(&other, NAMESPACE, manifest.as_bytes());
        assert!(verify_release(b"x", &manifest, &sig, &pubkey, "1.2.3").is_err());
        // Rift's key must not be able to sign our releases.
        assert!(verify(manifest.as_bytes(), &sig, RELEASE_PUBKEY).is_err());
    }

    #[test]
    fn wrong_namespace_fails() {
        let (key, pubkey) = keypair(1);
        let manifest = manifest_for("1.2.3", b"x");
        let sig = sign(&key, "rift-release", manifest.as_bytes());
        assert!(verify_release(b"x", &manifest, &sig, &pubkey, "1.2.3").is_err());
    }

    #[test]
    fn manifest_must_match_installer_and_version() {
        let (key, pubkey) = keypair(1);
        let manifest = manifest_for("1.2.3", b"x");
        let sig = sign(&key, NAMESPACE, manifest.as_bytes());
        assert!(verify_release(b"y", &manifest, &sig, &pubkey, "1.2.3").is_err(), "other bytes");
        // An old genuine release cannot be served as a newer version.
        assert!(verify_release(b"x", &manifest, &sig, &pubkey, "1.2.4").is_err(), "other version");
    }

    fn release_json(tag: &str, draft: bool, prerelease: bool, names: &[&str], scheme: &str) -> String {
        let assets: Vec<String> = names
            .iter()
            .map(|n| format!(r#"{{"name":"{n}","browser_download_url":"{scheme}://github.com/x/{n}","size":1}}"#))
            .collect();
        format!(
            r#"{{"tag_name":"{tag}","draft":{draft},"prerelease":{prerelease},"name":"x","body":"notes","assets":[{}]}}"#,
            assets.join(",")
        )
    }

    const ALL: [&str; 3] =
        ["DesktopCompanions-Setup-0.2.0.exe", "DesktopCompanions-Setup-0.2.0.exe.manifest", "DesktopCompanions-Setup-0.2.0.exe.manifest.sig"];

    #[test]
    fn manifest_parsing() {
        let rel = parse_release(&release_json("v0.2.0", false, false, &ALL, "https"), "0.1.0").unwrap().unwrap();
        assert_eq!(rel.version, "0.2.0");
        assert!(rel.installer_url.ends_with("DesktopCompanions-Setup-0.2.0.exe"));
        assert!(rel.manifest_url.ends_with(".exe.manifest"));
        assert!(rel.sig_url.ends_with(".exe.manifest.sig"));
    }

    #[test]
    fn parse_rejects_old_draft_prerelease_incomplete() {
        let p = |json: String, cur: &str| parse_release(&json, cur).unwrap();
        assert_eq!(p(release_json("v0.2.0", false, false, &ALL, "https"), "0.2.0"), None, "same version");
        assert_eq!(p(release_json("v0.2.0", false, false, &ALL, "https"), "0.3.0"), None, "downgrade");
        assert_eq!(p(release_json("v0.2.0", true, false, &ALL, "https"), "0.1.0"), None, "draft");
        assert_eq!(p(release_json("v0.2.0", false, true, &ALL, "https"), "0.1.0"), None, "prerelease");
        assert_eq!(p(release_json("v0.2.0", false, false, &ALL[..2], "https"), "0.1.0"), None, "no sig");
        assert!(parse_release(&release_json("v0.2.0", false, false, &ALL, "http"), "0.1.0").is_err(), "http");
        assert!(parse_release("{not json", "0.1.0").is_err());
        assert!(parse_release(r#"{"assets":[]}"#, "0.1.0").is_err(), "no tag");
    }

    #[test]
    fn ready_rejects_path_versions() {
        let dir = Path::new("C:/x");
        assert!(Ready::at(dir, "../../evil").is_err());
        assert!(Ready::at(dir, "1.0.0/../../a").is_err());
        let r = Ready::at(dir, "1.0.0").unwrap();
        assert!(r.manifest().to_string_lossy().ends_with("DesktopCompanions-Setup-1.0.0.release"));
        assert!(r.sig().to_string_lossy().ends_with("DesktopCompanions-Setup-1.0.0.release.sig"));
    }

    #[test]
    fn launch_refuses_and_deletes_tampered_installer() {
        let dir = std::env::temp_dir().join(format!("dc-upd-launch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (key, pubkey) = keypair(1);
        let bytes = b"setup".to_vec();
        let manifest = manifest_for("2.0.0", &bytes);
        let sig = sign(&key, NAMESPACE, manifest.as_bytes());
        let ready = Ready::at(&dir, "2.0.0").unwrap();
        store(&ready, &bytes, &manifest, &sig).unwrap();
        std::fs::write(&ready.installer, b"swapped").unwrap();
        assert!(launch_with(&ready, true, &pubkey).is_err());
        assert!(!ready.installer.exists(), "a file that fails the check is deleted, never run");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cache_roundtrip_and_tamper() {
        let dir = std::env::temp_dir().join(format!("dc-upd-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (key, pubkey) = keypair(1);
        let pkg = b"installer".to_vec();
        let manifest = manifest_for("1.0.0", &pkg);
        let sig = sign(&key, NAMESPACE, manifest.as_bytes());
        let ready = Ready::at(&dir, "1.0.0").unwrap();
        store(&ready, &pkg, &manifest, &sig).unwrap();
        assert_eq!(pending_version(&dir).as_deref(), Some("1.0.0"));
        assert!(cached_with(&dir, "1.0.0", &pubkey).is_some());
        // Swap the installer on disk: rejected and deleted.
        std::fs::write(&ready.installer, b"evil").unwrap();
        assert!(cached_with(&dir, "1.0.0", &pubkey).is_none());
        assert!(!ready.installer.exists());
        assert_eq!(pending_version(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
