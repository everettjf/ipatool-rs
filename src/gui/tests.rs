//! Controller integration fixtures. These never open credentials or contact Apple.

use super::{
    AccountView, AppIdentity, ArtifactKind, CatalogApp, DesktopFrame, DesktopSession,
    DesktopWindow, DownloadRequest, JobRequest, Journal, LoginInput, Mode, Operation, Page,
    Platform, Progress, Stage, TaskRecord, TaskState, appearance,
};
use super::{
    preview::FixtureTestFlight,
    session::{TestFlightAction, TestFlightResponse},
};
use anyhow::Result;
use gpui::{AppContext, Entity, IntoElement, TestAppContext, VisualTestContext};
use gpui_component::{Root, WindowExt};
use ipatool_rs::{
    application::tasks::{Artifact, JobOutcome},
    ipa_metadata::VersionMetadata,
    store_download_product::ListVersionsOutput,
    store_owned::OwnedAppsOutput,
};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
    sync::{Arc, Mutex},
    time::Duration,
};

struct FixtureSession {
    directory: PathBuf,
    generation: AtomicU64,
    login_calls: Mutex<Vec<(bool, bool)>>,
    login_preparations: AtomicU64,
    fail_next_login_preparation: AtomicBool,
    purchases: Mutex<Vec<(usize, Option<Platform>)>>,
    catalogs: Mutex<Vec<ipatool_rs::application::catalog::Query>>,
    account_country: Mutex<String>,
    jobs: Mutex<Vec<JobRequest>>,
    expire_next_job: AtomicBool,
    exported_authorization_ready: AtomicBool,
    authorization: Mutex<ipatool_authorization::Status>,
    authorization_calls: Mutex<Vec<&'static str>>,
    authorization_denied: AtomicBool,
    export_requires_approval: AtomicBool,
    testflight: FixtureTestFlight,
}

impl FixtureSession {
    fn new(directory: PathBuf) -> Self {
        Self {
            directory,
            generation: AtomicU64::new(1),
            login_calls: Mutex::new(Vec::new()),
            login_preparations: AtomicU64::new(0),
            fail_next_login_preparation: AtomicBool::new(false),
            purchases: Mutex::new(Vec::new()),
            catalogs: Mutex::new(Vec::new()),
            account_country: Mutex::new("US".into()),
            jobs: Mutex::new(Vec::new()),
            expire_next_job: AtomicBool::new(false),
            exported_authorization_ready: AtomicBool::new(false),
            authorization: Mutex::new(ipatool_authorization::Status::Unsupported),
            authorization_calls: Mutex::new(Vec::new()),
            authorization_denied: AtomicBool::new(false),
            export_requires_approval: AtomicBool::new(false),
            testflight: FixtureTestFlight::default(),
        }
    }
    fn account() -> AccountView {
        AccountView {
            email: "fixture@example.invalid".into(),
            name: "Fixture Account".into(),
            country: "US".into(),
        }
    }
    fn app() -> CatalogApp {
        CatalogApp {
            id: 42,
            name: "Fixture App".into(),
            bundle_id: "invalid.example.fixture".into(),
            version: "1.2.3".into(),
            ..Default::default()
        }
    }

    fn account_view(&self) -> AccountView {
        let mut account = Self::account();
        account.country = self.account_country.lock().unwrap().clone();
        account
    }
}

impl DesktopSession for FixtureSession {
    fn authorization_status(&self) -> ipatool_authorization::Status {
        *self.authorization.lock().unwrap()
    }
    fn register_authorization(&self) -> Result<ipatool_authorization::Status> {
        self.authorization_calls.lock().unwrap().push("register");
        if self.authorization_denied.load(Ordering::SeqCst) {
            anyhow::bail!(ipatool_authorization::Problem::PermissionDenied);
        }
        *self.authorization.lock().unwrap() = ipatool_authorization::Status::RequiresApproval;
        Ok(ipatool_authorization::Status::RequiresApproval)
    }
    fn remove_authorization(&self) -> Result<ipatool_authorization::Status> {
        self.authorization_calls.lock().unwrap().push("remove");
        *self.authorization.lock().unwrap() = ipatool_authorization::Status::NotRegistered;
        Ok(ipatool_authorization::Status::NotRegistered)
    }
    fn open_authorization_settings(&self) -> Result<()> {
        self.authorization_calls.lock().unwrap().push("settings");
        Ok(())
    }
    fn has_saved_fairplay_authorization(&self) -> Result<bool> {
        Ok(self.exported_authorization_ready.load(Ordering::SeqCst))
    }
    fn catalog(&self, query: &ipatool_rs::application::catalog::Query) -> Result<Vec<CatalogApp>> {
        self.catalogs.lock().unwrap().push(query.clone());
        let mut app = Self::app();
        app.id = if query.term == "second" { 2 } else { 1 };
        app.name = query.term.clone();
        Ok(vec![app])
    }
    fn directory(&self) -> &Path {
        &self.directory
    }
    fn generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }
    fn account_identity(&self) -> Option<String> {
        Some("fixture-account-and-storefront".into())
    }
    fn prepare_login_resources(&self) -> Result<()> {
        self.login_preparations.fetch_add(1, Ordering::SeqCst);
        if self
            .fail_next_login_preparation
            .swap(false, Ordering::SeqCst)
        {
            anyhow::bail!("fixture resource preparation failed");
        }
        Ok(())
    }
    fn load(&self, force_file: bool, passphrase: Option<String>) -> Result<Option<AccountView>> {
        if force_file && passphrase.as_deref() != Some("fixture-store-passphrase") {
            return Err(ipatool_rs::credentials::CredentialUnlockRequired.into());
        }
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(Some(self.account_view()))
    }
    fn login(&self, input: LoginInput, _: bool, _: Option<String>) -> Result<AccountView> {
        self.login_calls.lock().unwrap().push((
            input.password == "fixture-password",
            input.auth_code == "123456",
        ));
        if input.auth_code.is_empty() {
            return Err(ipatool_rs::store_login::AuthCodeRequired.into());
        }
        assert_eq!(input.auth_code, "123456");
        assert_eq!(input.password, "fixture-password");
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(self.account_view())
    }
    fn revoke(&self) -> Result<()> {
        self.generation.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
    fn purchases(&self, page: usize, platform: Option<Platform>) -> Result<OwnedAppsOutput> {
        self.purchases.lock().unwrap().push((page, platform));
        Ok(OwnedAppsOutput {
            count: 1,
            total_count: 50,
            page,
            apps: vec![Self::app()],
        })
    }
    fn versions(&self, _: &AppIdentity) -> Result<ListVersionsOutput> {
        Ok(ListVersionsOutput {
            external_version_identifiers: vec!["100".into(), "101".into()],
            latest_external_version_id: "101".into(),
        })
    }
    fn version_metadata(&self, _: &AppIdentity, _: &str) -> Result<VersionMetadata> {
        Ok(VersionMetadata {
            display_version: "1.2.3".into(),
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
        if let JobRequest::TestFlightDownload {
            bundle_identifier,
            build_id,
            tester_identity,
            output,
        } = &request
        {
            self.jobs.lock().unwrap().push(request.clone());
            return operation.run(|| {
                self.testflight.download(
                    bundle_identifier,
                    *build_id,
                    tester_identity,
                    output.clone(),
                )
            });
        }
        if matches!(request, JobRequest::Download(_)) {
            assert_eq!(generation, self.generation());
        }
        use super::FairPlayRequest;
        let export = matches!(
            request,
            JobRequest::FairPlay(FairPlayRequest::PrepareAuthorization { import: None })
        );
        let prepare = matches!(
            request,
            JobRequest::FairPlay(FairPlayRequest::PrepareAuthorization { .. })
        );
        let managed_setup = matches!(request, JobRequest::FairPlay(FairPlayRequest::Setup(_)));
        let saved = matches!(
            request,
            JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved { .. })
        );
        self.jobs.lock().unwrap().push(request);
        if export
            && self.export_requires_approval.load(Ordering::SeqCst)
            && self.authorization_status() != ipatool_authorization::Status::Enabled
        {
            return Err(ipatool_authorization::Problem::ApprovalRequired.into());
        }
        if prepare {
            self.exported_authorization_ready
                .store(true, Ordering::SeqCst);
            return Ok(JobOutcome {
                summary: "Synthetic authorization saved".into(),
                artifacts: vec![Artifact {
                    kind: ArtifactKind::Authorization,
                    path: self.directory.join("fairplay/authorization.fpauth"),
                }],
                details: None,
            });
        }
        if managed_setup {
            return Ok(JobOutcome {
                summary: "Synthetic preparation finished".into(),
                artifacts: vec![Artifact {
                    kind: ArtifactKind::Model,
                    path: self.directory.join("fairplay-models/fixture/model.bin"),
                }],
                details: None,
            });
        }
        if saved && !self.exported_authorization_ready.load(Ordering::SeqCst) {
            return Err(ipatool_rs::fairplay_authorization::AuthorizationProblem::Missing.into());
        }
        if self.expire_next_job.swap(false, Ordering::SeqCst) {
            return Err(ipatool_rs::store_purchase::PasswordTokenExpired.into());
        }
        operation.run(|| {
            operation.report(Progress {
                stage: Stage::Downloading,
                completed: 64,
                total: Some(128),
            });
            Ok(JobOutcome {
                summary: "Fixture processing completed".into(),
                artifacts: vec![Artifact {
                    kind: if saved {
                        ArtifactKind::DecryptedIpa
                    } else {
                        ArtifactKind::Package
                    },
                    path: self.directory.join(if saved {
                        "fixture.decrypted.ipa"
                    } else {
                        "fixture.ipa"
                    }),
                }],
                details: None,
            })
        })
    }
}

#[gpui::test]
fn testflight_downloads_the_selected_build_without_an_app_store_login(cx: &mut TestAppContext) {
    let (directory, view, session, mut visual) = setup(cx);
    let export = directory.path().join("fixture.json");
    std::fs::write(&export, FixtureTestFlight::EXPORT).unwrap();
    let size = gpui::size(gpui::px(900.), gpui::px(650.));
    visual.simulate_resize(size);
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        cx.draw(Default::default(), size, |window, _| {
            window.root::<Root>().unwrap().unwrap().into_any_element()
        });
        let bounds = cx
            .debug_bounds(selector)
            .expect("TestFlight control was painted");
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
    };
    click(&mut visual, "nav-TestFlight");
    let app_store = visual.debug_bounds("nav-App Store").unwrap();
    let testflight = visual.debug_bounds("nav-TestFlight").unwrap();
    let library = visual.debug_bounds("nav-Library").unwrap();
    assert!(app_store.origin.y < testflight.origin.y && testflight.origin.y < library.origin.y);
    visual.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(this.page == Page::TestFlight && this.account.is_none());
            // GPUI's test platform does not implement the native open dialog.
            this.testflight_export_selected(export, false, cx);
        });
    });
    visual.run_until_parked();
    click(&mut visual, "tf-download-80");
    assert!(cx.did_prompt_for_new_path());
    let output = directory.path().join("selected.ipa");
    cx.simulate_new_path_selection(|_| Some(output.clone()));
    visual.run_until_parked();
    assert!(output.is_file());
    visual.update(|_, cx| {
        let desktop = view.read(cx);
        assert!(desktop.page == Page::Downloads);
        let task = &desktop.journal.tasks[0];
        assert_eq!(task.state, TaskState::Succeeded);
        assert_eq!(task.outcome.as_ref().unwrap().artifacts[0].path, output);
    });
    assert!(matches!(session.jobs.lock().unwrap().as_slice(),
        [JobRequest::TestFlightDownload {bundle_identifier, build_id: 80, output: path, ..}]
            if bundle_identifier == FixtureTestFlight::BUNDLE && path == &output
    ));
    assert!(session.login_calls.lock().unwrap().is_empty());
    click(&mut visual, "nav-TestFlight");
    click(&mut visual, "tf-remove-session");
    assert!(matches!(
        session.testflight(TestFlightAction::Refresh).unwrap(),
        TestFlightResponse::Catalog(None)
    ));
    visual.update(|_, cx| {
        assert!(!view.read(cx).testflight.has_session());
    });
    assert!(output.is_file());
}

