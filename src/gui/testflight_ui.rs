use super::{
    session::{TestFlightAction, TestFlightResponse},
    views::{failure_view, muted},
    *,
};
use gpui_component::spinner::Spinner;
use ipatool_rs::testflight::{BetaApp, BetaBuild};

pub(super) struct TestFlightPage {
    catalog_generation: Option<u64>,
    busy: Option<&'static str>,
    tester_identity: Option<String>,
    apps: Vec<BetaApp>,
    selected: Option<String>,
    builds: Option<Vec<BetaBuild>>,
    store_plist: Option<PathBuf>,
    show_unlock: bool,
    passphrase: Entity<InputState>,
    error: Option<Failure>,
}

impl TestFlightPage {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            catalog_generation: None,
            busy: None,
            tester_identity: None,
            apps: Vec::new(),
            selected: None,
            builds: None,
            store_plist: None,
            show_unlock: false,
            passphrase: field(window, cx, "File-store passphrase", "", true),
            error: None,
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.busy.is_some()
    }

    pub(super) fn has_session(&self) -> bool {
        self.tester_identity.is_some()
    }

    pub(super) fn clear_passphrase(&mut self, window: &mut Window, cx: &mut App) {
        if !self.passphrase.read(cx).value().is_empty() {
            self.passphrase = field(window, cx, "File-store passphrase", "", true);
        }
    }
}

impl DesktopWindow {
    pub(super) fn open_testflight(&mut self, cx: &mut Context<Self>) {
        self.page = Page::TestFlight;
        if self.testflight.catalog_generation != Some(self.session.generation()) {
            self.run_testflight(TestFlightAction::Refresh, cx);
        }
    }

    fn testflight_download_active(&self) -> bool {
        self.journal.tasks.iter().any(|task| {
            task.state.is_active() && matches!(task.request, JobRequest::TestFlightDownload { .. })
        })
    }

