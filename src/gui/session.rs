//! Worker-side desktop session. GPUI never owns credential or protocol objects.

use anyhow::{Context, Result};
use ipatool_rs::{
    Platform,
    application::{
        account,
        context::{ApplicationContext, SharedCredentials},
        download, fairplay,
        library::{self, AppIdentity},
        operation::Operation,
        tasks::{Artifact, ArtifactKind, JobOutcome, JobRequest},
    },
    credentials::Account,
    store_download_product::ListVersionsOutput,
    store_login::LoginInput,
    store_owned::OwnedAppsOutput,
    testflight::{BetaApp, BetaBuild, Client as TestFlightClient},
};
use std::{
    path::PathBuf,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};
use zeroize::Zeroizing;

#[derive(Clone)]
pub struct AccountView {
    pub email: String,
    pub name: String,
    pub country: String,
}

pub enum TestFlightAction {
    Refresh,
    Import {
        context: PathBuf,
        profile: Option<PathBuf>,
    },
    Unlock(Zeroizing<String>),
    Revoke,
    Builds {
        bundle_identifier: String,
        tester_identity: String,
    },
}

pub enum TestFlightResponse {
    Catalog(Option<TestFlightCatalog>),
    Builds(Vec<BetaBuild>),
}

pub struct TestFlightCatalog {
    pub tester_identity: String,
    pub apps: Result<Vec<BetaApp>>,
}

/// Front-end services are replaceable in controller tests. The native
/// implementation remains the same shared application layer used by the CLI.
pub trait DesktopSession: Send + Sync {
    fn authorization_status(&self) -> ipatool_authorization::Status {
        ipatool_authorization::Status::Unsupported
    }
    fn register_authorization(&self) -> Result<ipatool_authorization::Status> {
        anyhow::bail!(ipatool_authorization::Problem::Unsupported)
    }
    fn remove_authorization(&self) -> Result<ipatool_authorization::Status> {
        anyhow::bail!(ipatool_authorization::Problem::Unsupported)
    }
    fn open_authorization_settings(&self) -> Result<()> {
        anyhow::bail!(ipatool_authorization::Problem::Unsupported)
    }
    fn has_saved_fairplay_authorization(&self) -> Result<bool> {
        Ok(false)
    }
    fn is_fixture(&self) -> bool {
        false
    }
    fn directory(&self) -> &std::path::Path;
    fn catalog(
        &self,
        query: &ipatool_rs::application::catalog::Query,
    ) -> Result<Vec<ipatool_rs::App>>;
    fn generation(&self) -> u64;
    fn account_identity(&self) -> Option<String>;
    fn prepare_login_resources(&self) -> Result<()> {
        Ok(())
    }
    fn load(&self, force_file: bool, passphrase: Option<String>) -> Result<Option<AccountView>>;
    fn login(
        &self,
        input: LoginInput,
        force_file: bool,
        passphrase: Option<String>,
    ) -> Result<AccountView>;
    fn revoke(&self) -> Result<()>;
    fn purchases(&self, page: usize, platform: Option<Platform>) -> Result<OwnedAppsOutput>;
    fn versions(&self, identity: &AppIdentity) -> Result<ListVersionsOutput>;
    fn version_metadata(
        &self,
        identity: &AppIdentity,
        version: &str,
    ) -> Result<ipatool_rs::ipa_metadata::VersionMetadata>;
    fn testflight(&self, action: TestFlightAction) -> Result<TestFlightResponse>;
    fn execute(
        &self,
        request: JobRequest,
        generation: u64,
        operation: &Operation,
    ) -> Result<JobOutcome>;
}

impl AccountView {
    fn from_account(account: &Account) -> Self {
        Self {
            email: account.email.clone(),
            name: account.name.trim().to_owned(),
            country: ipatool_rs::storefront::country_code_from_storefront(&account.store_front)
                .unwrap_or("Unknown")
                .to_owned(),
        }
    }
}

pub struct Session {
    pub directory: PathBuf,
    context: Mutex<Option<ApplicationContext>>,
    generation: AtomicU64,
    file_store: AtomicBool,
    identity: Mutex<Option<String>>,
    testflight_store: Mutex<Option<SharedCredentials>>,
}