fn setup(
    cx: &mut TestAppContext,
) -> (
    tempfile::TempDir,
    Entity<DesktopWindow>,
    Arc<FixtureSession>,
    VisualTestContext,
) {
    setup_with_history(cx, None)
}

fn setup_with_history(
    cx: &mut TestAppContext,
    history: Option<Journal>,
) -> (
    tempfile::TempDir,
    Entity<DesktopWindow>,
    Arc<FixtureSession>,
    VisualTestContext,
) {
    let directory = tempfile::tempdir().unwrap();
    if let Some(history) = history {
        history
            .save(&directory.path().join("desktop-tasks.json"))
            .unwrap();
    }
    let session = Arc::new(FixtureSession::new(directory.path().to_path_buf()));
    cx.update(|cx| {
        gpui_component::init(cx);
        appearance::configure(cx);
    });
    let mut desktop = None;
    let window = cx.add_window(|window, cx| {
        let view = cx.new(|cx| DesktopWindow::new(directory.path().to_path_buf(), window, cx));
        super::desktop_shortcuts(&view, window, cx);
        view.update(cx, |this, _| {
            this.session = session.clone();
            this.preferences.auto_decrypt = false;
        });
        desktop = Some(view.clone());
        let root = cx.entity();
        let frame = cx.new(|cx| DesktopFrame {
            _subscriptions: vec![
                cx.observe(&root, |_, _, cx| cx.notify()),
                cx.observe(&view, |_, _, cx| cx.notify()),
            ],
            view,
        });
        Root::new(frame, window, cx)
    });
    let mut visual = VisualTestContext::from_window(window.into(), cx);
    visual.run_until_parked();
    // Keep no test-global environment or credential configuration.
    visual.update(|_, _| {});
    (directory, desktop.unwrap(), session, visual)
}

#[gpui::test]
fn testflight_reloads_after_the_app_store_credential_store_is_opened(cx: &mut TestAppContext) {
    let (directory, view, session, mut visual) = setup(cx);
    visual.update(|_, cx| {
        view.update(cx, |this, cx| this.open_testflight(cx));
    });
    visual.run_until_parked();
    visual.update(|_, cx| assert!(!view.read(cx).testflight.has_session()));

    let export = directory.path().join("fixture.json");
    std::fs::write(&export, FixtureTestFlight::EXPORT).unwrap();
    session
        .testflight(TestFlightAction::Import {
            context: export,
            profile: None,
        })
        .unwrap();

    visual.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.force_file = false;
            this.submit_account(true, window, cx);
        });
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        let desktop = view.read(cx);
        assert!(desktop.page == Page::TestFlight);
        assert!(desktop.account.is_some());
        assert!(desktop.testflight.has_session());
    });
}

#[gpui::test]
fn startup_selects_ios_over_saved_mac_preferences_without_changing_saved_jobs(
    cx: &mut TestAppContext,
) {
    let (directory, _view, _session, mut cx) = setup(cx);
    let preferences = super::Preferences {
        platform: Platform::Macos,
        country: "CN".into(),
        output_directory: Some(directory.path().join("output")),
        auto_decrypt: false,
        ..Default::default()
    };
    let path = directory.path().join("desktop-preferences.json");
    preferences.save(&path).unwrap();
    Journal {
        tasks: vec![TaskRecord::new(
            1,
            "Saved Mac download".into(),
            JobRequest::Download(DownloadRequest {
                platform: Some(Platform::Macos),
                ..Default::default()
            }),
            1,
        )],
    }
    .save(&directory.path().join("desktop-tasks.json"))
    .unwrap();
    cx.update(|window, cx| {
        let restarted = cx.new(|cx| DesktopWindow::new(directory.path().to_path_buf(), window, cx));
        restarted.update(cx, |this, cx| {
            assert_eq!(this.platform, Platform::Iphone);
            assert_eq!(this.library_platform, Platform::Iphone);
            assert_eq!(this.library_result_platform, Platform::Iphone);
            assert_eq!(this.selected_country(cx), "CN");
            assert_eq!(
                this.preferences.output_directory,
                preferences.output_directory
            );
            assert!(!this.preferences.auto_decrypt);
            assert!(this.active.is_none());
            assert!(matches!(
                &this.journal.tasks[0].request,
                JobRequest::Download(request) if request.platform == Some(Platform::Macos)
            ));
            this.set_platform(Platform::Macos, cx);
            assert_eq!(this.platform, Platform::Macos);
        });
    });
    assert_eq!(
        super::Preferences::load(&path).unwrap().platform,
        Platform::Macos
    );
}

#[gpui::test]
fn sidebar_footer_actions_remain_usable_in_narrow_and_collapsed_windows(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    for (width, height, expanded) in [
        (900., 650., true),
        (1240., 820., true),
        (1240., 820., false),
    ] {
        cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
        cx.update(|_, cx| {
            view.update(cx, |this, cx| {
                this.sidebar_visible = expanded;
                cx.notify();
            });
        });
        for selector in ["shell-account", "shell-settings"] {
            cx.draw(
                Default::default(),
                gpui::size(gpui::px(width), gpui::px(height)),
                |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
            );
            let bounds = cx
                .debug_bounds(selector)
                .expect("footer action was painted");
            assert!(bounds.origin.x >= gpui::px(0.) && bounds.right() <= gpui::px(width));
            assert!(bounds.origin.y >= gpui::px(0.) && bounds.bottom() <= gpui::px(height));
            cx.simulate_click(bounds.center(), Default::default());
            cx.run_until_parked();
            cx.update(|window, cx| assert!(window.has_active_dialog(cx)));
            assert!(session.login_calls.lock().unwrap().is_empty());
            cx.simulate_keystrokes("escape");
            cx.update(|window, cx| assert!(!window.has_active_dialog(cx)));
        }
        if width >= 1000. {
            for expected in [!expanded, expanded] {
                cx.draw(
                    Default::default(),
                    gpui::size(gpui::px(width), gpui::px(height)),
                    |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
                );
                let toggle = cx.debug_bounds("shell-toggle").expect("toggle was painted");
                cx.simulate_click(toggle.center(), Default::default());
                cx.run_until_parked();
                cx.update(|_, cx| {
                    view.update(cx, |this, _| assert_eq!(this.sidebar_visible, expected));
                });
            }
        }
    }
}