    pub(super) fn run_testflight(&mut self, action: TestFlightAction, cx: &mut Context<Self>) {
        let mutates_store = matches!(
            action,
            TestFlightAction::Import { .. }
                | TestFlightAction::Unlock(_)
                | TestFlightAction::Revoke
        );
        if self.quit_requested
            || self.testflight.busy()
            || self.account_form.busy
            || mutates_store && self.testflight_download_active()
        {
            return;
        }
        let importing = matches!(action, TestFlightAction::Import { .. });
        let unlocking = matches!(action, TestFlightAction::Unlock(_));
        let revoking = matches!(action, TestFlightAction::Revoke);
        let catalog_request = !matches!(action, TestFlightAction::Builds { .. });
        let generation = self.session.generation();
        let credential_store_changed = matches!(action, TestFlightAction::Refresh)
            && self.testflight.catalog_generation != Some(generation);
        if credential_store_changed {
            self.testflight.tester_identity = None;
            self.testflight.apps.clear();
            self.testflight.selected = None;
            self.testflight.builds = None;
        }
        let (activity, advice) = match &action {
            TestFlightAction::Refresh => (
                "Loading enrolled betas...",
                "Refresh the beta list or import a current TestFlight session.",
            ),
            TestFlightAction::Import { .. } => (
                "Importing TestFlight session...",
                "Check that the export is current and the device profile matches.",
            ),
            TestFlightAction::Unlock(_) => (
                "Unlocking credential storage...",
                "Check the passphrase for this desktop's encrypted credential store.",
            ),
            TestFlightAction::Revoke => (
                "Removing TestFlight session...",
                "Check access to credential storage and try removing the session again.",
            ),
            TestFlightAction::Builds { .. } => (
                "Loading available builds...",
                "Refresh the beta list and select the app again.",
            ),
        };
        self.testflight.busy = Some(activity);
        self.testflight.error = None;
        let session = Arc::clone(&self.session);
        let work = cx.background_spawn(async move { session.testflight(action) });
        cx.spawn(async move |view, cx| {
            let result = work.await;
            let _ = view.update(cx, |this, cx| {
                let state = &mut this.testflight;
                state.busy = None;
                if catalog_request {
                    state.catalog_generation = Some(generation);
                }
                let mut next_beta = None;
                match result {
                    Ok(TestFlightResponse::Catalog(catalog)) => {
                        let previous_tester = state.tester_identity.take();
                        let previous_beta = state.selected.take();
                        state.apps.clear();
                        state.builds = None;
                        if let Some(catalog) = catalog {
                            let same_tester =
                                previous_tester.as_ref() == Some(&catalog.tester_identity);
                            state.tester_identity = Some(catalog.tester_identity);
                            match catalog.apps {
                                Ok(apps) => {
                                    next_beta = match apps.as_slice() {
                                        [app] => Some(app.bundle_identifier.clone()),
                                        _ => previous_beta.filter(|bundle| {
                                            same_tester
                                                && apps.iter().any(|app| &app.bundle_identifier == bundle)
                                        }),
                                    };
                                    state.apps = apps;
                                }
                                Err(error) => {
                                    state.error = Some(testflight_failure(
                                        &error,
                                        "Refresh the beta list or import a current TestFlight session.",
                                    ));
                                }
                            }
                        }
                        if importing || revoking {
                            state.store_plist = None;
                        }
                        if unlocking {
                            state.show_unlock = false;
                        }
                    }
                    Ok(TestFlightResponse::Builds(builds)) => state.builds = Some(builds),
                    Err(error) => state.error = Some(testflight_failure(&error, advice)),
                }
                if this.quit_requested && !this.account_busy() {
                    cx.quit();
                    return;
                }
                if let Some(bundle) = next_beta {
                    this.select_testflight_beta(&bundle, cx);
                }
                this.start_next(cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn select_testflight_beta(&mut self, bundle: &str, cx: &mut Context<Self>) {
        if self.testflight.busy()
            || self.account_form.busy
            || !self
                .testflight
                .apps
                .iter()
                .any(|app| app.bundle_identifier == bundle)
        {
            return;
        }
        let Some(tester_identity) = self.testflight.tester_identity.clone() else {
            return;
        };
        self.testflight.selected = Some(bundle.to_owned());
        self.testflight.builds = None;
        self.run_testflight(
            TestFlightAction::Builds {
                bundle_identifier: bundle.to_owned(),
                tester_identity,
            },
            cx,
        );
    }

    fn pick_testflight_export(
        &mut self,
        profile: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(
                if profile {
                    "Choose matching device profile"
                } else {
                    "Choose TestFlight session export"
                }
                .into(),
            ),
        });
        cx.spawn_in(window, async move |view, cx| {
            if let Ok(Ok(Some(paths))) = prompt.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = view.update_in(cx, |this, _, cx| {
                    this.testflight_export_selected(path, profile, cx);
                });
            }
        })
        .detach();
    }

    pub(super) fn testflight_export_selected(
        &mut self,
        path: PathBuf,
        profile: bool,
        cx: &mut Context<Self>,
    ) {
        if self.page != Page::TestFlight
            || self.quit_requested
            || self.testflight.busy()
            || self.account_form.busy
            || self.testflight_download_active()
        {
            return;
        }
        let (context, profile) = if profile {
            let Some(context) = self.testflight.store_plist.clone() else {
                return;
            };
            (context, Some(path))
        } else {
            self.testflight.store_plist = None;
            if path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("plist"))
            {
                self.testflight.store_plist = Some(path);
                self.testflight.error = None;
                cx.notify();
                return;
            }
            (path, None)
        };
        self.run_testflight(TestFlightAction::Import { context, profile }, cx);
    }

    fn save_testflight_build(
        &mut self,
        build_id: u64,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(bundle), Some(identity)) = (
            self.testflight.selected.clone(),
            self.testflight.tester_identity.clone(),
        ) else {
            return;
        };
        let directory = self
            .preferences
            .output_directory
            .clone()
            .filter(|directory| directory.is_dir())
            .or_else(dirs::download_dir)
            .unwrap_or_else(|| self.session.directory().to_path_buf());
        let name = format!("{bundle}-{build_id}.ipa");
        let prompt = cx.prompt_for_new_path(&directory, Some(&name));
        cx.spawn_in(window, async move |view, cx| {
            if let Ok(Ok(Some(mut output))) = prompt.await {
                if output.extension().is_none() {
                    output.set_extension("ipa");
                }
                let _ = view.update_in(cx, |this, window, cx| {
                    this.queue_testflight_build(bundle, build_id, identity, output, window, cx);
                });
            }
        })
        .detach();
    }

    fn queue_testflight_build(
        &mut self,
        bundle: String,
        build_id: u64,
        tester_identity: String,
        output: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.testflight.busy()
            || self.testflight.tester_identity.as_deref() != Some(tester_identity.as_str())
            || self.testflight.selected.as_deref() != Some(bundle.as_str())
            || self
                .testflight
                .builds
                .as_ref()
                .is_none_or(|builds| !builds.iter().any(|build| build.id == build_id))
        {
            self.show_notice("Select the TestFlight build again before downloading.", cx);
            return;
        }
        if !output
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("ipa"))
        {
            self.show_notice("Choose a filename ending in .ipa.", cx);
            return;
        }
        let name = self
            .testflight
            .apps
            .iter()
            .find(|app| app.bundle_identifier == bundle)
            .and_then(|app| app.name.as_deref())
            .unwrap_or(&bundle);
        let title = format!("{name} / TestFlight");
        self.testflight.clear_passphrase(window, cx);
        self.enqueue(
            title,
            JobRequest::TestFlightDownload {
                bundle_identifier: bundle,
                build_id,
                tester_identity,
                output,
            },
            window,
            cx,
        );
    }

