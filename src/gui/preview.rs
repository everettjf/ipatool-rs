//! Opt-in native UI fixtures. Compiled only with `gui-test`; never use Apple services.

use super::session::{
    AccountView, DesktopSession, TestFlightAction, TestFlightCatalog, TestFlightResponse,
};
use anyhow::{Context, Result, bail};
use ipatool_rs::{
    App, Platform,
    application::{
        catalog::Query,
        fairplay::FairPlayRequest,
        library::AppIdentity,
        operation::{self, Operation, Progress, Stage},
        tasks::{Artifact, ArtifactKind, JobOutcome, JobRequest},
    },
    credentials::CredentialUnlockRequired,
    ipa_metadata::VersionMetadata,
    store_download_product::ListVersionsOutput,
    store_login::{AuthCodeRequired, LoginInput},
    store_owned::OwnedAppsOutput,
    testflight::{BetaApp, BetaBuild},
};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

pub(super) const MARKER: &str = ".ipatool-gui-fixtures";

/// Require both an explicit test-build opt-in and an independently created
/// marker. A misspelled fixture configuration must never fall back to Apple.
pub(super) fn from_environment(directory: &Path) -> Result<Option<Arc<dyn DesktopSession>>> {
    let Some(mode) = std::env::var_os("IPATOOL_GUI_PREVIEW") else {
        return Ok(None);
    };
    if mode != "fixtures" || std::fs::read(directory.join(MARKER))? != b"local-only\n" {
        bail!(
            "fixture preview requires IPATOOL_GUI_PREVIEW=fixtures and a local-only state marker"
        );
    }
    Ok(Some(Arc::new(PreviewSession::new(
        directory.to_path_buf(),
    )?)))
}

struct PreviewSession {
    directory: PathBuf,
    generation: AtomicU64,
    authenticated: AtomicBool,
    expired_once: AtomicBool,
    testflight: FixtureTestFlight,
}

impl PreviewSession {
    fn new(directory: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(directory.join("fixture-output"))?;
        Ok(Self {
            directory,
            generation: AtomicU64::new(0),
            authenticated: AtomicBool::new(false),
            expired_once: AtomicBool::new(false),
            testflight: FixtureTestFlight::default(),
        })
    }