#[gpui::test]
fn narrow_application_details_keep_the_final_actions_reachable(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    for (width, height) in [(900., 650.), (1240., 820.)] {
        for page in [Page::Explore, Page::Library] {
            cx.simulate_resize(gpui::size(gpui::px(width), gpui::px(height)));
            cx.update(|_, cx| {
                view.update(cx, |this, cx| {
                    this.page = page;
                    this.account = Some(FixtureSession::account());
                    this.apps = vec![FixtureSession::app()];
                    this.selected = Some(0);
                    this.library_apps = vec![FixtureSession::app()];
                    this.library_selected = Some(0);
                    this.details_scroll.set_offset(Default::default());
                    this.query = Some(
                        ipatool_rs::application::catalog::Query::new(
                            Mode::Search,
                            "Fixture",
                            "US",
                            Platform::Macos,
                        )
                        .unwrap(),
                    );
                    cx.notify();
                })
            });
            cx.draw(
                Default::default(),
                gpui::size(gpui::px(width), gpui::px(height)),
                |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
            );
            cx.update(|_, cx| {
                view.update(cx, |this, _| {
                    assert!(this.details_scroll.max_offset().height > gpui::px(0.));
                    this.details_scroll.set_offset(gpui::point(
                        gpui::px(0.),
                        -this.details_scroll.max_offset().height,
                    ));
                })
            });
            cx.draw(
                Default::default(),
                gpui::size(gpui::px(width), gpui::px(height)),
                |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
            );
            let last = cx
                .debug_bounds("details-final-actions")
                .expect("detail actions were painted");
            cx.update(|_, cx| {
                view.update(cx, |this, _| {
                    assert!(
                        last.bottom() <= this.details_scroll.bounds().bottom(),
                        "actions: {last:?}, scroll: {:?}",
                        this.details_scroll
                    );
                    assert!(
                        this.details_scroll.bounds().bottom() <= gpui::px(height),
                        "scroll viewport extends outside window: {:?}",
                        this.details_scroll.bounds()
                    );
                })
            });
        }
    }
}

#[gpui::test]
fn narrow_download_keeps_its_action_visible_with_versions_and_an_error(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.open_download(
                FixtureSession::app(),
                Platform::Macos,
                "GB".into(),
                window,
                cx,
            );
            let form = this.download_form.as_mut().unwrap();
            form.versions = (100..300).map(|id| id.to_string()).collect();
            form.error =
                Some("Choose an existing absolute output directory before continuing.".into());
        })
    });
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    let bounds = cx
        .debug_bounds("download-footer-submit")
        .expect("download action was painted");
    assert!(bounds.top() >= gpui::px(0.));
    assert!(bounds.bottom() <= gpui::px(650.), "{bounds:?}");
    assert!(bounds.size.height > gpui::px(20.));
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn narrow_account_error_keeps_both_footer_actions_inside_the_window(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.force_file = true;
            this.submit_account(false, window, cx);
            assert!(this.account_form.error.is_some());
        })
    });
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    for selector in ["account-footer-cancel", "account-footer-submit"] {
        let bounds = cx
            .debug_bounds(selector)
            .expect("account action was painted");
        assert!(bounds.top() >= gpui::px(0.));
        assert!(bounds.bottom() <= gpui::px(650.), "{selector}: {bounds:?}");
        assert!(bounds.size.height > gpui::px(20.));
    }
    assert!(session.login_calls.lock().unwrap().is_empty());
}

#[gpui::test]
fn first_time_authorization_exports_then_decrypts_on_the_same_page(cx: &mut TestAppContext) {
    let (directory, view, session, mut cx) = setup(cx);
    let ipa = directory.path().join("fixture.ipa");
    std::fs::write(&ipa, b"fixture").unwrap();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_decryption_workflow(None, window, cx);
        });
    });
    let size = gpui::size(gpui::px(900.), gpui::px(650.));
    cx.run_until_parked();
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(session.jobs.lock().unwrap().is_empty());
    assert!(session.authorization_calls.lock().unwrap().is_empty());
    assert!(cx.debug_bounds("fairplay-import-authorization").is_none());
    let submit = cx.debug_bounds("fairplay-submit").unwrap();
    cx.simulate_click(submit.center(), Default::default());
    cx.run_until_parked();
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(cx.debug_bounds("fairplay-choose-ipa").is_some());
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.page == Page::FairPlay);
            assert_eq!(this.workflow_task().unwrap().state, TaskState::Succeeded);
            this.set_workflow_ipa(ipa.clone(), window, cx);
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let decrypt = cx.debug_bounds("fairplay-submit").unwrap();
    cx.simulate_click(decrypt.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(this.page == Page::FairPlay);
            let task = this.workflow_task().unwrap();
            assert_eq!(task.state, TaskState::Succeeded);
            assert_eq!(
                task.outcome.as_ref().unwrap().artifacts[0].kind,
                ArtifactKind::DecryptedIpa
            );
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(cx.debug_bounds("fairplay-workflow-result").is_some());
    assert!(cx.debug_bounds("fairplay-choose-ipa").is_some());
    assert!(matches!(session.jobs.lock().unwrap().as_slice(), [
        JobRequest::FairPlay(super::FairPlayRequest::PrepareAuthorization { import: None }),
        JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved { input, .. }),
    ] if input == &ipa));
}

#[gpui::test]
fn permissions_keep_the_selected_ipa_until_export_succeeds(cx: &mut TestAppContext) {
    use ipatool_authorization::Status;
    let (directory, view, session, mut cx) = setup(cx);
    let ipa = directory.path().join("fixture.ipa");
    std::fs::write(&ipa, b"fixture").unwrap();
    *session.authorization.lock().unwrap() = Status::NotRegistered;
    session
        .export_requires_approval
        .store(true, Ordering::SeqCst);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.prepare_ipa_decryption(ipa.clone(), None, window, cx);
        });
    });
    cx.run_until_parked();
    let size = gpui::size(gpui::px(900.), gpui::px(650.));
    for selector in [
        "fairplay-submit",
        "fairplay-allow-access",
        "fairplay-open-settings",
    ] {
        cx.draw(Default::default(), size, |window, _| {
            window.root::<Root>().unwrap().unwrap().into_any_element()
        });
        let button = cx.debug_bounds(selector).unwrap();
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
    }
    assert_eq!(
        *session.authorization_calls.lock().unwrap(),
        ["register", "settings"]
    );
    assert_eq!(session.jobs.lock().unwrap().len(), 1);
    *session.authorization.lock().unwrap() = Status::Enabled;
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(matches!(this.fair.saved_authorization, Some(Ok(false))));
            this.refresh_authorization(cx);
        });
    });
    cx.run_until_parked();
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let export = cx.debug_bounds("fairplay-submit").unwrap();
    cx.simulate_click(export.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(this.page == Page::FairPlay);
            assert!(matches!(this.fair.saved_authorization, Some(Ok(true))));
            assert_eq!(this.fair.workflow_ipa, ipa);
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let decrypt = cx.debug_bounds("fairplay-submit").unwrap();
    cx.simulate_click(decrypt.center(), Default::default());
    cx.run_until_parked();
    assert!(matches!(session.jobs.lock().unwrap().last(),
        Some(JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved { input, .. })) if input == &ipa));
}

#[gpui::test]
fn authorization_import_has_a_separate_advanced_action_and_restores_its_file(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let authorization = directory.path().join("fixture.fpauth");
    std::fs::write(&authorization, b"fixture").unwrap();
    let size = gpui::size(gpui::px(1000.), gpui::px(800.));
    cx.simulate_resize(size);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_decryption_workflow(None, window, cx)
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let advanced = cx.debug_bounds("fairplay-advanced-options").unwrap();
    cx.simulate_click(advanced.center(), Default::default());
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.fair.advanced);
            this.fair.authorization_file.update(cx, |field, cx| {
                field.set_value(authorization.to_string_lossy().into_owned(), window, cx);
            });
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let import = cx.debug_bounds("fairplay-import-authorization").unwrap();
    cx.simulate_click(import.center(), Default::default());
    cx.run_until_parked();
    assert!(matches!(
        session.jobs.lock().unwrap().as_slice(),
        [JobRequest::FairPlay(super::FairPlayRequest::PrepareAuthorization { import: Some(path) })]
            if path == &authorization
    ));

    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            let task = &this.journal.tasks[0];
            assert_eq!(task.state, TaskState::Succeeded);
            this.retry_task(task.id, false, window, cx);
            assert!(this.fair.advanced);
            assert_eq!(
                this.fair.authorization_file.read(cx).value().as_str(),
                authorization.to_str().unwrap()
            );
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    let advanced = cx.debug_bounds("fairplay-advanced-options").unwrap();
    cx.simulate_click(advanced.center(), Default::default());
    cx.run_until_parked();
    cx.update(|_, cx| view.update(cx, |this, _| assert!(!this.fair.advanced)));
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(cx.debug_bounds("fairplay-choose-ipa").is_some());
    assert!(matches!(
        session.jobs.lock().unwrap().as_slice(),
        [JobRequest::FairPlay(
            super::FairPlayRequest::PrepareAuthorization { import: Some(_) }
        )]
    ));
}