    pub(super) fn testflight_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let state = &self.testflight;
        let blocked = state.busy() || self.account_form.busy;
        let session_edit_blocked = blocked || self.testflight_download_active();
        let has_session = state.has_session();
        let show_unlock = state.show_unlock
            || state
                .error
                .as_ref()
                .is_some_and(|failure| failure.kind == FailureKind::UnlockRequired);
        let mut import = v_flex().gap_2()
            .when(!has_session, |form| {
                form.child(muted("TestFlight uses a separate session from the App Store. Accept an iOS beta invitation in Apple TestFlight, then import that account's session here.", cx))
            })
            .child(h_flex().gap_2().flex_wrap()
                .child(Button::new("tf-context")
                .label("Import session...")
                    .disabled(session_edit_blocked)
                    .on_click(cx.listener(|this, _, window, cx| this.pick_testflight_export(false, window, cx))))
                .when_some(state.store_plist.as_deref().and_then(Path::file_name), |row, name| {
                    row.child(muted(name.to_string_lossy().into_owned(), cx))
                        .child(Button::new("tf-profile")
                        .label("Choose device profile...")
                        .disabled(session_edit_blocked)
                        .on_click(cx.listener(|this, _, window, cx| this.pick_testflight_export(true, window, cx))))
                }));
        if show_unlock {
            import = import.child(
                h_flex()
                    .gap_2()
                    .child(
                        div()
                            .w(px(250.))
                            .child(Input::new(&state.passphrase).disabled(session_edit_blocked)),
                    )
                    .child(
                        Button::new("tf-unlock")
                            .label("Unlock file store")
                            .disabled(session_edit_blocked)
                            .on_click(cx.listener(|this, _, window, cx| {
                                let passphrase = Zeroizing::new(
                                    this.testflight.passphrase.read(cx).value().to_string(),
                                );
                                if !passphrase.is_empty() {
                                    this.testflight.clear_passphrase(window, cx);
                                    this.run_testflight(TestFlightAction::Unlock(passphrase), cx);
                                }
                            })),
                    ),
            );
        } else if !has_session {
            import = import.child(
                h_flex().child(
                    Button::new("tf-show-unlock")
                        .small()
                        .ghost()
                        .label("Use encrypted file store")
                        .disabled(session_edit_blocked)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.testflight.show_unlock = true;
                            this.testflight
                                .passphrase
                                .update(cx, |input, cx| input.focus(window, cx));
                            cx.notify();
                        })),
                ),
            );
        }
        v_flex()
            .size_full()
            .min_w_0()
            .min_h_0()
            .child(
                v_flex()
                    .px_6()
                    .py_4()
                    .gap_3()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        h_flex()
                            .gap_3()
                            .flex_wrap()
                            .child(div().flex_1().text_2xl().child("TestFlight"))
                            .child(
                                Button::new("tf-refresh")
                                    .label("Refresh")
                                    .disabled(blocked)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.run_testflight(TestFlightAction::Refresh, cx)
                                    })),
                            )
                            .when(has_session, |row| {
                                row.child(
                                    Button::new("tf-revoke")
                                        .debug_selector(|| "tf-remove-session".into())
                                        .label("Remove saved session")
                                        .disabled(session_edit_blocked)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_testflight(TestFlightAction::Revoke, cx)
                                        })),
                                )
                            }),
                    )
                    .child(import)
                    .when_some(state.busy, |view, status| {
                        view.child(
                            h_flex()
                                .gap_2()
                                .child(Spinner::new().small())
                                .child(muted(status, cx)),
                        )
                    })
                    .when_some(state.error.as_ref(), |view, failure| {
                        view.child(failure_view(failure, cx))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        v_flex()
                            .id("tf-betas")
                            .w(px(300.))
                            .flex_shrink_0()
                            .min_h_0()
                            .p_4()
                            .gap_2()
                            .border_r_1()
                            .border_color(cx.theme().border)
                            .overflow_y_scroll()
                            .child(div().text_lg().child("Enrolled betas"))
                            .when(
                                state.apps.is_empty() && !state.busy() && state.error.is_none(),
                                |list| {
                                    list.child(muted(
                                        if has_session {
                                            "No betas to display."
                                        } else {
                                            "Import a session to see your betas."
                                        },
                                        cx,
                                    ))
                                },
                            )
                            .children(state.apps.iter().map(|app| {
                                let bundle = app.bundle_identifier.clone();
                                let selector = format!("tf-beta-{bundle}");
                                Button::new(("tf-beta", app.id))
                                    .debug_selector(move || selector)
                                    .ghost()
                                    .disabled(blocked)
                                    .w_full()
                                    .h(px(48.))
                                    .justify_start()
                                    .selected(
                                        state.selected.as_deref() == Some(&app.bundle_identifier),
                                    )
                                    .child(
                                        v_flex()
                                            .min_w_0()
                                            .items_start()
                                            .text_left()
                                            .child(div().w_full().truncate().child(
                                                app.name.clone().unwrap_or_else(|| bundle.clone()),
                                            ))
                                            .child(
                                                muted(bundle.clone(), cx)
                                                    .w_full()
                                                    .truncate()
                                                    .text_xs(),
                                            ),
                                    )
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.select_testflight_beta(&bundle, cx)
                                    }))
                            })),
                    )
                    .child(
                        v_flex()
                            .id("tf-builds")
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .p_4()
                            .gap_2()
                            .overflow_y_scroll()
                            .child(div().text_lg().child("iOS builds"))
                            .when(state.selected.is_none(), |list| {
                                list.child(muted("Select a beta to see its builds.", cx))
                            })
                            .when_some(state.builds.as_ref(), |list, builds| {
                                list.when(builds.is_empty(), |list| {
                                    list.child(muted("No available iOS builds.", cx))
                                })
                                .children(builds.iter().map(|build| {
                                    let id = build.id;
                                    let version =
                                        build.version.as_deref().unwrap_or("Unknown version");
                                    let number = build
                                        .build_number
                                        .as_deref()
                                        .unwrap_or("Unknown build number");
                                    h_flex()
                                        .p_3()
                                        .gap_3()
                                        .justify_between()
                                        .border_1()
                                        .border_color(cx.theme().border)
                                        .rounded_lg()
                                        .child(
                                            v_flex()
                                                .min_w_0()
                                                .child(div().child(format!("{version} ({number})")))
                                                .child(
                                                    muted(format!("Build ID {id}"), cx).text_xs(),
                                                ),
                                        )
                                        .child(
                                            Button::new(("tf-download", id))
                                                .debug_selector(move || format!("tf-download-{id}"))
                                                .label("Download IPA")
                                                .disabled(blocked)
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.save_testflight_build(id, window, cx)
                                                    },
                                                )),
                                        )
                                }))
                            }),
                    ),
            )
            .into_any_element()
    }
}

fn testflight_failure(error: &anyhow::Error, advice: &str) -> Failure {
    let mut failure = Failure::from_error(error);
    if failure.kind == FailureKind::Unavailable {
        failure.title = "TestFlight could not complete the request".into();
        failure.message = advice.into();
    }
    failure
}