    fn account(&self) -> AccountView {
        self.authenticated.store(true, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        AccountView {
            email: "fixture@example.invalid".into(),
            name: "Fixture Account".into(),
            country: "US".into(),
        }
    }

    fn apps(page: usize) -> Vec<App> {
        (0..25)
            .map(|offset| {
                let number = (page.saturating_sub(1)) * 25 + offset + 1;
                App {
                    id: 400_000 + number as i64,
                    name: format!("Fixture Application {number:03}"),
                    bundle_id: format!("invalid.example.fixture.app{number:03}"),
                    version: "1.2.3".into(),
                    platforms: Some(vec![Platform::Iphone, Platform::Macos]),
                    ..Default::default()
                }
            })
            .collect()
    }

    fn wait(milliseconds: u64) -> Result<()> {
        for _ in 0..milliseconds.div_ceil(100) {
            operation::check()?;
            std::thread::sleep(Duration::from_millis(100));
        }
        operation::check()
    }
}

impl DesktopSession for PreviewSession {
    fn is_fixture(&self) -> bool {
        true
    }
    fn has_saved_fairplay_authorization(&self) -> Result<bool> {
        ipatool_rs::fairplay_authorization::saved_available(&self.directory)
    }
    fn directory(&self) -> &Path {
        &self.directory
    }
    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
    fn account_identity(&self) -> Option<String> {
        self.authenticated
            .load(Ordering::SeqCst)
            .then(|| "fixture-account-and-storefront".into())
    }
    fn catalog(&self, _: &Query) -> Result<Vec<App>> {
        Self::wait(400)?;
        Ok(Self::apps(1))
    }
    fn load(&self, force_file: bool, passphrase: Option<String>) -> Result<Option<AccountView>> {
        Self::wait(1000)?;
        if force_file && passphrase.as_deref() != Some("fixture-store-passphrase") {
            return Err(CredentialUnlockRequired.into());
        }
        Ok(Some(self.account()))
    }
    fn login(&self, input: LoginInput, _: bool, _: Option<String>) -> Result<AccountView> {
        Self::wait(1000)?;
        if input.email != "fixture@example.invalid" || input.password != "fixture-password" {
            bail!("Apple authentication failed: fixture credentials required");
        }
        if input.auth_code != "123456" {
            return Err(AuthCodeRequired.into());
        }
        Ok(self.account())
    }
    fn revoke(&self) -> Result<()> {
        Self::wait(3000)?;
        self.authenticated.store(false, Ordering::SeqCst);
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn purchases(&self, page: usize, _: Option<Platform>) -> Result<OwnedAppsOutput> {
        Self::wait(1500)?;
        Ok(OwnedAppsOutput {
            count: 25,
            total_count: 150,
            page,
            apps: Self::apps(page),
        })
    }
    fn versions(&self, _: &AppIdentity) -> Result<ListVersionsOutput> {
        Self::wait(1500)?;
        Ok(ListVersionsOutput {
            external_version_identifiers: (100..120).map(|id| id.to_string()).collect(),
            latest_external_version_id: "119".into(),
        })
    }
    fn version_metadata(&self, _: &AppIdentity, _: &str) -> Result<VersionMetadata> {
        Self::wait(1000)?;
        Ok(VersionMetadata {
            display_version: "1.2.3 (fixture)".into(),
            release_date: "2026-10-28T00:00:00Z".into(),
        })
    }
    fn testflight(&self, action: TestFlightAction) -> Result<TestFlightResponse> {
        self.testflight.run(action)
    }
    fn execute(
        &self,
        request: JobRequest,
        generation: u64,
        operation: &Operation,
    ) -> Result<JobOutcome> {
        operation.run(|| match request {
            JobRequest::Download(request) => {
                if !self.authenticated.load(Ordering::SeqCst) || generation != self.generation() { return Err(ipatool_rs::store_purchase::PasswordTokenExpired.into()); }
                if request.external_version_id == "100" && !self.expired_once.swap(true, Ordering::SeqCst) { return Err(ipatool_rs::store_purchase::PasswordTokenExpired.into()); }
                for completed in 0..=200 {
                    operation.check()?;
                    operation.report(Progress { stage: Stage::Downloading, completed, total: Some(200) });
                    Self::wait(100)?;
                }
                let directory = tempfile::Builder::new().prefix("fixture-job-").tempdir_in(self.directory.join("fixture-output"))?;
                let path = directory.path().join("fixture.ipa");
                let encrypted = self.directory.join("fixture-input/encrypted.ipa");
                let summary = if encrypted.is_file() {
                    operation::publish(|| Ok(std::fs::copy(&encrypted, &path)?))?;
                    "Synthetic encrypted IPA downloaded."
                } else {
                    operation::publish(|| write_fixture_package(&path))?;
                    "Fixture ZIP published. It is synthetic and contains no encrypted account package."
                };
                let _ = directory.keep();
                Ok(JobOutcome { summary: summary.into(), artifacts: vec![Artifact { kind: ArtifactKind::Package, path }], details: None })
            }
            JobRequest::TestFlightDownload { bundle_identifier, build_id, tester_identity, output } => self.testflight.download(&bundle_identifier, build_id, &tester_identity, output),
            JobRequest::FairPlay(request @ FairPlayRequest::Inspect { .. }) => ipatool_rs::application::fairplay::execute(request),
            JobRequest::FairPlay(FairPlayRequest::PrepareAuthorization { import }) => {
                let fixture_export = self.directory.join("fixture-input/authorization.fpauth");
                ipatool_rs::application::fairplay::execute_in(
                    FairPlayRequest::PrepareAuthorization { import: Some(import.unwrap_or(fixture_export)) },
                    &self.directory,
                )
            }
            JobRequest::FairPlay(request @ FairPlayRequest::DecryptSaved { .. }) => {
                ipatool_rs::application::fairplay::execute_in(request, &self.directory)
            }
            JobRequest::FairPlay(_) => bail!("fixture preview does not run private FairPlay processing"),
        })
    }
}

#[derive(Default)]
pub(super) struct FixtureTestFlight(AtomicBool);

impl FixtureTestFlight {
    pub(super) const EXPORT: &[u8] = b"synthetic-testflight-session\n";
    pub(super) const BUNDLE: &str = "invalid.example.fixture";
    const TESTER: &str = "fixture-testflight-tester";