#[gpui::test]
fn first_time_model_wizard_reviews_before_starting_and_keeps_narrow_actions_visible(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let app = directory.path().join("Fixture.app");
    let ipa = directory.path().join("fixture.ipa");
    std::fs::create_dir(&app).unwrap();
    std::fs::write(&ipa, b"synthetic sample").unwrap();
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_setup(Some(ipa.clone()), window, cx)
        })
    });
    for step in 0..=2 {
        cx.draw(
            Default::default(),
            gpui::size(gpui::px(900.), gpui::px(650.)),
            |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
        );
        for selector in ["fairplay-submit", "fairplay-results"] {
            let bounds = cx.debug_bounds(selector).unwrap();
            assert!(bounds.top() >= gpui::px(0.) && bounds.bottom() <= gpui::px(650.));
        }
        assert!(session.jobs.lock().unwrap().is_empty());
        cx.update(|window, cx| {
            view.update(cx, |this, cx| {
                assert_eq!(this.fair.setup_step, step);
                assert!(!this.fair.advanced);
                if step == 1 {
                    this.setup_next(cx);
                    assert_eq!(
                        this.fair.setup_step, 1,
                        "missing installed app cannot advance"
                    );
                    this.notice = None;
                    this.fair.app.update(cx, |field, cx| {
                        field.set_value(app.to_string_lossy().into_owned(), window, cx)
                    });
                }
            })
        });
        let button = cx.debug_bounds("fairplay-submit").unwrap();
        cx.simulate_click(button.center(), Default::default());
    }
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.page == Page::Downloads);
            assert_eq!(this.journal.tasks.len(), 1);
            assert_eq!(this.journal.tasks[0].state, TaskState::Succeeded);
            assert!(matches!(this.fair.saved_authorization, Some(Ok(false))));
            let artifact = this.journal.tasks[0].outcome.as_ref().unwrap().artifacts[0].clone();
            this.use_fairplay_artifact(artifact.kind, artifact.path, window, cx);
            assert!(this.fair.mode == super::FairMode::Decrypt);
        })
    });
    let jobs = session.jobs.lock().unwrap();
    assert!(
        matches!(&jobs[..], [JobRequest::FairPlay(super::FairPlayRequest::Setup(request))] if request.app == app && request.ipa == ipa && request.options.existing_model.is_none() && request.options.timeout_seconds == 600)
    );
}

#[gpui::test]
fn local_authorization_needs_an_explicit_action_and_never_starts_private_preparation(
    cx: &mut TestAppContext,
) {
    use ipatool_authorization::Status;
    let (_directory, view, session, mut visual) = setup(cx);
    // A complete signed bundle can initially report NotFound. It must still
    // allow explicit registration without registering on status checks.
    *session.authorization.lock().unwrap() = Status::NotFound;
    visual.update(|window, cx| {
        view.update(cx, |this, cx| this.open_setup(None, window, cx));
    });
    visual.run_until_parked();
    assert!(session.authorization_calls.lock().unwrap().is_empty());
    assert!(session.jobs.lock().unwrap().is_empty());
    visual.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.fair.authorization, Some(Status::NotFound));
            this.change_authorization(false, cx);
            this.change_authorization(false, cx); // In-flight clicks do not duplicate registration.
        });
    });
    visual.run_until_parked();
    assert_eq!(*session.authorization_calls.lock().unwrap(), ["register"]);
    visual.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.fair.authorization, Some(Status::RequiresApproval));
            assert_eq!(this.fair.setup_step, 0);
            this.open_authorization_settings(cx);
        });
    });
    *session.authorization.lock().unwrap() = Status::Enabled;
    visual.update(|_, cx| {
        view.update(cx, |this, cx| this.refresh_authorization(cx));
    });
    visual.run_until_parked();
    assert!(session.jobs.lock().unwrap().is_empty());
    session
        .exported_authorization_ready
        .store(true, Ordering::SeqCst);
    visual.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.fair.authorization, Some(Status::Enabled));
            this.change_authorization(true, cx);
        });
    });
    visual.run_until_parked();
    assert!(session.exported_authorization_ready.load(Ordering::SeqCst));
    session.authorization_denied.store(true, Ordering::SeqCst);
    visual.update(|_, cx| {
        view.update(cx, |this, cx| this.change_authorization(false, cx));
    });
    visual.run_until_parked();
    visual.update(|_, cx| {
        view.update(cx, |this, _| {
            assert_eq!(this.fair.authorization, Some(Status::NotRegistered));
            assert!(!this.fair.authorization_busy);
            assert!(
                this.notice
                    .as_ref()
                    .unwrap()
                    .contains("macOS did not allow")
            );
        });
    });
    assert_eq!(
        *session.authorization_calls.lock().unwrap(),
        ["register", "settings", "remove", "register"]
    );
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn automatic_decryption_is_a_separate_idempotent_snapshot_and_restart_never_replays_it(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut visual) = setup(cx);
    session
        .exported_authorization_ready
        .store(true, Ordering::SeqCst);
    visual.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.preferences.auto_decrypt = true;
            this.enqueue(
                "Fixture download".into(),
                JobRequest::Download(DownloadRequest {
                    app_id: Some(42),
                    ..Default::default()
                }),
                window,
                cx,
            );
            this.preferences.auto_decrypt = false; // The queued request retains its explicit choice.
        })
    });
    visual.run_until_parked();
    let mut history = None;
    visual.update(|_, cx| {
        view.update(cx, |this, _| {
            assert_eq!(this.journal.tasks.len(), 2);
            assert_eq!(this.journal.tasks[0].state, TaskState::Succeeded);
            assert_eq!(this.journal.tasks[1].state, TaskState::Succeeded);
            assert_eq!(this.journal.tasks[1].parent_task, Some(1));
            this.queue_download_decryption(1);
            assert_eq!(this.journal.tasks.len(), 2);
            history = Some(Journal {
                tasks: this.journal.tasks.clone(),
            });
        })
    });
    let jobs = session.jobs.lock().unwrap();
    assert!(
        matches!(&jobs[..], [JobRequest::Download(_), JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved { input, output: None, report: None })] if input == &directory.path().join("fixture.ipa"))
    );
    drop(jobs);
    let (_restart_directory, restarted, restarted_session, mut restarted_cx) =
        setup_with_history(cx, history);
    restarted_cx
        .update(|_, cx| restarted.update(cx, |this, _| assert_eq!(this.journal.tasks.len(), 2)));
    assert!(restarted_session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn missing_model_keeps_download_success_and_cancellation_never_starts_a_followup(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.preferences.auto_decrypt = true;
            this.enqueue(
                "Fixture download".into(),
                JobRequest::Download(DownloadRequest::default()),
                window,
                cx,
            );
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.journal.tasks[0].state, TaskState::Succeeded);
            assert_eq!(this.journal.tasks[1].state, TaskState::Failed);
            assert_eq!(
                this.journal.tasks[1].failure.as_ref().unwrap().kind,
                super::FailureKind::ModelRequired
            );
            this.enqueue(
                "Cancelled download".into(),
                JobRequest::Download(DownloadRequest {
                    app_id: Some(7),
                    ..Default::default()
                }),
                window,
                cx,
            );
            this.cancel_task(3, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert_eq!(this.journal.tasks.len(), 3);
            assert_eq!(this.journal.tasks[2].state, TaskState::Cancelled);
        })
    });
    assert_eq!(session.jobs.lock().unwrap().len(), 3);
}

#[gpui::test]
fn automatic_choice_persists_and_pkg_or_already_decrypted_outputs_do_not_chain(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    assert!(super::Preferences::default().auto_decrypt);
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            this.toggle_auto_decrypt(cx);
            assert!(this.preferences.auto_decrypt);
            assert!(
                super::Preferences::load(&directory.path().join("desktop-preferences.json"))
                    .unwrap()
                    .auto_decrypt
            );
            for (id, extension, kind) in [
                (1, "pkg", ArtifactKind::Package),
                (2, "ipa", ArtifactKind::DecryptedIpa),
            ] {
                let mut task = TaskRecord::new(
                    id,
                    "Synthetic completed package".into(),
                    JobRequest::Download(DownloadRequest::default()),
                    1,
                );
                task.state = TaskState::Succeeded;
                task.decrypt_after_download = true;
                task.outcome = Some(JobOutcome {
                    summary: "Fixture".into(),
                    artifacts: vec![Artifact {
                        kind,
                        path: directory.path().join(format!("output.{extension}")),
                    }],
                    details: None,
                });
                this.journal.tasks.push(task);
                this.queue_download_decryption(id);
                assert_eq!(this.journal.tasks.len(), id as usize);
            }
            this.toggle_auto_decrypt(cx);
            assert!(
                !super::Preferences::load(&directory.path().join("desktop-preferences.json"))
                    .unwrap()
                    .auto_decrypt
            );
        })
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn fairplay_guided_steps_keep_actions_visible_and_navigation_never_starts_work(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    for mode in [
        super::FairMode::Inspect,
        super::FairMode::Collect,
        super::FairMode::Recover,
        super::FairMode::Decrypt,
    ] {
        cx.update(|window, cx| {
            view.update(cx, |this, cx| {
                this.page = Page::FairPlay;
                this.set_fair_mode(mode, window, cx);
                this.fair.advanced = true;
                cx.notify();
            })
        });
        cx.draw(
            Default::default(),
            gpui::size(gpui::px(900.), gpui::px(650.)),
            |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
        );
        for selector in ["fairplay-submit", "fairplay-results"] {
            let bounds = cx
                .debug_bounds(selector)
                .expect("footer action was painted");
            assert!(bounds.top() >= gpui::px(0.));
            assert!(bounds.bottom() <= gpui::px(650.), "{selector}: {bounds:?}");
            assert!(bounds.size.height > gpui::px(20.));
        }
        let results = cx.debug_bounds("fairplay-results").unwrap();
        cx.simulate_click(results.center(), Default::default());
        cx.update(|_, cx| view.update(cx, |this, _| assert!(this.page == Page::Downloads)));
    }
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.set_fair_mode(super::FairMode::Inspect, window, cx);
            this.submit_fairplay(window, cx);
            assert!(
                this.notice
                    .as_ref()
                    .is_some_and(|message| message.contains("Choose an IPA"))
            );
            assert!(this.journal.tasks.is_empty());
        })
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn narrow_fairplay_forms_keep_advanced_inputs_scrollable(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            this.page = Page::FairPlay;
            this.fair.mode = super::FairMode::Collect;
            this.fair.advanced = true;
            cx.notify();
        })
    });
    cx.run_until_parked();
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(
                this.fair_scroll.max_offset().height > gpui::px(250.),
                "scroll: {:?}",
                this.fair_scroll
            );
            assert!(this.fair_scroll.bounds().size.height > gpui::px(250.));
            this.fair_scroll.set_offset(gpui::point(
                gpui::px(0.),
                -this.fair_scroll.max_offset().height,
            ));
        })
    });
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    let last = cx
        .debug_bounds("fairplay-last-input")
        .expect("last input was painted");
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(
                last.bottom() <= this.fair_scroll.bounds().bottom(),
                "input: {last:?}, scroll: {:?}",
                this.fair_scroll
            );
        })
    });
}