impl Session {
    pub fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            context: Mutex::new(None),
            generation: AtomicU64::new(0),
            file_store: AtomicBool::new(false),
            identity: Mutex::new(None),
            testflight_store: Mutex::new(None),
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    fn fingerprint(account: &Account) -> String {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        for field in [
            &account.directory_services_id,
            &account.email.to_ascii_lowercase(),
            &account.store_front,
        ] {
            hash.update((field.len() as u64).to_be_bytes());
            hash.update(field.as_bytes());
        }
        format!("{:x}", hash.finalize())
    }

    pub fn account_identity(&self) -> Option<String> {
        self.identity
            .lock()
            .ok()
            .and_then(|identity| identity.clone())
    }

    fn configured(
        &self,
        force_file: bool,
        passphrase: Option<String>,
    ) -> Result<ApplicationContext> {
        ApplicationContext::configured(&self.directory, true, force_file, passphrase)
    }

    pub fn context(&self) -> Result<ApplicationContext> {
        self.context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))?
            .clone()
            .context("load or sign in to an account before continuing")
    }

    pub fn load(
        &self,
        force_file: bool,
        passphrase: Option<String>,
    ) -> Result<Option<AccountView>> {
        let context = self.configured(force_file, passphrase)?;
        self.file_store.store(force_file, Ordering::Release);
        let account = context.accounts().load_optional()?;
        *self
            .identity
            .lock()
            .map_err(|_| anyhow::anyhow!("account identity lock failed"))? =
            account.as_ref().map(Self::fingerprint);
        *self
            .context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))? = Some(context);
        self.generation.fetch_add(1, Ordering::AcqRel);
        Ok(account.as_ref().map(AccountView::from_account))
    }

    pub fn login(
        &self,
        input: LoginInput,
        force_file: bool,
        passphrase: Option<String>,
    ) -> Result<AccountView> {
        // Reuse an explicitly unlocked store during a verification challenge.
        let existing = self
            .context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))?
            .clone();
        let context = match existing {
            Some(context)
                if self.file_store.load(Ordering::Acquire) == force_file
                    && passphrase.is_none() =>
            {
                context
            }
            _ => self.configured(force_file, passphrase)?,
        };
        self.file_store.store(force_file, Ordering::Release);
        let result = account::login_native(&context, input);
        *self
            .context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))? = Some(context);
        let account = result?;
        *self
            .identity
            .lock()
            .map_err(|_| anyhow::anyhow!("account identity lock failed"))? =
            Some(Self::fingerprint(&account));
        self.generation.fetch_add(1, Ordering::AcqRel);
        Ok(AccountView::from_account(&account))
    }

    pub fn revoke(&self) -> Result<()> {
        self.context()?.accounts().revoke()?;
        self.generation.fetch_add(1, Ordering::AcqRel);
        *self
            .identity
            .lock()
            .map_err(|_| anyhow::anyhow!("account identity lock failed"))? = None;
        *self
            .context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))? = None;
        Ok(())
    }

    pub fn purchases(&self, page: usize, platform: Option<Platform>) -> Result<OwnedAppsOutput> {
        library::purchases(&self.context()?, page, 25, platform)
    }

    pub fn versions(&self, identity: &AppIdentity) -> Result<ListVersionsOutput> {
        library::versions(&self.context()?, identity)
    }

    pub fn version_metadata(
        &self,
        identity: &AppIdentity,
        version: &str,
    ) -> Result<ipatool_rs::ipa_metadata::VersionMetadata> {
        library::version_metadata(&self.context()?, identity, version)
    }

    fn testflight_credentials(&self) -> Result<SharedCredentials> {
        if let Some(store) = self
            .testflight_store
            .lock()
            .map_err(|_| anyhow::anyhow!("TestFlight credential store lock failed"))?
            .clone()
        {
            return Ok(store);
        }
        let context = self
            .context
            .lock()
            .map_err(|_| anyhow::anyhow!("account session lock failed"))?
            .clone();
        context
            .map_or_else(|| self.configured(cfg!(target_os = "windows"), None), Ok)
            .map(|context| context.credentials)
    }

    fn testflight_client(&self, tester_identity: &str) -> Result<TestFlightClient> {
        let credentials = self.testflight_credentials()?;
        let client = TestFlightClient::load_optional(credentials.as_ref())?
            .context("import a TestFlight session before continuing")?;
        anyhow::ensure!(
            client.tester_identity() == tester_identity,
            "the TestFlight account changed"
        );
        Ok(client)
    }

    fn testflight_catalog(client: Option<TestFlightClient>) -> TestFlightResponse {
        TestFlightResponse::Catalog(client.map(|client| TestFlightCatalog {
            tester_identity: client.tester_identity(),
            apps: client.list(),
        }))
    }

    pub fn execute(
        &self,
        request: JobRequest,
        generation: u64,
        operation: &Operation,
    ) -> Result<JobOutcome> {
        if matches!(request, JobRequest::Download(_)) && generation != self.generation() {
            return Err(account::AccountChanged.into());
        }
        operation.run(|| match request {
            JobRequest::Download(request) => {
                let context = self.context()?;
                let account = context.accounts().load()?;
                if self.account_identity().as_deref() != Some(Self::fingerprint(&account).as_str()) {
                    return Err(account::AccountChanged.into());
                }
                let country = ipatool_rs::storefront::country_code_from_storefront(&account.store_front)?;
                ipatool_rs::application::operation::stage(ipatool_rs::application::operation::Stage::Metadata)?;
                ipatool_rs::application::catalog::lookup_for_account(&ipatool_rs::CatalogClient::new()?, request.app_id, request.bundle_identifier.as_deref(), country, request.platform)?;
                let result = download::download(&context, request)?;
                let mut artifacts = vec![Artifact { kind: ArtifactKind::Package, path: result.output }];
                if let Some(path) = result.decrypted_output { artifacts.push(Artifact { kind: ArtifactKind::DecryptedIpa, path }); }
                if let Some(path) = result.report { artifacts.push(Artifact { kind: ArtifactKind::Report, path }); }
                if let Some(path) = result.fairplay_capture { artifacts.push(Artifact { kind: ArtifactKind::Capture, path }); }
                Ok(JobOutcome { summary: "Package downloaded, processed, and published. An account entitlement was required.".into(), artifacts, details: None })
            }
            JobRequest::TestFlightDownload { bundle_identifier, build_id, tester_identity, output } => {
                let client = self.testflight_client(&tester_identity)?;
                let result = client.download(&bundle_identifier, Some(build_id), &output)?;
                Ok(JobOutcome {
                    summary: "Encrypted TestFlight IPA downloaded.".into(),
                    artifacts: vec![Artifact { kind: ArtifactKind::Package, path: result.output }],
                    details: None,
                })
            }
            JobRequest::FairPlay(request) => fairplay::execute_in(request, &self.directory),
        })
    }
}

