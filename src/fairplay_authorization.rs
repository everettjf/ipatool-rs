//! Portable authorization for current-format FairPlay licenses.

use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail, ensure};
use ipatool_authorization::{MAX_STATE_BYTES, Problem, Snapshot};
use zeroize::Zeroizing;

use crate::{
    application::operation::{self, Stage},
    fairplay_current::{self, RecoveredLicense, state::DecodedSidb},
    fairplay_recovery_output::open_private_file,
};

const MAGIC: &[u8; 8] = b"IPATFPA1";
const FILE_NAME: &str = "authorization.fpauth";
const MAX_EXPORT_BYTES: usize = 15 + 2 * (4 + MAX_STATE_BYTES);

#[derive(Clone, Copy, Debug)]
pub enum AuthorizationProblem {
    Missing,
    Invalid,
    NoMatch,
    Ambiguous,
    Exists,
    Unsupported,
}

impl std::fmt::Display for AuthorizationProblem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Missing => "No saved FairPlay authorization. Export it on the Mac signed in to the App Store.",
            Self::Invalid => "FairPlay authorization could not be read or authenticated.",
            Self::NoMatch => "No saved FairPlay authorization matches an IPA license.",
            Self::Ambiguous => "Multiple authorization records authenticate the same IPA license with different keys.",
            Self::Exists => "FairPlay authorization already exists. Move the existing file before exporting or importing again.",
            Self::Unsupported => "FairPlay authorization files require Unix private-file permissions.",
        })
    }
}

impl std::error::Error for AuthorizationProblem {}

pub fn saved_path(state: &Path) -> PathBuf {
    state.join("fairplay").join(FILE_NAME)
}