#[gpui::test]
fn lifecycle_shortcut_reaches_a_focused_account_dialog(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    let operation = Operation::default();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.busy = true;
            this.account_form.operation = Some(operation.clone());
        })
    });
    let quit = if cfg!(target_os = "macos") {
        "cmd-q"
    } else {
        "ctrl-q"
    };
    cx.simulate_keystrokes(quit);
    cx.run_until_parked();
    cx.update(|_, cx| view.update(cx, |this, _| assert!(this.quit_prompt_open)));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(!this.quit_prompt_open);
            assert!(!this.quit_requested);
        })
    });
    assert!(!operation.is_cancelled());
    cx.simulate_keystrokes(quit);
    cx.run_until_parked();
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| view.update(cx, |this, _| assert!(this.quit_requested)));
    assert!(operation.is_cancelled());
}

#[gpui::test]
fn account_completion_preserves_quit_confirmation_and_pending_download(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.pending_download = Some((FixtureSession::app(), Platform::Iphone, "US".into()));
            this.open_account(window, cx);
            this.account_form.force_file = true;
            this.account_form.passphrase.update(cx, |input, cx| {
                input.set_value("fixture-store-passphrase", window, cx)
            });
            this.submit_account(true, window, cx);
            this.request_quit(window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(this.account.is_some());
            assert!(this.quit_prompt_open);
            assert!(this.account_completion_deferred);
            assert!(this.pending_download.is_some());
            assert!(this.download_form.is_none());
        })
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(!this.quit_prompt_open);
            assert!(!this.account_completion_deferred);
            assert!(!this.quit_requested);
            assert!(this.pending_download.is_none());
            assert!(this.download_form.is_some());
        })
    });
}

#[gpui::test]
fn quit_confirmation_cancels_workers_and_persists_pending_tasks(cx: &mut TestAppContext) {
    let (directory, view, session, mut cx) = setup(cx);
    let operation = Operation::default();
    let account = Operation::default();
    let library = Operation::default();
    let version = Operation::default();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            for id in 1..=3 {
                let mut task = TaskRecord::new(
                    id,
                    "Fixture pending download".into(),
                    JobRequest::Download(DownloadRequest::default()),
                    1,
                );
                task.state = match id {
                    1 => TaskState::Running,
                    2 => TaskState::Queued,
                    _ => TaskState::AwaitingInput,
                };
                this.journal.tasks.push(task);
            }
            this.active = Some((
                1,
                operation.clone(),
                Arc::new(Mutex::new(Progress {
                    stage: Stage::Downloading,
                    completed: 64,
                    total: Some(128),
                })),
            ));
            this.account_form.operation = Some(account.clone());
            this.library_operation = Some(library.clone());
            this.version_operation = Some(version.clone());
            this.request_quit(window, cx);
            assert!(!this.quit_requested);
            assert!(!operation.is_cancelled());
        })
    });
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(this.quit_requested);
            // The running job remains visible until its worker acknowledges cancellation.
            assert!(this.active.is_some());
            assert_eq!(
                this.journal.tasks[0].state,
                TaskState::CancellationRequested
            );
            assert_eq!(this.journal.tasks[1].state, TaskState::Cancelled);
            assert_eq!(this.journal.tasks[2].state, TaskState::Cancelled);
        })
    });
    for worker in [operation, account, library, version] {
        assert!(worker.is_cancelled());
    }
    assert!(session.jobs.lock().unwrap().is_empty());
    let saved = std::fs::read(directory.path().join("desktop-tasks.json")).unwrap();
    let saved: serde_json::Value = serde_json::from_slice(&saved).unwrap();
    assert_eq!(saved["tasks"][0]["state"], "CancellationRequested");
    assert_eq!(saved["tasks"][1]["state"], "Cancelled");
    assert_eq!(saved["tasks"][2]["state"], "Cancelled");
}

#[gpui::test]
fn quit_confirmation_after_work_finished_does_not_wait_for_a_missing_worker(
    cx: &mut TestAppContext,
) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account_form.busy = true;
            this.account_form.secret = Some(zeroize::Zeroizing::new("fixture-password".into()));
            this.request_quit(window, cx);
            // A worker may finish while the user is reading the confirmation.
            this.account_form.busy = false;
        })
    });
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(this.quit_requested);
            assert!(!this.account_busy());
            assert!(this.account_form.secret.is_none());
        })
    });
}

#[gpui::test]
fn declining_quit_keeps_the_worker_and_pending_queue_unchanged(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    let operation = Operation::default();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account_form.busy = true;
            this.account_form.operation = Some(operation.clone());
            this.request_quit(window, cx);
        })
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(!this.quit_requested);
            assert!(this.account_form.busy);
            assert!(!operation.is_cancelled());
        })
    });
}

#[gpui::test]
fn restart_displays_interrupted_history_without_executing_any_saved_request(
    cx: &mut TestAppContext,
) {
    let mut task = TaskRecord::new(
        1,
        "Fixture interrupted download".into(),
        JobRequest::Download(DownloadRequest {
            app_id: Some(42),
            external_version_id: "100".into(),
            ..Default::default()
        }),
        1,
    );
    task.state = TaskState::Running;
    task.last_stage = Some(Stage::Downloading);
    let (directory, view, session, mut cx) =
        setup_with_history(cx, Some(Journal { tasks: vec![task] }));
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert_eq!(this.journal.tasks[0].state, TaskState::Interrupted);
            assert_eq!(this.journal.tasks[0].last_stage, Some(Stage::Downloading));
            assert!(this.active.is_none());
            this.persist_history();
        })
    });
    assert!(session.jobs.lock().unwrap().is_empty());
    assert_eq!(
        Journal::load(&directory.path().join("desktop-tasks.json"))
            .unwrap()
            .tasks[0]
            .state,
        TaskState::Interrupted
    );
}

#[gpui::test]
fn downloaded_ipa_opens_decryption_without_reusing_a_model_or_starting_work(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let ipa = directory.path().join("downloaded.IPA");
    let pkg = directory.path().join("downloaded.pkg");
    std::fs::write(&ipa, b"synthetic IPA").unwrap();
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            let mut task = TaskRecord::new(
                1,
                "Fixture download".into(),
                JobRequest::Download(DownloadRequest::default()),
                1,
            );
            task.state = TaskState::Succeeded;
            task.outcome = Some(JobOutcome {
                summary: "Synthetic outputs".into(),
                artifacts: vec![
                    Artifact {
                        kind: ArtifactKind::Package,
                        path: ipa.clone(),
                    },
                    Artifact {
                        kind: ArtifactKind::Package,
                        path: pkg.clone(),
                    },
                ],
                details: None,
            });
            this.journal.tasks.push(task);
            this.page = Page::Downloads;
            for field in [&this.fair.workflow_output, &this.fair.workflow_report] {
                field.update(cx, |input, cx| {
                    input.set_value("previous-selection", window, cx)
                });
            }
            cx.notify();
        })
    });
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    assert!(
        cx.debug_bounds("decrypt-ipa-1-1").is_none(),
        "PKG downloads do not offer IPA decryption"
    );
    let button = cx
        .debug_bounds("decrypt-ipa-1-0")
        .expect("downloaded IPA has a direct action");
    assert!(button.bottom() <= gpui::px(650.));
    cx.simulate_click(button.center(), Default::default());
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.page == Page::FairPlay);
            assert!(this.fair.mode == super::FairMode::Workflow);
            assert_eq!(this.fair.workflow_ipa, ipa);
            assert!(this.fair.workflow_output.read(cx).value().is_empty());
            assert!(this.fair.workflow_report.read(cx).value().is_empty());
            assert_eq!(this.journal.tasks.len(), 1);
            assert!(session.jobs.lock().unwrap().is_empty());
            this.submit_fairplay(window, cx);
        })
    });
    cx.run_until_parked();
    let jobs = session.jobs.lock().unwrap();
    assert!(
        matches!(&jobs[..], [JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved { input, output: None, report: None })] if input == &ipa)
    );
    assert_eq!(std::fs::read(&ipa).unwrap(), b"synthetic IPA");
}