impl DesktopSession for Session {
    fn authorization_status(&self) -> ipatool_authorization::Status {
        ipatool_authorization::status()
    }
    fn register_authorization(&self) -> Result<ipatool_authorization::Status> {
        Ok(ipatool_authorization::register()?)
    }
    fn remove_authorization(&self) -> Result<ipatool_authorization::Status> {
        Ok(ipatool_authorization::unregister()?)
    }
    fn open_authorization_settings(&self) -> Result<()> {
        Ok(ipatool_authorization::open_settings()?)
    }
    fn has_saved_fairplay_authorization(&self) -> Result<bool> {
        ipatool_rs::fairplay_authorization::saved_available(&self.directory)
    }
    fn catalog(
        &self,
        query: &ipatool_rs::application::catalog::Query,
    ) -> Result<Vec<ipatool_rs::App>> {
        query.execute()
    }
    fn directory(&self) -> &std::path::Path {
        &self.directory
    }
    fn generation(&self) -> u64 {
        Session::generation(self)
    }
    fn account_identity(&self) -> Option<String> {
        Session::account_identity(self)
    }
    fn prepare_login_resources(&self) -> Result<()> {
        ipatool_rs::sap_assets::SapAssetBundle::load_or_download().map(|_| ())
    }
    fn load(&self, force_file: bool, passphrase: Option<String>) -> Result<Option<AccountView>> {
        Session::load(self, force_file, passphrase)
    }
    fn login(
        &self,
        input: LoginInput,
        force_file: bool,
        passphrase: Option<String>,
    ) -> Result<AccountView> {
        Session::login(self, input, force_file, passphrase)
    }
    fn revoke(&self) -> Result<()> {
        Session::revoke(self)
    }
    fn purchases(&self, page: usize, platform: Option<Platform>) -> Result<OwnedAppsOutput> {
        Session::purchases(self, page, platform)
    }
    fn versions(&self, identity: &AppIdentity) -> Result<ListVersionsOutput> {
        Session::versions(self, identity)
    }
    fn version_metadata(
        &self,
        identity: &AppIdentity,
        version: &str,
    ) -> Result<ipatool_rs::ipa_metadata::VersionMetadata> {
        Session::version_metadata(self, identity, version)
    }
    fn testflight(&self, action: TestFlightAction) -> Result<TestFlightResponse> {
        match action {
            TestFlightAction::Unlock(passphrase) => {
                let credentials = self
                    .configured(true, Some(passphrase.to_string()))?
                    .credentials;
                let client = TestFlightClient::load_optional(credentials.as_ref())?;
                *self
                    .testflight_store
                    .lock()
                    .map_err(|_| anyhow::anyhow!("TestFlight credential store lock failed"))? =
                    Some(credentials);
                Ok(Self::testflight_catalog(client))
            }
            TestFlightAction::Builds {
                bundle_identifier,
                tester_identity,
            } => {
                let client = self.testflight_client(&tester_identity)?;
                Ok(TestFlightResponse::Builds(
                    client.builds(&bundle_identifier)?,
                ))
            }
            TestFlightAction::Refresh => {
                let credentials = self.testflight_credentials()?;
                Ok(Self::testflight_catalog(TestFlightClient::load_optional(
                    credentials.as_ref(),
                )?))
            }
            TestFlightAction::Import { context, profile } => {
                let credentials = self.testflight_credentials()?;
                TestFlightClient::import(credentials.as_ref(), &context, profile.as_deref())?;
                Ok(Self::testflight_catalog(TestFlightClient::load_optional(
                    credentials.as_ref(),
                )?))
            }
            TestFlightAction::Revoke => {
                TestFlightClient::revoke(self.testflight_credentials()?.as_ref())?;
                Ok(TestFlightResponse::Catalog(None))
            }
        }
    }
    fn execute(
        &self,
        request: JobRequest,
        generation: u64,
        operation: &Operation,
    ) -> Result<JobOutcome> {
        Session::execute(self, request, generation, operation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ipatool_rs::credentials::{CredentialStore, CredentialUnlockRequired, KBSYNC_CACHE_KEY};

    #[test]
    fn testflight_download_rejects_a_different_tester_and_revocation_preserves_the_store_account() {
        let directory = tempfile::tempdir().unwrap();
        let session = Session::new(directory.path().to_path_buf());
        session
            .load(true, Some("fixture-passphrase".into()))
            .unwrap();
        let context = session.context().unwrap();
        context.accounts().save(&Account::default()).unwrap();
        let export = directory.path().join("synthetic-testflight.json");
        std::fs::write(
            &export,
            serde_json::to_vec(&serde_json::json!({
                "accountId": "fixture-tester",
                "sessionId": "fixture-session",
                "dsid": "42",
                "udid": "000102030405060708090a0b0c0d0e0f10111213",
                "headers": {
                    "X-Apple-AMD-M": "fixture-machine",
                    "X-Apple-Store-Front": "143441"
                }
            }))
            .unwrap(),
        )
        .unwrap();
        TestFlightClient::import(context.credentials.as_ref(), &export, None).unwrap();
        let output = directory.path().join("selected.ipa");
        let error = session
            .execute(
                JobRequest::TestFlightDownload {
                    bundle_identifier: "invalid.example.fixture".into(),
                    build_id: 80,
                    tester_identity: "previous-tester".into(),
                    output: output.clone(),
                },
                session.generation(),
                &Operation::default(),
            )
            .unwrap_err();
        assert_eq!(error.to_string(), "the TestFlight account changed");
        assert!(!output.exists());
        assert!(matches!(
            session.testflight(TestFlightAction::Revoke).unwrap(),
            TestFlightResponse::Catalog(None)
        ));
        assert!(
            TestFlightClient::load_optional(context.credentials.as_ref())
                .unwrap()
                .is_none()
        );
        assert!(context.accounts().load_optional().unwrap().is_some());
    }

    #[test]
    fn encrypted_store_unlock_is_instance_scoped_and_wrong_unlock_does_not_replace_it() {
        let directory = tempfile::tempdir().unwrap();
        let context = ApplicationContext::configured(
            directory.path(),
            false,
            true,
            Some("fixture-store-passphrase".into()),
        )
        .unwrap();
        let mut account = Account::default();
        account.email = "fixture@example.invalid".into();
        account.name = "Fixture Account".into();
        account.store_front = "143441".into();
        account.password_token = "fixture-token".into();
        context.accounts().save(&account).unwrap();
        let session = Session::new(directory.path().to_path_buf());
        assert!(
            session
                .load(true, None)
                .err()
                .unwrap()
                .is::<CredentialUnlockRequired>()
        );
        let summary = session
            .load(true, Some("fixture-store-passphrase".into()))
            .unwrap()
            .unwrap();
        assert_eq!(summary.country, "US");
        assert_eq!(summary.name, "Fixture Account");
        let generation = session.generation();
        assert!(
            session
                .load(true, Some("wrong-fixture-passphrase".into()))
                .is_err()
        );
        assert_eq!(session.generation(), generation);
        assert_eq!(
            session.context().unwrap().accounts().load().unwrap().email,
            account.email
        );
    }

    #[test]
    fn revoke_removes_only_saved_credentials_and_does_not_delete_artifacts() {
        let directory = tempfile::tempdir().unwrap();
        let context = ApplicationContext::configured(
            directory.path(),
            false,
            true,
            Some("fixture-store-passphrase".into()),
        )
        .unwrap();
        context.accounts().save(&Account::default()).unwrap();
        context
            .credentials
            .set(KBSYNC_CACHE_KEY, b"fixture-cache")
            .unwrap();
        let output = directory.path().join("fixture.ipa");
        std::fs::write(&output, b"fixture-package").unwrap();
        let session = Session::new(directory.path().to_path_buf());
        session
            .load(true, Some("fixture-store-passphrase".into()))
            .unwrap();
        session.revoke().unwrap();
        assert!(session.context().is_err());
        assert!(context.accounts().load_optional().unwrap().is_none());
        assert!(context.credentials.get(KBSYNC_CACHE_KEY).unwrap().is_none());
        assert_eq!(std::fs::read(output).unwrap(), b"fixture-package");
    }

    #[test]
    fn changed_account_generation_rejects_download_before_credentials_or_network_access() {
        let directory = tempfile::tempdir().unwrap();
        let session = Session::new(directory.path().to_path_buf());
        let request = JobRequest::Download(download::DownloadRequest {
            app_id: Some(42),
            ..Default::default()
        });
        let error = session
            .execute(request, 1, &Operation::default())
            .unwrap_err();
        assert!(error.to_string().contains("account changed"));
        assert_eq!(std::fs::read_dir(directory.path()).unwrap().count(), 0);
    }

    #[test]
    fn externally_replaced_account_or_storefront_is_rejected_before_network_access() {
        let directory = tempfile::tempdir().unwrap();
        let context = ApplicationContext::configured(
            directory.path(),
            false,
            true,
            Some("fixture-passphrase".into()),
        )
        .unwrap();
        let mut account = Account::default();
        account.email = "fixture@example.invalid".into();
        account.directory_services_id = "123".into();
        account.store_front = "143441".into();
        context.accounts().save(&account).unwrap();
        let session = Session::new(directory.path().to_path_buf());
        session
            .load(true, Some("fixture-passphrase".into()))
            .unwrap();
        let generation = session.generation();
        for (email, storefront) in [
            ("other@example.invalid", "143441"),
            ("fixture@example.invalid", "143444"),
        ] {
            account.email = email.into();
            account.store_front = storefront.into();
            context.accounts().save(&account).unwrap();
            let error = session
                .execute(
                    JobRequest::Download(download::DownloadRequest {
                        app_id: Some(42),
                        ..Default::default()
                    }),
                    generation,
                    &Operation::default(),
                )
                .unwrap_err();
            assert!(error.to_string().contains("account changed"));
            assert_eq!(generation, session.generation());
        }
    }
}
