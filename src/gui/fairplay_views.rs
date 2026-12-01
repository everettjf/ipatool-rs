use super::views::{failure_view, label, muted};
use super::*;

#[derive(Clone, Copy)]
enum WorkflowAction {
    Checking,
    Export,
    AllowAccess,
    OpenSettings,
    ChooseIpa,
    Decrypt,
}

impl DesktopWindow {
    pub(super) fn fairplay_workflow_view(&self, cx: &mut Context<Self>) -> AnyElement {
        use ipatool_authorization::Status;

        let input = &self.fair.workflow_ipa;
        let task = self.workflow_task().filter(|task| {
            task.state.is_active()
                || !matches!(&task.request, JobRequest::FairPlay(FairPlayRequest::DecryptSaved { input: decrypted, .. }) if decrypted != input)
        });
        let busy = task.is_some_and(|task| task.state.is_active());
        let ready = matches!(self.fair.saved_authorization, Some(Ok(true)));
        let finished = task.is_some_and(|task| {
            task.state == TaskState::Succeeded
                && matches!(
                    &task.request,
                    JobRequest::FairPlay(FairPlayRequest::DecryptSaved { .. })
                )
        });
        let access_needed = task.is_some_and(|task| {
            task.failure.as_ref().is_some_and(|failure| {
                failure.kind == FailureKind::LocalAuthorizationRequired
                    && matches!(
                        task.request,
                        JobRequest::FairPlay(FairPlayRequest::PrepareAuthorization {
                            import: None
                        })
                    )
            })
        });
        let action = match (ready, access_needed, self.fair.authorization) {
            _ if self.fair.checking_saved_authorization
                || self.fair.saved_authorization.is_none() =>
            {
                WorkflowAction::Checking
            }
            (true, _, _) if input.as_os_str().is_empty() || finished => WorkflowAction::ChooseIpa,
            (true, _, _) => WorkflowAction::Decrypt,
            (false, true, Some(Status::NotRegistered | Status::NotFound)) => {
                WorkflowAction::AllowAccess
            }
            (false, true, Some(Status::RequiresApproval)) => WorkflowAction::OpenSettings,
            _ => WorkflowAction::Export,
        };

        let mut form = v_flex()
            .gap_4()
            .child(div().text_2xl().child("Decrypt an IPA offline"))
            .child(
                v_flex()
                    .p_4()
                    .gap_2()
                    .border_1()
                    .border_color(cx.theme().border)
                    .rounded_lg()
                    .child(div().child(match &self.fair.saved_authorization {
                        _ if self.fair.checking_saved_authorization => "Checking authorization",
                        Some(Ok(true)) => "Authorization ready",
                        Some(Ok(false)) => "Authorization needed",
                        Some(Err(_)) => "Saved authorization needs attention",
                        None => "Checking authorization",
                    }))
                    .when(!ready, |card| {
                        card.child(muted("Sign in to the Mac App Store with the account that obtained your IPA. Export saves this Mac’s existing FairPlay authorization once.", cx))
                    })
                    .when(ready && input.as_os_str().is_empty(), |card| {
                        card.child(muted("Choose an IPA obtained with this authorization.", cx))
                    })
                    .when(!ready && self.fair.authorization == Some(Status::Enabled), |card| {
                        card.child(muted("macOS approved local access. Export still needs to complete.", cx))
                    })
                    .when(matches!(action, WorkflowAction::OpenSettings), |card| {
                        card.child(muted("Allow IPATOOL-RS in Login Items & Extensions, then refresh access status here.", cx))
                    }),
            );
        if let Some(name) = input.file_name() {
            form = form.child(
                h_flex()
                    .gap_3()
                    .items_center()
                    .child(
                        v_flex()
                            .min_w_0()
                            .flex_1()
                            .gap_1()
                            .child(label("SELECTED IPA", cx))
                            .child(div().truncate().child(name.to_string_lossy().into_owned())),
                    )
                    .when(ready && !finished, |row| {
                        row.child(
                            Button::new("change-workflow-ipa")
                                .small()
                                .label("Change IPA…")
                                .disabled(busy)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.choose_workflow_ipa(window, cx);
                                })),
                        )
                    }),
            );
        }
        if let Some(task) = task
            && !(access_needed && self.fair.authorization == Some(Status::Enabled))
        {
            form = form.child(self.fairplay_workflow_result(task, cx));
        }
        form = form.child(self.fairplay_advanced_toggle(cx));
        if self.fair.advanced {
            form = form.child(self.fairplay_workflow_advanced(busy, cx));
        }

        let label = match action {
            _ if busy => "Working…",
            WorkflowAction::Checking => "Checking authorization…",
            WorkflowAction::Export
                if access_needed && self.fair.authorization == Some(Status::Enabled) =>
            {
                "Retry export"
            }
            WorkflowAction::Export => "Export authorization",
            WorkflowAction::AllowAccess => "Allow local access…",
            WorkflowAction::OpenSettings => "Open System Settings",
            WorkflowAction::ChooseIpa if finished => "Choose another IPA…",
            WorkflowAction::ChooseIpa => "Choose IPA…",
            WorkflowAction::Decrypt
                if task.is_some_and(|task| {
                    task.failure.is_some()
                        && matches!(
                            task.request,
                            JobRequest::FairPlay(FairPlayRequest::DecryptSaved { .. })
                        )
                }) =>
            {
                "Retry decryption"
            }
            WorkflowAction::Decrypt => "Decrypt IPA",
        };
        self.fairplay_scroll_body(form)
            .child(
                h_flex()
                    .p_4()
                    .gap_2()
                    .flex_wrap()
                    .items_center()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(div().flex_1())
                    .when(
                        matches!(action, WorkflowAction::OpenSettings) && !self.fair.advanced,
                        |row| {
                            row.child(
                                Button::new("refresh-workflow-access")
                                    .label("Refresh access status")
                                    .disabled(self.fair.authorization_busy)
                                    .on_click(
                                        cx.listener(|this, _, _, cx| {
                                            this.refresh_authorization(cx)
                                        }),
                                    ),
                            )
                        },
                    )
                    .child(
                        Button::new("run-ipa-workflow")
                            .primary()
                            .debug_selector(|| match action {
                                WorkflowAction::ChooseIpa => "fairplay-choose-ipa".into(),
                                WorkflowAction::AllowAccess => "fairplay-allow-access".into(),
                                WorkflowAction::OpenSettings => "fairplay-open-settings".into(),
                                _ => "fairplay-submit".into(),
                            })
                            .label(label)
                            .disabled(
                                busy || matches!(action, WorkflowAction::Checking)
                                    || (matches!(
                                        action,
                                        WorkflowAction::AllowAccess | WorkflowAction::OpenSettings
                                    ) && (self.fair.authorization_busy || self.account_busy())),
                            )
                            .on_click(cx.listener(move |this, _, window, cx| match action {
                                WorkflowAction::Export => {
                                    this.export_workflow_authorization(window, cx)
                                }
                                WorkflowAction::AllowAccess => this.change_authorization(false, cx),
                                WorkflowAction::OpenSettings => {
                                    this.open_authorization_settings(cx)
                                }
                                WorkflowAction::ChooseIpa => this.choose_workflow_ipa(window, cx),
                                WorkflowAction::Decrypt => this.submit_fairplay(window, cx),
                                WorkflowAction::Checking => {}
                            })),
                    ),
            )
            .into_any_element()
    }

    fn fairplay_workflow_result(&self, task: &TaskRecord, cx: &mut Context<Self>) -> Div {
        let id = task.id;
        let mut result = v_flex().gap_2();
        if let Some(failure) = &task.failure {
            result = result.child(failure_view(failure, cx));
        } else if let Some(outcome) = &task.outcome {
            result = result.child(div().child(outcome.summary.clone()));
            if let Some(artifact) = outcome.artifacts.iter().find(|artifact| {
                matches!(
                    artifact.kind,
                    ArtifactKind::DecryptedIpa | ArtifactKind::Authorization
                )
            }) {
                let path = artifact.path.clone();
                let reveal = if artifact.kind == ArtifactKind::DecryptedIpa {
                    "Show decrypted IPA in Finder"
                } else {
                    "Show authorization in Finder"
                };
                result = result.child(
                    h_flex().child(
                        Button::new("reveal-workflow-result")
                            .small()
                            .label(reveal)
                            .debug_selector(|| "fairplay-workflow-result".into())
                            .on_click(cx.listener(move |_, _, _, cx| cx.reveal_path(&path))),
                    ),
                );
            }
        } else {
            let progress = self
                .active
                .as_ref()
                .filter(|(active_id, _, _)| *active_id == id && task.state == TaskState::Running)
                .and_then(|(_, _, latest)| latest.lock().ok().map(|progress| *progress));
            let status = progress.map_or(task.state.label(), |progress| progress.stage.label());
            result = result.child(
                h_flex()
                    .items_center()
                    .gap_3()
                    .child(div().flex_1().child(format!("{} · {status}", task.title)))
                    .when(
                        matches!(task.state, TaskState::Queued | TaskState::Running),
                        |row| {
                            row.child(
                                Button::new("cancel-ipa-workflow")
                                    .small()
                                    .label("Cancel")
                                    .on_click(
                                        cx.listener(move |this, _, _, cx| this.cancel_task(id, cx)),
                                    ),
                            )
                        },
                    ),
            );
            if let Some(progress) = progress
                && let Some(total) = progress.total.filter(|total| *total > 0)
            {
                result =
                    result.child(
                        div()
                            .h(px(4.))
                            .w_full()
                            .rounded_full()
                            .bg(cx.theme().secondary)
                            .child(div().h_full().rounded_full().bg(cx.theme().primary).w(
                                relative((progress.completed as f32 / total as f32).clamp(0., 1.)),
                            )),
                    );
            }
        }
        result
    }

    fn fairplay_workflow_advanced(&self, busy: bool, cx: &mut Context<Self>) -> Div {
        v_flex()
            .gap_4()
            .child(self.guided_path(
                "Authorization file",
                "Choose an existing authorization.fpauth export. Keep it private.",
                &self.fair.authorization_file,
                false,
                false,
                cx,
            ))
            .child(h_flex().gap_2().flex_wrap()
                .child(Button::new("import-authorization")
                    .label("Import authorization")
                    .debug_selector(|| "fairplay-import-authorization".into())
                    .disabled(busy)
                    .on_click(cx.listener(|this, _, window, cx| this.submit_authorization_import(window, cx))))
                .child(Button::new("refresh-saved-authorization")
                    .small()
                    .label("Refresh saved authorization")
                    .disabled(self.fair.checking_saved_authorization)
                    .on_click(cx.listener(|this, _, _, cx| this.refresh_saved_authorization(cx))))
                .child(Button::new("saved-authorization-file")
                    .small()
                    .label("Show authorization file")
                    .on_click(cx.listener(|this, _, _, cx| {
                        let path = ipatool_rs::fairplay_authorization::saved_path(this.session.directory());
                        if path.is_file() {
                            cx.reveal_path(&path);
                        } else {
                            this.show_notice("Export or import FairPlay authorization first.", cx);
                        }
                    }))))
            .child(self.local_access_controls(cx))
            .child(self.guided_path("New output IPA (optional)", "By default, a separate .decrypted.ipa is created beside the input.", &self.fair.workflow_output, false, true, cx))
            .child(self.guided_path("New report file (optional)", "By default, a .decrypted.json report is created beside the input. It may contain private paths and identifiers.", &self.fair.workflow_report, false, true, cx))
            .child(h_flex().child(Button::new("auto-decrypt").selected(self.preferences.auto_decrypt)
                .label(if self.preferences.auto_decrypt { "Automatic decryption: On" } else { "Automatic decryption: Off" })
                .debug_selector(|| "fairplay-auto-decrypt".into()).on_click(cx.listener(|this, _, _, cx| this.toggle_auto_decrypt(cx)))))
            .child(muted("When enabled, new IPA downloads queue a separate decryption task in Downloads.", cx))
            .child(self.fairplay_advanced_tools(cx))
    }

    fn fairplay_advanced_toggle(&self, cx: &mut Context<Self>) -> Div {
        h_flex().child(
            Button::new("guided-advanced")
                .small()
                .debug_selector(|| "fairplay-advanced-options".into())
                .label(if self.fair.advanced {
                    "Hide advanced options"
                } else {
                    "Advanced options"
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fair.advanced = !this.fair.advanced;
                    cx.notify();
                })),
        )
    }

    fn fairplay_scroll_body(&self, form: Div) -> Div {
        v_flex().flex_1().min_w_0().min_h_0().child(
            v_flex()
                .id("fairplay-inputs")
                .track_scroll(&self.fair_scroll)
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    v_flex()
                        .w_full()
                        .max_w(px(868.))
                        .flex_shrink_0()
                        .p_6()
                        .child(form),
                ),
        )
    }

    pub(super) fn recovery_engine_control(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use ipatool_rs::fairplay_recover_capture::RecoveryEngine;
        h_flex().child(
            Button::new("recovery-engine")
                .small()
                .label(match self.fair.engine {
                    RecoveryEngine::Current => "Recovery: Current",
                    RecoveryEngine::Legacy => "Recovery: Legacy system profile",
                })
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fair.engine = match this.fair.engine {
                        RecoveryEngine::Current => RecoveryEngine::Legacy,
                        RecoveryEngine::Legacy => RecoveryEngine::Current,
                    };
                    cx.notify();
                })),
        )
    }

    fn local_access_controls(&self, cx: &mut Context<Self>) -> impl IntoElement {
        use ipatool_authorization::Status;
        let access = match self.fair.authorization {
            None => "Checking local access status...",
            Some(Status::Enabled) => {
                "Local access is approved. Preparation reads only the fixed App Store authorization databases when needed."
            }
            Some(Status::NotRegistered) => {
                "Local access is not enabled. If macOS protects these files, allow access here, then approve IPATOOL-RS in System Settings."
            }
            Some(Status::RequiresApproval) => {
                "macOS is waiting for administrator approval. Allow IPATOOL-RS in Login Items & Extensions, then refresh this status."
            }
            Some(Status::SigningRequired) => {
                "Protected access requires the Developer ID signed app."
            }
            Some(Status::Unsupported) => "Protected access requires macOS 13 or later.",
            Some(Status::NotFound) => {
                "macOS could not locate an active helper for this app. Keep the complete signed app in Applications, then register local access or refresh its status."
            }
        };
        let enabled = !self.fair.authorization_busy && !self.account_busy();
        v_flex()
            .gap_2()
            .child(div().child("Local authorization access"))
            .child(muted(access, cx))
            .child(
                h_flex()
                    .gap_2()
                    .when(
                        matches!(
                            self.fair.authorization,
                            Some(Status::NotRegistered | Status::NotFound)
                        ),
                        |row| {
                            row.child(
                                Button::new("allow-local-access")
                                    .small()
                                    .label("Allow local access...")
                                    .disabled(!enabled)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.change_authorization(false, cx)
                                    })),
                            )
                        },
                    )
                    .when(
                        self.fair.authorization == Some(Status::RequiresApproval),
                        |row| {
                            row.child(
                                Button::new("authorization-settings")
                                    .small()
                                    .label("Open System Settings")
                                    .disabled(!enabled)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_authorization_settings(cx)
                                    })),
                            )
                        },
                    )
                    .child(
                        Button::new("refresh-local-access")
                            .small()
                            .label("Refresh access status")
                            .disabled(!enabled)
                            .on_click(cx.listener(|this, _, _, cx| this.refresh_authorization(cx))),
                    )
                    .when(
                        matches!(
                            self.fair.authorization,
                            Some(Status::Enabled | Status::RequiresApproval)
                        ),
                        |row| {
                            row.child(
                                Button::new("remove-local-access")
                                    .small()
                                    .label("Remove access")
                                    .disabled(!enabled)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.change_authorization(true, cx)
                                    })),
                            )
                        },
                    ),
            )
    }

    pub(super) fn fairplay_sample_view(&self, cx: &mut Context<Self>) -> AnyElement {
        let step = self.fair.setup_step;
        let mut form = v_flex()
            .gap_4()
            .flex_shrink_0()
            .child(div().text_2xl().child("Prepare a model with a sample"));
        form = form.child(
            h_flex().gap_2().flex_wrap().children(
                [
                    "1. Prepare this Mac",
                    "2. Choose sample files",
                    "3. Review and prepare",
                ]
                .into_iter()
                .enumerate()
                .map(|(index, text)| {
                    div()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(if step as usize == index {
                            cx.theme().secondary
                        } else {
                            cx.theme().background
                        })
                        .child(text)
                }),
            ),
        );
        match step {
            0 => {
                form = form.child(v_flex().p_4().gap_3().rounded_lg().border_1().border_color(cx.theme().border)
                        .child(div().child("Before you continue"))
                        .child(muted("1. Sign in to the Mac App Store with the Apple account that owns your IPA. Signing in only inside IPATOOL-RS does not prepare this Mac's authorization.", cx))
                        .child(muted("2. Install an iPhone or iPad app through the Mac App Store and open it once. Choose an app offered for this Mac.", cx))
                        .child(muted("3. Download the same app/version's encrypted IPA with the same account. An IPA by itself is not enough for initial setup.", cx))
                        .child(muted("Preparation checks this Mac's authorization format and validates the model with your sample IPA. Unsupported or ambiguous authorization data stops preparation; creating a new account does not guarantee success.", cx))
                        .child(muted("Already have a model? Continue and import it under Advanced options with a sample IPA. No local collection is needed for an import.", cx))
                        .child(muted("This Mac's authorization format must be supported. Local access uses a separate signed helper; this interface stays unprivileged. No Apple password is sent to the helper.", cx)));
                form = form.child(self.local_access_controls(cx));
            }
            1 => {
                form = form
                        .child(self.guided_path("Installed iPhone or iPad app (.app)", "Choose the application installed through this Mac's App Store. This is not the downloaded IPA.", &self.fair.app, true, false, cx))
                        .child(self.guided_path("Matching downloaded IPA — required", "Choose the same app/version personalized for the same Mac App Store enrollment.", &self.fair.input, false, false, cx))
                        .child(muted("The app creates a private working folder automatically. Collection, model creation, and sample validation run in sequence. Temporary captures and sample plaintext are removed afterward.", cx));
            }
            _ => {
                let name = |field: &Entity<InputState>| {
                    PathBuf::from(field.read(cx).value().as_str())
                        .file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                        .unwrap_or_else(|| "Not selected".into())
                };
                form = form.child(v_flex().p_4().gap_3().rounded_lg().border_1().border_color(cx.theme().border)
                        .child(div().child("Ready to prepare"))
                        .child(muted(if self.fair.model.read(cx).value().is_empty() { format!("Installed app: {}", name(&self.fair.app)) } else { format!("Existing model: {}", name(&self.fair.model)) }, cx))
                        .child(muted(format!("Sample IPA: {}", name(&self.fair.input)), cx))
                        .child(muted(if self.fair.model.read(cx).value().is_empty() { "Collect local authorization → create model → process and check sample IPA → save reusable model." } else { "Validate the imported model with the sample IPA → save reusable model. No local collection will run." }, cx))
                        .child(muted("Your original files are preserved. The sample is checked against all available plaintext page hashes before the model is saved privately. Missing verification is reported. These checks do not verify Apple's signature.", cx)));
            }
        }
        if step == 1 {
            form = form.child(self.fairplay_advanced_toggle(cx));
            if self.fair.advanced {
                form = form.child(self.recovery_engine_control(cx))
                        .child(muted("Normally use Current recovery and leave these fields empty. Importing a model validates it with your sample IPA. Compatibility images, startup profiles and IOKit data are only used by explicit Legacy recovery; they are never tried after a Current failure.", cx));
                for (title, input, directory) in [
                    (
                        "Existing model to validate and save (optional)",
                        &self.fair.model,
                        false,
                    ),
                    (
                        "Source fairplayd image (optional)",
                        &self.fair.fairplayd,
                        false,
                    ),
                    (
                        "Compatibility fairplayd image (if requested)",
                        &self.fair.compat,
                        false,
                    ),
                    ("Startup profile (optional)", &self.fair.startup, false),
                    ("IOKit selector data (optional)", &self.fair.iokit, false),
                    (
                        "System authorization directory (optional)",
                        &self.fair.system_state,
                        true,
                    ),
                    (
                        "Shared authorization directory (optional)",
                        &self.fair.shared_state,
                        true,
                    ),
                    ("ADI directory (optional)", &self.fair.adi_state, true),
                    (
                        "Hardware identifier file (optional)",
                        &self.fair.iomac,
                        false,
                    ),
                ] {
                    if self.fair.engine
                        == ipatool_rs::fairplay_recover_capture::RecoveryEngine::Current
                        && matches!(
                            title,
                            "Source fairplayd image (optional)"
                                | "Compatibility fairplayd image (if requested)"
                                | "Startup profile (optional)"
                                | "IOKit selector data (optional)"
                                | "ADI directory (optional)"
                        )
                    {
                        continue;
                    }
                    form = form.child(self.path_control(title, input, directory, false, cx));
                }
                form = form
                    .child(label("Network interface", cx))
                    .child(Input::new(&self.fair.interface))
                    .child(label("Source macOS version override (optional)", cx))
                    .child(Input::new(&self.fair.product_version))
                    .child(label("Source system build override (optional)", cx))
                    .child(Input::new(&self.fair.build_version));
                if self.fair.engine == ipatool_rs::fairplay_recover_capture::RecoveryEngine::Legacy
                {
                    form = form
                        .child(label("Legacy phase timeout, seconds (1–3600)", cx))
                        .child(Input::new(&self.fair.timeout));
                }
            }
        }
        self.fairplay_scroll_body(form)
            .child(
                Button::new("back-to-ipa-workflow")
                    .small()
                    .label("Back to Decrypt IPA")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_decryption_workflow(None, window, cx);
                    })),
            )
            .child(
                h_flex()
                    .p_4()
                    .gap_3()
                    .flex_wrap()
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(cx.theme().border)
                    .child(
                        muted("Progress and results appear in Downloads.", cx)
                            .text_sm()
                            .flex_1(),
                    )
                    .when(step > 0, |row| {
                        row.child(
                            Button::new("setup-back")
                                .label("Back")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.fair.setup_step = this.fair.setup_step.saturating_sub(1);
                                    this.fair_scroll.set_offset(Default::default());
                                    cx.notify();
                                })),
                        )
                    })
                    .child(
                        Button::new("fairplay-results")
                            .label("View results")
                            .debug_selector(|| "fairplay-results".into())
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.page = Page::Downloads;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("run-guided-fairplay")
                            .primary()
                            .debug_selector(|| "fairplay-submit".into())
                            .label(match step {
                                0 => "Continue",
                                1 => "Review preparation",
                                _ => "Prepare and save model",
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if step < 2 {
                                    this.setup_next(cx);
                                } else {
                                    this.submit_fairplay(window, cx);
                                }
                            })),
                    ),
            )
            .into_any_element()
    }

    fn fairplay_advanced_tools(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_2()
            .child(
                h_flex().gap_2().flex_wrap().children(
                    [
                        (FairMode::Inspect, "Inspect files"),
                        (FairMode::Collect, "Collect only"),
                        (FairMode::Recover, "Recover only"),
                        (FairMode::Decrypt, "Choose model manually"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(index, (mode, text))| {
                        Button::new(("expert-step", index))
                            .small()
                            .label(text)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.set_fair_mode(mode, window, cx)
                            }))
                    }),
                ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .flex_wrap()
                    .child(
                        Button::new("sample-setup")
                            .small()
                            .label("Prepare a model with a sample")
                            .on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.open_setup(None, window, cx)
                                }),
                            ),
                    )
                    .child(
                        Button::new("saved-model-folder")
                            .small()
                            .label("Show private model folder")
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.reveal_path(&this.session.directory().join("fairplay-models"));
                            })),
                    ),
            )
    }
}