#[gpui::test]
fn already_decrypted_download_opens_the_matching_result(cx: &mut TestAppContext) {
    let (directory, view, session, mut cx) = setup(cx);
    let ipa = directory.path().join("downloaded.ipa");
    let decrypted = directory.path().join("downloaded.decrypted.ipa");
    std::fs::write(&ipa, b"synthetic IPA").unwrap();
    std::fs::write(&decrypted, b"synthetic output").unwrap();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            let mut task = TaskRecord::new(
                2,
                "Fixture decryption".into(),
                JobRequest::FairPlay(super::FairPlayRequest::DecryptSaved {
                    input: ipa.clone(),
                    output: None,
                    report: None,
                }),
                1,
            );
            task.parent_task = Some(1);
            task.finish(Ok(JobOutcome {
                summary: "Synthetic decryption".into(),
                artifacts: vec![Artifact {
                    kind: ArtifactKind::DecryptedIpa,
                    path: decrypted.clone(),
                }],
                details: None,
            }));
            this.journal.tasks.push(task);
            let completed = this.completed_download_decryption(1, &ipa);
            assert_eq!(completed, Some(2));
            assert_eq!(this.completed_download_decryption(3, &ipa), None);
            std::fs::remove_file(&ipa).unwrap();
            this.prepare_ipa_decryption(ipa.clone(), completed, window, cx);
            assert!(this.page == Page::FairPlay);
            assert_eq!(this.fair.workflow_ipa, ipa);
            assert_eq!(this.workflow_task().unwrap().id, 2);
            std::fs::remove_file(&decrypted).unwrap();
            assert_eq!(this.completed_download_decryption(1, &ipa), None);
        });
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn completed_capture_and_model_handoff_prefills_inputs_without_starting_private_work(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let capture = directory.path().join("fixture-capture");
    let model = directory.path().join("fixture-model.bin");
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.fair.output.update(cx, |input, cx| {
                input.set_value("previous-output", window, cx)
            });
            this.use_fairplay_artifact(ArtifactKind::Capture, capture.clone(), window, cx);
            assert!(this.page == Page::FairPlay);
            assert!(this.fair.mode == super::FairMode::Recover);
            assert_eq!(
                this.fair.capture.read(cx).value().as_str(),
                capture.to_string_lossy()
            );
            assert!(this.fair.output.read(cx).value().is_empty());
            this.use_fairplay_artifact(ArtifactKind::Model, model.clone(), window, cx);
            assert!(this.fair.mode == super::FairMode::Setup);
            assert_eq!(
                this.fair.model.read(cx).value().as_str(),
                model.to_string_lossy()
            );
            assert!(this.fair.report.read(cx).value().is_empty());
        })
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn closing_version_dialog_rejects_its_obsolete_worker_completion(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.open_download(
                FixtureSession::app(),
                Platform::Iphone,
                "US".into(),
                window,
                cx,
            );
            this.load_versions(window, cx);
        })
    });
    cx.dispatch_action(super::ClosePanel);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            let mut app = FixtureSession::app();
            app.id = 43;
            this.open_download(app, Platform::Macos, "US".into(), window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            let form = this.download_form.as_ref().unwrap();
            assert_eq!(form.app.id, 43);
            assert!(form.versions.is_empty());
            assert!(this.version_operation.is_none());
        })
    });
}

#[gpui::test]
fn verification_continuation_keeps_pending_download_and_replaces_secret_inputs(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    *session.account_country.lock().unwrap() = "CN".into();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_download(
                FixtureSession::app(),
                Platform::Iphone,
                "US".into(),
                window,
                cx,
            );
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.account_form.verifying);
            assert!(this.pending_download.is_some());
            assert_eq!(this.selected_country(cx), "US");
            assert!(this.account_form.password.read(cx).value().is_empty());
            this.account_form
                .code
                .update(cx, |input, cx| input.set_value("123456", window, cx));
            this.submit_account(true, window, cx);
            assert!(this.account_form.verifying);
            assert!(!this.account_form.busy);
            assert!(this.account_form.secret.is_some());
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(this.account.is_some());
            assert!(!this.account_form.verifying);
            assert!(this.pending_download.is_none());
            assert!(this.download_form.is_some());
            assert_eq!(this.selected_country(cx), "CN");
            let download = this.download_form.as_ref().unwrap();
            assert_eq!(download.app.id, 42);
            assert_eq!(download.source_country, "US");
            assert_eq!(download.platform, Platform::Iphone);
            assert!(this.account_form.secret.is_none());
            assert!(this.account_form.code.read(cx).value().is_empty());
        })
    });
    assert_eq!(
        *session.login_calls.lock().unwrap(),
        [(true, false), (true, true)]
    );
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn fairplay_mode_changes_keep_app_ipa_capture_and_output_types_separate(cx: &mut TestAppContext) {
    let (directory, view, session, mut cx) = setup(cx);
    let app = directory.path().join("Fixture.app");
    let ipa = directory.path().join("fixture.ipa");
    let model = directory.path().join("model.bin");
    let capture = directory.path().join("existing-capture");
    let directory_output = directory.path().join("new-capture");
    let file_output = directory.path().join("decrypted.ipa");
    std::fs::create_dir(&app).unwrap();
    std::fs::create_dir(&capture).unwrap();
    std::fs::write(&ipa, b"fixture input").unwrap();
    std::fs::write(&model, b"fixture model").unwrap();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            for (field, path) in [
                (&this.fair.app, &app),
                (&this.fair.input, &ipa),
                (&this.fair.model, &model),
                (&this.fair.capture, &capture),
                (&this.fair.output, &file_output),
                (&this.fair.directory_output, &directory_output),
            ] {
                field.update(cx, |input, cx| {
                    input.set_value(path.to_string_lossy().into_owned(), window, cx)
                });
            }
        })
    });
    for mode in [
        super::FairMode::Collect,
        super::FairMode::Recover,
        super::FairMode::Decrypt,
    ] {
        cx.update(|window, cx| {
            view.update(cx, |this, cx| {
                this.set_fair_mode(mode, window, cx);
                this.submit_fairplay(window, cx);
                assert!(
                    this.selected_task.is_none(),
                    "technical details start collapsed"
                );
            })
        });
        cx.run_until_parked();
    }
    let jobs = session.jobs.lock().unwrap();
    assert_eq!(jobs.len(), 3);
    assert!(
        matches!(&jobs[0], JobRequest::FairPlay(super::FairPlayRequest::Collect { app: a, ipa: Some(i), output, .. }) if a == &app && i == &ipa && output == &directory_output)
    );
    assert!(
        matches!(&jobs[1], JobRequest::FairPlay(super::FairPlayRequest::Recover { capture: c, output, .. }) if c == &capture && output == &directory_output)
    );
    assert!(
        matches!(&jobs[2], JobRequest::FairPlay(super::FairPlayRequest::Decrypt { input, model: m, output, .. }) if input == &ipa && m == &model && output == &file_output)
    );
}

#[gpui::test]
fn inspection_followup_restores_checked_materials_without_starting_private_work(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let ipa = directory.path().join("fixture.ipa");
    let model = directory.path().join("fixture-model.bin");
    let capture = directory.path().join("fixture-capture");
    let request = super::FairPlayRequest::Inspect {
        ipa: Some(ipa.clone()),
        model: Some(model.clone()),
        capture: Some(capture.clone()),
        report: Some(directory.path().join("old-report.json")),
    };
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.inspection_followup(request.clone(), super::FairMode::Collect, window, cx);
            assert!(matches!(this.page, Page::FairPlay));
            assert!(matches!(this.fair.mode, super::FairMode::Collect));
            assert!(this.fair.app.read(cx).value().is_empty());
            assert_eq!(
                this.fair.input.read(cx).value().as_ref(),
                ipa.to_str().unwrap()
            );
            this.inspection_followup(request.clone(), super::FairMode::Recover, window, cx);
            assert!(matches!(this.fair.mode, super::FairMode::Recover));
            assert_eq!(
                this.fair.capture.read(cx).value().as_ref(),
                capture.to_str().unwrap()
            );
            this.inspection_followup(request, super::FairMode::Decrypt, window, cx);
            assert!(matches!(this.fair.mode, super::FairMode::Decrypt));
            assert_eq!(
                this.fair.input.read(cx).value().as_ref(),
                ipa.to_str().unwrap()
            );
            assert_eq!(
                this.fair.model.read(cx).value().as_ref(),
                model.to_str().unwrap()
            );
            assert!(this.fair.output.read(cx).value().is_empty());
            assert!(this.fair.report.read(cx).value().is_empty());
            assert!(this.journal.tasks.is_empty());
        })
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn opening_sign_in_prepares_once_and_submit_waits_for_it(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            assert!(matches!(
                this.account_form.login_resources,
                super::LoginResources::Preparing { .. }
            ));
            assert!(!this.account_busy());
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
            assert!(this.account_form.busy);
            assert!(session.login_calls.lock().unwrap().is_empty());
        })
    });
    cx.run_until_parked();
    assert_eq!(session.login_preparations.load(Ordering::SeqCst), 1);
    assert_eq!(*session.login_calls.lock().unwrap(), vec![(true, false)]);
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(matches!(
                this.account_form.login_resources,
                super::LoginResources::Ready
            ));
            assert!(this.account_form.verifying);
        })
    });
}