    pub(super) fn run(&self, action: TestFlightAction) -> Result<TestFlightResponse> {
        match action {
            TestFlightAction::Import { context, profile } => {
                anyhow::ensure!(
                    profile.is_none()
                        && std::fs::metadata(&context)?.len() == Self::EXPORT.len() as u64
                        && std::fs::read(context)? == Self::EXPORT,
                    "choose the synthetic TestFlight export"
                );
                self.0.store(true, Ordering::SeqCst);
            }
            TestFlightAction::Unlock(passphrase) => {
                anyhow::ensure!(
                    passphrase.as_str() == "fixture-store-passphrase",
                    "use the fixture passphrase"
                );
            }
            TestFlightAction::Refresh => {}
            TestFlightAction::Revoke => self.0.store(false, Ordering::SeqCst),
            TestFlightAction::Builds {
                bundle_identifier,
                tester_identity,
            } => {
                self.check(&bundle_identifier, &tester_identity)?;
                return Ok(TestFlightResponse::Builds(
                    [(81, "12"), (80, "11")]
                        .into_iter()
                        .map(|(id, build_number)| BetaBuild {
                            id,
                            version: Some("1.2.0".into()),
                            build_number: Some(build_number.into()),
                            expires_at: None,
                        })
                        .collect(),
                ));
            }
        }
        Ok(TestFlightResponse::Catalog(
            self.0.load(Ordering::SeqCst).then(|| TestFlightCatalog {
                tester_identity: Self::TESTER.into(),
                apps: Ok(vec![BetaApp {
                    id: 42,
                    bundle_identifier: Self::BUNDLE.into(),
                    name: Some("Fixture Beta".into()),
                }]),
            }),
        ))
    }

    fn check(&self, bundle: &str, tester: &str) -> Result<()> {
        anyhow::ensure!(
            self.0.load(Ordering::SeqCst) && bundle == Self::BUNDLE && tester == Self::TESTER,
            "the fixture TestFlight session or beta is unavailable"
        );
        Ok(())
    }

    pub(super) fn download(
        &self,
        bundle: &str,
        build: u64,
        tester: &str,
        output: PathBuf,
    ) -> Result<JobOutcome> {
        self.check(bundle, tester)?;
        anyhow::ensure!(matches!(build, 80 | 81), "the fixture build is unavailable");
        operation::publish(|| write_fixture_package(&output))?;
        Ok(JobOutcome {
            summary: "Synthetic TestFlight IPA saved.".into(),
            artifacts: vec![Artifact {
                kind: ArtifactKind::Package,
                path: output,
            }],
            details: None,
        })
    }
}

fn write_fixture_package(path: &Path) -> Result<()> {
    let mut temporary =
        tempfile::NamedTempFile::new_in(path.parent().context("fixture path has no parent")?)?;
    {
        let mut zip = zip::ZipWriter::new(temporary.as_file_mut());
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("Payload/Fixture.app/Info.plist", options)?;
        zip.write_all(br#"<plist version="1.0"><dict><key>CFBundleExecutable</key><string>Fixture</string><key>CFBundleIdentifier</key><string>invalid.example.fixture</string></dict></plist>"#)?;
        zip.start_file("Payload/Fixture.app/Fixture", options)?;
        // A synthetic arm64 Mach-O header with no load commands or encryption.
        for value in [0xfeedfacf_u32, 0x0100000c, 0, 2, 0, 0, 0, 0] {
            zip.write_all(&value.to_le_bytes())?;
        }
        zip.finish()?;
    }
    temporary.as_file().sync_all()?;
    temporary
        .persist_noclobber(path)
        .map_err(|error| error.error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_package_is_synthetic_and_never_replaces_an_existing_output() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("fixture.ipa");
        write_fixture_package(&path).unwrap();
        let before = std::fs::read(&path).unwrap();
        assert_eq!(
            zip::ZipArchive::new(std::io::Cursor::new(&before))
                .unwrap()
                .len(),
            2
        );
        assert!(write_fixture_package(&path).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