pub fn saved_available(state: &Path) -> Result<bool> {
    match Authorization::load(&saved_path(state)) {
        Ok(_) => Ok(true),
        Err(error) if matches!(error.downcast_ref(), Some(AuthorizationProblem::Missing)) => {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn local_snapshot() -> Result<Snapshot> {
    let snapshot = match ipatool_authorization::read_local_snapshot() {
        Err(Problem::PermissionDenied) => {
            let active = operation::current();
            ipatool_authorization::request_snapshot(|| {
                active
                    .as_ref()
                    .is_some_and(|operation| operation.is_cancelled())
            })
        }
        result => result,
    };
    match snapshot {
        Err(Problem::Cancelled) => Err(operation::Cancelled.into()),
        result => Ok(result?),
    }
}

/// Export only the fixed, scoped authorization sources and their hardware binding.
pub fn export_local(path: &Path) -> Result<()> {
    export(path, false)
}

pub fn export_saved(state: &Path) -> Result<PathBuf> {
    let path = saved_path(state);
    export(&path, true)?;
    Ok(path)
}

fn export(path: &Path, create_parent: bool) -> Result<()> {
    ensure!(
        cfg!(all(target_os = "macos", target_arch = "aarch64")),
        "Local FairPlay authorization export requires an Apple Silicon Mac."
    );
    operation::stage(Stage::Collecting)?;
    let path = std::path::absolute(path)?;
    let directory = parent(&path)?;
    if create_parent {
        create_directory(directory)?;
    }
    check_directory(directory)?;
    match fs::symlink_metadata(&path) {
        Ok(_) => return Err(AuthorizationProblem::Exists.into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let snapshot = local_snapshot()?;
    let hardware = Zeroizing::new(crate::host::hardware_mac_for_interface("en0")?);
    export_snapshot(&path, &hardware, &snapshot)
}

pub fn import_saved(state: &Path, input: &Path) -> Result<PathBuf> {
    let bytes = read(input)?;
    Authorization::parse(&bytes).context(AuthorizationProblem::Invalid)?;
    let path = saved_path(state);
    let directory = parent(&path)?;
    create_directory(directory)?;
    write_export(&path, &bytes)?;
    Ok(path)
}

fn create_directory(path: &Path) -> Result<()> {
    let builder = fs::DirBuilder::new();
    #[cfg(unix)]
    let mut builder = builder;
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    match builder.create(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn parent(path: &Path) -> Result<&Path> {
    ensure!(
        path.file_name().is_some(),
        "Authorization path needs a filename."
    );
    Ok(path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new(".")))
}

fn check_owner(metadata: &fs::Metadata) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ensure!(
            metadata.uid() == unsafe { libc::geteuid() },
            "Authorization storage must be owned by the current user."
        );
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        Err(AuthorizationProblem::Unsupported.into())
    }
}

fn check_directory(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    check_owner(&metadata)?;
    ensure!(
        metadata.is_dir(),
        "Authorization directory must be a real directory."
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(
            metadata.permissions().mode() & 0o077 == 0,
            "Authorization directory must be mode 0700 or stricter."
        );
    }
    Ok(())
}

fn read(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
    if !cfg!(unix) {
        bail!(AuthorizationProblem::Unsupported);
    }
    let path = std::path::absolute(path)?;
    if fs::symlink_metadata(&path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound) {
        return Err(AuthorizationProblem::Missing.into());
    }
    (|| {
        check_directory(parent(&path)?)?;
        let file = open_private_file(&path, None, MAX_EXPORT_BYTES as u64)?;
        let metadata = file.metadata()?;
        check_owner(&metadata)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            ensure!(
                metadata.nlink() == 1,
                "Authorization file must have exactly one hard link."
            );
        }
        let mut bytes = Zeroizing::new(vec![0; metadata.len() as usize]);
        let mut file = operation::CancellableReader(file);
        file.read_exact(&mut bytes)?;
        let mut extra = Zeroizing::new([0u8; 1]);
        ensure!(
            file.read(extra.as_mut_slice())? == 0,
            "Authorization file length changed while reading."
        );
        Ok(bytes)
    })()
    .context(AuthorizationProblem::Invalid)
}

fn write_export(path: &Path, bytes: &[u8]) -> Result<()> {
    let path = std::path::absolute(path)?;
    let directory = parent(&path)?;
    check_directory(directory)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary
            .as_file()
            .set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    operation::publish(|| {
        match temporary.persist_noclobber(&path) {
            Ok(_) => {}
            Err(error) if error.error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(AuthorizationProblem::Exists.into());
            }
            Err(error) => return Err(error.error.into()),
        }
        Ok(())
    })
    .context("Publish a new private FairPlay authorization file")
}

fn export_snapshot(path: &Path, hardware: &[u8; 6], snapshot: &Snapshot) -> Result<()> {
    let mut containers: Vec<&[u8]> = Vec::new();
    for file in &snapshot.files {
        if !containers.contains(&file.bytes.as_slice()) {
            containers.push(&file.bytes);
        }
    }
    ensure!(
        (1..=2).contains(&containers.len()),
        "Invalid authorization database count."
    );
    let mut bytes = Zeroizing::new(Vec::with_capacity(
        15 + containers
            .iter()
            .map(|container| 4 + container.len())
            .sum::<usize>(),
    ));
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(hardware);
    bytes.push(containers.len() as u8);
    for container in containers {
        ensure!(
            container.len() <= MAX_STATE_BYTES,
            "Authorization database exceeds its size limit."
        );
        bytes.extend_from_slice(&(container.len() as u32).to_le_bytes());
        bytes.extend_from_slice(container);
    }
    Authorization::parse(&bytes).context(AuthorizationProblem::Invalid)?;
    write_export(path, &bytes)
}

pub(crate) struct Authorization {
    hardware: Zeroizing<[u8; 6]>,
    databases: Vec<DecodedSidb>,
}

impl Authorization {
    pub(crate) fn load(path: &Path) -> Result<Self> {
        Self::parse(&read(path)?).context(AuthorizationProblem::Invalid)
    }

    fn parse(bytes: &[u8]) -> Result<Self> {
        let bytes = bytes
            .strip_prefix(MAGIC)
            .context("Unknown authorization format.")?;
        let (hardware, bytes) = bytes
            .split_first_chunk::<6>()
            .context("Missing hardware binding.")?;
        let (&count, mut remainder) = bytes.split_first().context("Missing database count.")?;
        ensure!(
            (1..=2).contains(&count),
            "Invalid authorization database count."
        );
        let mut databases = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let (size, rest) = remainder
                .split_first_chunk::<4>()
                .context("Missing database length.")?;
            let size = u32::from_le_bytes(*size) as usize;
            ensure!(
                size <= MAX_STATE_BYTES,
                "Authorization database exceeds its size limit."
            );
            let (container, rest) = rest
                .split_at_checked(size)
                .context("Truncated authorization database.")?;
            databases.push(fairplay_current::state::decode(container, hardware)?);
            remainder = rest;
        }
        ensure!(
            remainder.is_empty(),
            "Unexpected data after the authorization databases."
        );
        Ok(Self {
            hardware: Zeroizing::new(*hardware),
            databases,
        })
    }

    pub(crate) fn license(&self, sinf: &[u8]) -> Result<RecoveredLicense> {
        let mut matched: Option<RecoveredLicense> = None;
        for database in &self.databases {
            operation::check()?;
            let recovered =
                fairplay_current::recover_license(database, self.hardware.as_slice(), sinf);
            let candidate = match recovered {
                Ok(candidate) => candidate,
                Err(error) if operation::is_cancellation(&error) => return Err(error),
                Err(_) => continue,
            };
            if let Some(previous) = &matched {
                if previous.logical_key != candidate.logical_key {
                    bail!(AuthorizationProblem::Ambiguous);
                }
            } else {
                matched = Some(candidate);
            }
        }
        matched.ok_or_else(|| AuthorizationProblem::NoMatch.into())
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use ipatool_authorization::{Source, StateFile};
    use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

    use super::*;
    use crate::{
        application::fairplay::{FairPlayRequest, execute_in},
        fairplay_decrypt::tests::pre_encryption_fixture,
        fairplay_ipa::{decrypt_ipa_with_authorization, tests::supf_records},
        fairplay_supf::PAGE_BYTES,
    };

    #[derive(serde::Deserialize)]
    struct Control {
        container: Vec<u8>,
        hardware: [u8; 6],
        sinf: Vec<u8>,
        trap_sinf: Vec<u8>,
    }

    fn controls() -> Vec<Control> {
        #[derive(serde::Deserialize)]
        struct Fixture {
            controls: Vec<Control>,
        }
        serde_json::from_str::<Fixture>(include_str!(
            "../tests/fixtures/fairplay-current-recovery-public-vectors.json"
        ))
        .unwrap()
        .controls
    }

    fn private_tempdir() -> tempfile::TempDir {
        tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir()
            .unwrap()
    }

    fn snapshot(containers: &[&[u8]]) -> Snapshot {
        Snapshot::checked(
            Source::ALL
                .into_iter()
                .zip(containers)
                .map(|(source, container)| StateFile {
                    source,
                    bytes: Zeroizing::new(container.to_vec()),
                })
                .collect(),
        )
        .unwrap()
    }

    fn make_ipa(path: &Path, licenses: &[(&[u8], [u8; 16])]) -> Vec<(String, Vec<u8>)> {
        let mut writer = ZipWriter::new(fs::File::create(path).unwrap());
        let mut plaintexts = Vec::new();
        for (index, &(sinf, key)) in licenses.iter().enumerate() {
            let name = format!("App{index}");
            let root = format!("Payload/{name}.app");
            let image_path = format!("{root}/{name}");
            let (encrypted, records, plaintext) = pre_encryption_fixture(key);
            for (member, bytes) in [
                (image_path.clone(), encrypted.as_slice()),
                (format!("{root}/SC_Info/{name}.sinf"), sinf),
                (
                    format!("{root}/SC_Info/{name}.v5.supf"),
                    &supf_records(&records),
                ),
            ] {
                writer
                    .start_file(member, SimpleFileOptions::default())
                    .unwrap();
                writer.write_all(bytes).unwrap();
            }
            plaintexts.push((image_path, plaintext));
        }
        writer.finish().unwrap();
        plaintexts
    }

    fn reference_licenses(controls: &[Control]) -> Vec<(&[u8], [u8; 16])> {
        controls
            .iter()
            .map(|control| {
                let recovered =
                    fairplay_current::recover(&control.container, &control.hardware, &control.sinf)
                        .unwrap();
                let key = crate::fairplay_key::CurrentSinfModel::parse(&recovered.model)
                    .unwrap()
                    .logical_key(&control.sinf)
                    .unwrap();
                (control.sinf.as_slice(), key)
            })
            .collect()
    }

    #[test]
    #[ignore = "writes synthetic assets for a native desktop test run"]
    fn write_desktop_authorization_fixture() {
        use std::os::unix::fs::DirBuilderExt;

        let output = PathBuf::from(std::env::var_os("IPATOOL_GUI_FIXTURE_OUTPUT").unwrap());
        assert!(output.is_absolute());
        fs::DirBuilder::new().mode(0o700).create(&output).unwrap();
        let controls = controls();
        let (first, second) = (&controls[0], &controls[1]);
        assert_eq!(first.hardware, second.hardware);
        export_snapshot(
            &output.join("authorization.fpauth"),
            &first.hardware,
            &snapshot(&[&first.container, &second.container]),
        )
        .unwrap();
        make_ipa(
            &output.join("encrypted.ipa"),
            &reference_licenses(&controls),
        );
    }

    #[test]
    fn offline_authorization_prepares_without_an_app_and_decrypts_independent_licenses() {
        let directory = private_tempdir();
        let source = directory.path().join("exported.fpauth");
        let controls = controls();
        let first = &controls[0];
        let second = &controls[1];
        assert_eq!(first.hardware, second.hardware);
        export_snapshot(
            &source,
            &first.hardware,
            &snapshot(&[&first.container, &second.container]),
        )
        .unwrap();
        assert_eq!(
            fs::metadata(&source).unwrap().permissions().mode() & 0o777,
            0o600
        );

        let state = private_tempdir();
        execute_in(
            FairPlayRequest::PrepareAuthorization {
                import: Some(source),
            },
            state.path(),
        )
        .unwrap();
        assert!(saved_available(state.path()).unwrap());
        assert!(!state.path().join("fairplay-models").exists());

        let input = directory.path().join("sample.ipa");
        let expected = make_ipa(&input, &reference_licenses(&controls));
        let original = fs::read(&input).unwrap();
        let outcome = execute_in(
            FairPlayRequest::DecryptSaved {
                input: input.clone(),
                output: None,
                report: None,
            },
            state.path(),
        )
        .unwrap();
        assert_eq!(outcome.artifacts.len(), 2);
        let mut output =
            ZipArchive::new(fs::File::open(&outcome.artifacts[0].path).unwrap()).unwrap();
        for (member, plaintext) in expected {
            let mut image = Vec::new();
            output
                .by_name(&member)
                .unwrap()
                .read_to_end(&mut image)
                .unwrap();
            assert_eq!(&image[48..52], &[0; 4]);
            assert_eq!(&image[PAGE_BYTES..3 * PAGE_BYTES], plaintext);
        }
        let report: serde_json::Value =
            serde_json::from_reader(fs::File::open(&outcome.artifacts[1].path).unwrap()).unwrap();
        assert_eq!(report["plaintext_verified"], true);
        assert_eq!(report["encrypted_image_count"], 2);
        for license in report["licenses"].as_array().unwrap() {
            assert_eq!(license["oracle"]["state_origin"], "offline-authorization");
        }
        assert_eq!(fs::read(input).unwrap(), original);
    }

    #[test]
    fn offline_authorization_rejects_bad_exports_and_mismatched_ipa_without_writes() {
        let directory = private_tempdir();
        let auth = directory.path().join("authorization.fpauth");
        let control = controls().remove(0);
        let snapshot = snapshot(&[&control.container, &control.container]);
        export_snapshot(&auth, &control.hardware, &snapshot).unwrap();
        let original = fs::read(&auth).unwrap();
        assert_eq!(original[14], 1, "identical databases are saved once");
        assert!(export_snapshot(&auth, &control.hardware, &snapshot).is_err());
        assert_eq!(fs::read(&auth).unwrap(), original);
        let mut tampered = original.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert!(Authorization::parse(&tampered).is_err());
        assert!(Authorization::parse(&original[..original.len() - 1]).is_err());
        let alias = directory.path().join("alias.fpauth");
        symlink(&auth, &alias).unwrap();
        assert!(Authorization::load(&alias).is_err());
        fs::set_permissions(&auth, fs::Permissions::from_mode(0o644)).unwrap();
        assert!(Authorization::load(&auth).is_err());
        fs::set_permissions(&auth, fs::Permissions::from_mode(0o600)).unwrap();

        let input = directory.path().join("mismatch.ipa");
        let output = directory.path().join("decrypted.ipa");
        let report = directory.path().join("decrypted.json");
        make_ipa(&input, &[(&control.trap_sinf, [0; 16])]);
        let encrypted = fs::read(&input).unwrap();
        let error = decrypt_ipa_with_authorization(&input, &output, &auth, Some(&report), false)
            .unwrap_err();
        assert!(matches!(
            error.downcast_ref(),
            Some(AuthorizationProblem::NoMatch)
        ));
        assert!(!output.exists() && !report.exists());
        assert_eq!(fs::read(input).unwrap(), encrypted);
    }
}