#[gpui::test]
fn a_failed_sign_in_preparation_can_retry_before_authenticating(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    session
        .fail_next_login_preparation
        .store(true, Ordering::SeqCst);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(session.login_preparations.load(Ordering::SeqCst), 1);
    assert!(session.login_calls.lock().unwrap().is_empty());
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(matches!(
                this.account_form.login_resources,
                super::LoginResources::Retry
            ));
            assert_eq!(
                this.account_form.error.as_ref().unwrap().title,
                "Could not prepare sign-in resources"
            );
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    assert_eq!(session.login_preparations.load(Ordering::SeqCst), 2);
    assert_eq!(*session.login_calls.lock().unwrap(), vec![(true, false)]);
}

#[gpui::test]
fn signed_in_identity_is_shown_in_the_account_dialog(cx: &mut TestAppContext) {
    let (_directory, view, _, mut cx) = setup(cx);
    let size = gpui::size(gpui::px(1000.), gpui::px(800.));
    cx.simulate_resize(size);
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            cx.notify();
        });
    });
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(cx.debug_bounds("account-dialog-name").is_none());
    assert!(cx.debug_bounds("account-dialog-email").is_none());

    let account = cx.debug_bounds("shell-account").unwrap();
    cx.simulate_click(account.center(), Default::default());
    cx.run_until_parked();
    cx.draw(Default::default(), size, |window, _| {
        window.root::<Root>().unwrap().unwrap().into_any_element()
    });
    assert!(cx.debug_bounds("account-dialog-name").is_some());
    assert!(cx.debug_bounds("account-dialog-email").is_some());
}

#[gpui::test]
fn paused_task_opens_reauthentication_directly_without_replacing_the_account(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            let stale_password = this.account_form.password.clone();
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("old-fixture-password", window, cx)
            });
            this.continue_account(window, cx);
            assert!(this.account_form.reauthenticating);
            assert_eq!(
                this.account.as_ref().unwrap().email,
                "fixture@example.invalid"
            );
            assert_eq!(
                this.account_form.email.read(cx).value(),
                "fixture@example.invalid"
            );
            assert_ne!(this.account_form.password, stale_password);
            assert!(this.account_form.password.read(cx).value().is_empty());
            assert!(!this.account_busy());
            assert!(session.login_calls.lock().unwrap().is_empty());
        })
    });
}

#[gpui::test]
fn verification_expiration_clears_continuation_without_another_authentication_request(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    cx.background_executor
        .advance_clock(Duration::from_secs(301));
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(!this.account_form.verifying);
            assert!(this.account_form.secret.is_none());
            assert!(this.account_form.verification_deadline.is_none());
            assert!(this.account_form.password.read(cx).value().is_empty());
            assert_eq!(
                this.account_form.error.as_ref().unwrap().title,
                "Verification session expired"
            );
        })
    });
    assert_eq!(session.login_calls.lock().unwrap().len(), 1);
}

#[gpui::test]
fn expired_job_pauses_queue_and_same_account_unlock_resumes_each_request_once(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    session.expire_next_job.store(true, Ordering::SeqCst);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            for (id, version) in [(1, "100"), (2, "101")] {
                let mut task = TaskRecord::new(
                    id,
                    format!("Fixture {version}"),
                    JobRequest::Download(DownloadRequest {
                        app_id: Some(42),
                        output: Some(directory.path().join(format!("{version}.ipa"))),
                        external_version_id: version.into(),
                        ..Default::default()
                    }),
                    1,
                );
                task.account_identity = this.session.account_identity();
                this.journal.tasks.push(task);
            }
            this.start_next(cx);
            this.shell_focus.focus(window);
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.journal.tasks[0].state, TaskState::AwaitingInput);
            assert_eq!(this.journal.tasks[1].state, TaskState::Queued);
            this.open_account(window, cx);
            this.account_form.force_file = true;
            this.account_form.passphrase.update(cx, |input, cx| {
                input.set_value("fixture-store-passphrase", window, cx)
            });
            this.submit_account(true, window, cx);
        })
    });
    assert_eq!(session.jobs.lock().unwrap().len(), 1);
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(
                this.journal
                    .tasks
                    .iter()
                    .all(|task| task.state == TaskState::Succeeded)
            )
        })
    });
    assert_eq!(session.jobs.lock().unwrap().len(), 3);
    let saved = Journal::load(&directory.path().join("desktop-tasks.json")).unwrap();
    assert!(
        saved
            .tasks
            .iter()
            .all(|task| task.last_stage == Some(Stage::Downloading))
    );
    assert!(
        saved
            .tasks
            .iter()
            .all(|task| task.state == TaskState::Succeeded)
    );
}

#[gpui::test(iterations = 20)]
fn newer_search_and_explicit_clear_ignore_obsolete_background_results(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.mode = Mode::Search;
            for term in ["first", "second"] {
                this.term
                    .update(cx, |input, cx| input.set_value(term, window, cx));
                this.search(cx);
            }
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.apps[0].id, 2);
            assert_eq!(this.query.as_ref().unwrap().term, "second");
            this.term
                .update(cx, |input, cx| input.set_value("first", window, cx));
            this.search(cx);
            this.clear_search(window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(this.apps.is_empty());
            assert!(this.query.is_none());
            assert!(!this.searching);
            assert!(this.term.read(cx).value().is_empty());
        })
    });
}

#[gpui::test]
fn invalid_code_and_cancel_do_not_authenticate_and_secret_undo_history_is_dropped(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_download(
                FixtureSession::app(),
                Platform::Iphone,
                "US".into(),
                window,
                cx,
            );
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.password.update(cx, |input, cx| {
                input.set_value("fixture-password", window, cx)
            });
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account_form
                .code
                .update(cx, |input, cx| input.set_value("invalid", window, cx));
            this.submit_account(false, window, cx);
            assert!(this.account_form.verifying);
            assert!(this.account_form.secret.is_some());
            assert_eq!(
                this.account_form.error.as_ref().unwrap().title,
                "Check verification code"
            );
        })
    });
    assert_eq!(session.login_calls.lock().unwrap().len(), 1);
    cx.dispatch_action(super::ClosePanel);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(!this.account_form.verifying);
            assert!(this.account_form.secret.is_none());
            assert!(this.pending_download.is_none());
            this.open_account(window, cx);
            this.account_form
                .password
                .update(cx, |input, cx| input.focus(window, cx));
        })
    });
    cx.dispatch_action(gpui_component::input::Undo);
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(this.account_form.password.read(cx).value().is_empty())
        })
    });
    assert_eq!(session.login_calls.lock().unwrap().len(), 1);
}

#[gpui::test]
fn wrong_file_unlock_is_recoverable_and_clears_each_passphrase_input(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.open_account(window, cx);
            this.account_form.force_file = true;
            // A partially entered login must not change an explicit saved-account unlock.
            this.account_form.email.update(cx, |input, cx| {
                input.set_value("fixture@example.invalid", window, cx)
            });
            this.account_form.passphrase.update(cx, |input, cx| {
                input.set_value("wrong-fixture-passphrase", window, cx)
            });
            this.submit_account(true, window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert!(this.account.is_none());
            assert!(!this.account_form.busy);
            assert!(this.account_form.unlocking_saved);
            assert_eq!(
                this.account_form.error.as_ref().unwrap().kind,
                super::FailureKind::UnlockRequired
            );
            assert!(this.account_form.passphrase.read(cx).value().is_empty());
            this.account_form.passphrase.update(cx, |input, cx| {
                input.set_value("fixture-store-passphrase", window, cx)
            });
            // The primary action uses the saved-account intent, even with an email present.
            this.submit_account(false, window, cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert!(this.account.is_some());
            assert!(!this.account_form.unlocking_saved);
            assert!(this.account_form.passphrase.read(cx).value().is_empty());
        })
    });
    assert!(session.login_calls.lock().unwrap().is_empty());
}

#[gpui::test]
fn library_filter_keeps_details_and_download_selection_on_visible_apps(cx: &mut TestAppContext) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            this.page = Page::Library;
            this.account = Some(FixtureSession::account());
            let mut beta = FixtureSession::app();
            beta.id = 43;
            beta.name = "Beta Application".into();
            beta.bundle_id = "invalid.example.beta".into();
            this.library_apps = vec![FixtureSession::app(), beta];
            this.library_selected = Some(0);
        })
    });
    for (filter, expected) in [
        ("BETA", Some(43)),
        ("no-match", None),
        ("fixture", Some(42)),
        ("", Some(42)),
    ] {
        cx.update(|window, cx| {
            view.update(cx, |this, cx| {
                this.library_filter
                    .update(cx, |input, cx| input.set_value(filter, window, cx))
            })
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            view.update(cx, |this, _| {
                assert_eq!(this.selected_app().map(|app| app.id), expected)
            })
        });
    }
}

#[gpui::test]
fn library_opened_during_a_job_loads_when_the_job_finishes(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.page = Page::Library;
            this.active = Some((
                1,
                Operation::default(),
                Arc::new(Mutex::new(Progress {
                    stage: Stage::Downloading,
                    completed: 1,
                    total: Some(2),
                })),
            ));
            this.load_library(cx);
            assert!(this.library_load_pending);
            assert!(!this.library_loading);
            this.active = None;
            this.start_next(cx);
            assert!(this.library_loading);
            assert!(!this.library_load_pending);
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert!(!this.library_loading);
            assert_eq!(this.library_apps[0].id, FixtureSession::app().id);
        })
    });
    assert_eq!(
        *session.purchases.lock().unwrap(),
        [(1, Some(Platform::Iphone))]
    );
}

#[gpui::test]
fn library_refresh_retains_offer_snapshot_and_selected_application(cx: &mut TestAppContext) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.page = Page::Library;
            this.library_platform = Platform::Macos;
            this.load_library(cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.library_result_platform, Platform::Macos);
            assert_eq!(this.library_selected, Some(0));
            this.library_page = 2;
            this.library_platform = Platform::Ipad;
            this.load_library(cx);
        })
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, _| {
            assert_eq!(this.library_result_platform, Platform::Ipad);
            assert_eq!(this.library_selected, Some(0));
            assert_eq!(this.library_total, 50);
        })
    });
    assert_eq!(
        *session.purchases.lock().unwrap(),
        [(1, Some(Platform::Macos)), (2, Some(Platform::Ipad))]
    );
}

#[gpui::test]
fn retry_restores_editable_download_parameters_and_preserves_existing_output(
    cx: &mut TestAppContext,
) {
    let (directory, view, session, mut cx) = setup(cx);
    let existing = directory.path().join("existing.ipa");
    std::fs::write(&existing, b"original fixture output").unwrap();
    let new_output = directory.path().join("retry.ipa");
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            let mut task = TaskRecord::new(
                1,
                "Fixture App / macos".into(),
                JobRequest::Download(DownloadRequest {
                    app_id: Some(42),
                    output: Some(existing.clone()),
                    external_version_id: "100".into(),
                    platform: Some(Platform::Macos),
                    ..Default::default()
                }),
                1,
            );
            task.state = TaskState::Failed;
            this.journal.tasks.push(task);
            this.retry_task(1, true, window, cx);
            let form = this.download_form.as_ref().unwrap();
            assert_eq!(form.version.read(cx).value().as_str(), "100");
            assert!(form.acquire_license);
            assert_eq!(form.platform, Platform::Macos);
            this.submit_download(window, cx);
            assert!(this.download_form.as_ref().unwrap().error.is_some());
            this.download_form
                .as_mut()
                .unwrap()
                .output
                .update(cx, |input, cx| {
                    input.set_value(new_output.to_string_lossy().into_owned(), window, cx)
                });
            this.submit_download(window, cx);
        })
    });
    cx.run_until_parked();
    let jobs = session.jobs.lock().unwrap();
    assert_eq!(jobs.len(), 1);
    let JobRequest::Download(request) = &jobs[0] else {
        panic!("expected fixture download");
    };
    assert_eq!(request.output.as_ref(), Some(&new_output));
    assert_eq!(request.external_version_id, "100");
    assert!(request.purchase);
    assert_eq!(std::fs::read(existing).unwrap(), b"original fixture output");
}

#[gpui::test(iterations = 20)]
fn changing_catalog_filters_refreshes_without_reusing_the_previous_download_selection(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.platform = Platform::Macos;
            this.term
                .update(cx, |input, cx| input.set_value("second", window, cx));
            this.search(cx);
        });
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.query.as_ref().unwrap().platform, Platform::Macos);
            assert!(this.selected_app().is_some());
            this.set_platform(Platform::Iphone, cx);
            assert!(this.searching);
            assert!(this.selected_app().is_none());
            assert!(this.query.is_none());
            this.set_country("CN", window, cx);
            assert!(this.apps.is_empty());
            assert!(this.query.is_none());
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            let query = this.query.as_ref().unwrap();
            assert_eq!(query.country, "CN");
            assert_eq!(query.platform, Platform::Iphone);
            assert_eq!(this.selected_country(cx), "CN");
            assert_eq!(this.apps[0].id, 2);
        });
    });
    let catalogs = session.catalogs.lock().unwrap();
    assert_eq!(catalogs.len(), 3);
    assert!(
        catalogs
            .iter()
            .any(|query| query.country == "CN" && query.platform == Platform::Iphone)
    );
    assert!(session.jobs.lock().unwrap().is_empty());
}

#[gpui::test]
fn searchable_region_menu_confirms_by_keyboard_and_escape_preserves_selection(
    cx: &mut TestAppContext,
) {
    let (_directory, view, _session, mut cx) = setup(cx);
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    for (search, confirm, expected) in [
        ("China", false, "US"),
        ("China", true, "CN"),
        ("GB", false, "CN"),
        ("GB", true, "GB"),
        ("US", true, "US"),
    ] {
        cx.draw(
            Default::default(),
            gpui::size(gpui::px(900.), gpui::px(650.)),
            |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
        );
        let bounds = cx
            .debug_bounds("catalog-region")
            .expect("region selector was painted");
        assert!(bounds.right() <= gpui::px(900.));
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
        cx.simulate_input(search);
        cx.run_until_parked();
        cx.simulate_keystrokes(if confirm { "enter" } else { "escape" });
        cx.run_until_parked();
        cx.update(|_, cx| {
            view.update(cx, |this, cx| {
                assert_eq!(this.selected_country(cx), expected)
            })
        });
    }
}

#[gpui::test]
fn editing_download_platform_resets_version_data_and_queues_the_reviewed_platform(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.account = Some(FixtureSession::account());
            this.open_download(
                FixtureSession::app(),
                Platform::Macos,
                "US".into(),
                window,
                cx,
            );
            let form = this.download_form.as_mut().unwrap();
            form.version
                .update(cx, |input, cx| input.set_value("100", window, cx));
            form.versions = vec!["100".into()];
            form.metadata = Some((
                "100".into(),
                VersionMetadata {
                    display_version: "1.0".into(),
                    release_date: "fixture".into(),
                },
            ));
            let output = form.output.read(cx).value();
            let previous_generation = this.download_generation;
            this.set_download_platform(Platform::Iphone, window, cx);
            let form = this.download_form.as_ref().unwrap();
            assert!(this.download_generation > previous_generation);
            assert!(form.version.read(cx).value().is_empty());
            assert!(form.versions.is_empty());
            assert!(form.metadata.is_none());
            assert_eq!(form.output.read(cx).value(), output);
            this.submit_download(window, cx);
        });
    });
    cx.run_until_parked();
    let jobs = session.jobs.lock().unwrap();
    assert_eq!(jobs.len(), 1);
    let JobRequest::Download(request) = &jobs[0] else {
        panic!("expected download");
    };
    assert_eq!(request.platform, Some(Platform::Iphone));
    assert!(request.external_version_id.is_empty());
}

#[gpui::test]
fn account_region_is_the_default_without_overwriting_an_explicit_same_account_override(
    cx: &mut TestAppContext,
) {
    let (_directory, view, session, mut cx) = setup(cx);
    *session.account_country.lock().unwrap() = "CN".into();
    cx.simulate_resize(gpui::size(gpui::px(900.), gpui::px(650.)));
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            this.term
                .update(cx, |input, cx| input.set_value("second", window, cx));
            this.search(cx);
            this.open_account(window, cx);
            // Select this synthetic backend explicitly on every platform;
            // Windows otherwise defaults to the separately tested file store.
            this.account_form.force_file = false;
            this.submit_account(true, window, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.account.as_ref().unwrap().country, "CN");
            assert_eq!(this.selected_country(cx), "CN");
            assert_eq!(this.query.as_ref().unwrap().country, "CN");
            assert_eq!(this.preferences.country, "US");
            this.set_country("US", window, cx);
            this.submit_account(true, window, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.selected_country(cx), "US");
            assert_eq!(this.query.as_ref().unwrap().country, "US");
        });
    });
    cx.draw(
        Default::default(),
        gpui::size(gpui::px(900.), gpui::px(650.)),
        |window, _| window.root::<Root>().unwrap().unwrap().into_any_element(),
    );
    let warning = cx
        .debug_bounds("catalog-region-warning")
        .expect("cross-region warning was painted");
    assert!(warning.right() <= gpui::px(900.) && warning.bottom() <= gpui::px(650.));
    let back = cx
        .debug_bounds("browse-account-region")
        .expect("account-region shortcut was painted");
    cx.simulate_click(back.center(), Default::default());
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.selected_country(cx), "CN");
            assert_eq!(this.query.as_ref().unwrap().country, "CN");
            this.set_country("US", window, cx);
            // A different account with the same storefront gets its own default.
            this.account.as_mut().unwrap().email = "other@example.invalid".into();
            this.submit_account(true, window, cx);
        });
    });
    cx.run_until_parked();
    *session.account_country.lock().unwrap() = "GB".into();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.selected_country(cx), "CN");
            this.set_country("US", window, cx);
            this.submit_account(true, window, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|window, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.selected_country(cx), "GB");
            assert_eq!(this.query.as_ref().unwrap().country, "GB");
            this.set_country("US", window, cx);
            this.account_form.force_file = true;
            this.submit_account(true, window, cx);
        });
    });
    cx.run_until_parked();
    cx.update(|_, cx| {
        view.update(cx, |this, cx| {
            assert_eq!(this.selected_country(cx), "US");
            assert_eq!(this.account.as_ref().unwrap().country, "GB");
            assert_eq!(
                this.account_form.error.as_ref().unwrap().kind,
                super::FailureKind::UnlockRequired
            );
        });
    });
    assert!(session.jobs.lock().unwrap().is_empty());
}
