# Shared application and desktop validation matrix


## Single-page decryption and native desktop checks (2026-11-30)

On macOS 27.2, the 900×650 native `gui-test` preview went from initial
authorization setup to the native IPA picker, real offline processing of a
synthetic encrypted package, and Finder selection of the result. Both
manual and download-triggered decryption processed two independent encrypted
images and four pages. Both reports confirmed all available pre-encryption
hashes, and both original IPAs remained in place.

The same native preview exercised public search and application details,
fixture sign-in with a verification code, restoration of the pending download,
explicit version selection and metadata, download progress, cancellation and
retry, Library paging and filtering, saving the default directory, and removing
the fixture credentials while retaining task history and downloaded files. The updated
build restored saved tasks after restart and opened the previous automatic
decryption result from the original download. Opening an empty Library during a
transfer now shows a waiting state and starts the purchase lookup automatically.

A Developer ID signed candidate looked up a live public catalog result and
imported the synthetic authorization through Advanced options after the helper
was removed. Its protected export attempt, using temporary user-approved
access, reproduced the installed release's launchd `EX_CONFIG` failure. Moving
the candidate's helper to Apple's example bundle location did not change the
failure, so that packaging experiment was reverted. The temporary test
registration was removed and the previous installed app was restored.

Background Task Management reused the previous service record without its
parent bundle path. A separate, newly registered Developer ID signed diagnostic
daemon responded over XPC. It was unregistered and removed. Changing only the
project's service identifier to the new FairPlay authorization identifier
allowed the scoped helper to start and export real authorization. The app
bundle identifier, signing team, executable location, XPC requirements, and
protected-file rules were unchanged.

Computer Use drove the signed candidate from the first-run export action to
the native IPA picker and Finder selection of the resulting file. The helper
was unregistered before decryption. The selected real IPA covered 18 encrypted
images and 125,348 pages. The same export also decrypted a second real IPA
through the ARM64 CLI, covering 19 images and 53,692 pages. Both reports
verified all available pre-encryption plaintext hashes. Output archive
integrity and preservation of both original encrypted inputs passed. The
export used mode 0600 in a 0700 directory. Temporary live data was cleaned and
the previous notarized app was restored.

Final local checks passed 499 library, 46 CLI, 8 helper, and 51 GUI tests
with 71 opt-in library tests ignored. Formatting, strict default and GUI-test
Clippy, shell script validation, and the Developer ID release bundle's deep
signature and service configuration checks passed. The local signed candidate
was not submitted for notarization.

To reproduce the offline preview on macOS, create a private state directory with
a `.ipatool-gui-fixtures` marker containing `local-only` followed by a newline.
Set `IPATOOL_GUI_FIXTURE_OUTPUT` to the absolute path of its nonexistent
`fixture-input` child and run
`cargo test --lib write_desktop_authorization_fixture -- --ignored`. Then
run `cargo run --features gui-test --bin ipatool-gui` with
`IPATOOL_STATE_DIR` set to the test state and `IPATOOL_GUI_PREVIEW=fixtures`.
In this preview, Export prepares the public synthetic authorization with the
shared import code. The native offline decryption code is unchanged. No Apple
account, private database, or network request is required by the preview.

## Published desktop acceptance (2026-11-03)

The signed/notarized v0.3.0 Apple Silicon desktop passed public-archive extraction,
actual Homebrew cask installation, executable byte identity, deep signatures,
stapled-ticket validation, Gatekeeper and native launch. Saved account loading
and account-region selection passed without displaying the account name. A real
advanced model import passed complete available sample page hashes, private
permissions and cleanup; the model remained ready after installation/relaunch.
The helper stayed stopped. The exact release source passed all five main CI jobs
and native release CI. See the [release record](PORTING.md#version-030-desktop-and-homebrew-release-2026-11-03).
The earlier sections retain their historical fixture and acceptance scope.

Status: final local and CI validation, 2026-10-28. Keep this matrix aligned
with [the implementation plan](CLI_GUI_IMPLEMENTATION_PLAN.md). A test proves
only the behavior it exercises; fixture and public-catalog evidence do not close
account/private-data gates. All work remains on `codex/gpui-catalog` / PR #7.

## Architecture and compatibility

| Requirement | Current evidence | Remaining work |
| --- | --- | --- |
| Shared account, library, download, FairPlay services | `src/application/`; CLI and GUI call shared functions directly. Current CLI retry/output/parser and MCP schema/error fixtures pass; MCP retains its own retry policy. | Live CLI/GUI account comparison remains a controlled-account gate. |
| Default build does not depend on GPUI | Optional `gui` feature; separate GUI binary. Final locked normal dependency graph excludes GPUI and its optional controller-test support dependencies. | Recheck if feature wiring changes. |
| Explicit credential configuration, compatible storage | Instance-scoped construction; encrypted-store wrong-unlock and revoke fixtures. | System Keychain interaction through signed app; portable credential UX. |
| Store request bytes unaffected by GUI features | Three pinned guest request comparisons pass in both final default and GUI-test suites after deterministic object serialization. | Private Store operation under the signed bundle identity remains open. |
| CLI replacement behavior preserved; GUI avoids overwrites | Desktop IPA and PKG collision fixtures pass. Native synthetic queue/cancellation/completion and inspection-report collision/retry passed. | Real IPA/PKG output verification remains a live gate. |
| Account/storefront ownership | Generation, external credential-replacement and refresh-identity fixtures pass. Native same-account reauthentication resumed the original queue once. | Controlled-account storefront and expired-session checks. |

## Interaction and recovery

| Requirement | Current evidence | Remaining work |
| --- | --- | --- |
| Four pages, stable primary actions | Actual normal/narrow captures; populated Library and task-state native fixture walkthroughs; rendered account/download/FairPlay/detail footer bounds tests. | Native portable desktop interaction and private processing remain separate gates. |
| Public search, automatic/manual identity modes | Catalog recognition/override fixtures; 20-schedule stale-response/clear and rapid platform/region refresh controller tests. Public Mac / US searches and the rebuilt signed CLI iOS / US lookup passed. Native 900×650 fixtures verified region name/code search, exact code priority, Enter/Escape, account-region browsing, and platform-triggered refresh without another Search click. | No remaining account-free search gate identified. |
| Keyboard list selection and download entry | Native Down/Enter/cancel passed. Final signed release verified Tab/Shift-Tab, Enter on mode/download/Cancel buttons, restored download-button focus, Command-F, Command-Comma, Escape and Command-W. Challenge subscriptions/focus and secret-input replacement pass controller tests and native synthetic walkthroughs. | Full screen-reader support remains an upstream gap; portable keyboard interaction is unverified. |
| Dark appearance and compact navigation | One neutral graphite palette and a full-height workspace, without a top toolbar. Sidebar/dialog surfaces are brighter than the content, selections and hover states are gray, and primary actions/focus retain blue. Account/settings/sidebar controls are anchored at the bottom of navigation; narrow/collapsed windows retain a 56-point icon rail with tooltips. Native signed-release search, empty account/settings sheets, FairPlay navigation and collapse/restore passed. White primary-button text has approximately 5.65:1 contrast; secondary text on selected rows has 4.95:1. | Historical light, blue-tinted dark captures and earlier toolbar layouts are superseded; platform rendering remains a separate gate. The GPUI palette is an opaque approximation, not native dynamic AppKit material. |
| Login, verification, unlock, reauthentication | Shared protocol and GPUI fixtures; native fake-password/code focus/submit flow and same-account queue resumption passed. Code challenge cannot be replaced by Load saved account. | Dedicated native passphrase-only unlock and primary-action continuation passed with synthetic services; controlled-account live check remains last. |
| Library pagination/filter/offer and selection | Native six-page fixture: filter, next page with no matches, clear, Home/End selection and scroll passed. Native version 119 selection/metadata passed; all 20 IDs visible. Narrow footer test includes 200 version choices and an error. | Latest populated 900×650 Library capture passed; portable native interaction remains open. |
| Download platform and account region | Initial login/load and changed identity/storefront select the account region and refresh results. Same-account refresh preserves an explicit override. Cross-region catalog and download warnings explain possible download failure; the catalog provides a return action. Login retains a pending download's original source-region snapshot. Download sheets expose all six targets; changing target clears prior version IDs/metadata while retaining the output. The queued request uses the reviewed platform. Account-region catalog preflight errors retain only a validated region code, without private error context. Native narrow screenshots show browsing/account-region differences and the fixed footer. | Real Store availability/entitlement and successful package transfer remain live gates. |
| Immutable queued request and bounded progress | Native version-100 pause followed by independent Latest enqueue; same-account continuation ran first once, cancellation acknowledged, second completed. Original version/license choices remained separate. | Real Store/package processing gate remains open. |
| Safe transfer cancellation | Stalled localhost body stopped in under two seconds; verified received bytes retained. | Recheck final build and account/package processing latency. |
| Verified download resume | Account/request/URL and file digests, ETag/Last-Modified and validated ranges pass localhost fixtures, including changed-validator/total rejection before partial bytes are overwritten. Native synthetic restart/retry preserved editable request choices. | Real Store URLs and server validators remain a live gate; synthetic UI downloads do not exercise HTTP resumption. |
| Safe guest cancellation | Explicit opt-in synthetic active-guest test passed against pinned Unicorn. | No claim of arbitrary private guest cancellation coverage. |
| Safe processing/publication | Cooperative copy/hash/page/checkpoint loops; cancellation-aware ZIP writer; protected publication; destination collision tests. First-time range/FCS waits have stalled-header/body cancellation fixtures. Recovery fixtures passed 113 active tests; resource fixtures passed 27. | Real private processing remains a separate gate. |
| Durable task recovery | Interrupted/schema/privacy fixtures; native relaunch preserved cancelled and completed tasks without executing them. Explicit retry restored version 119, then a new version-118/license-opt-in task completed. | Native failed-inspection retry restored editable IPA/model/report parameters and completed with a new report path. Crash interruption remains fixture/controller evidence. |
| No secret state in task journal | Allowlisted failures; transient doctor details skipped; privacy fixture passed. | Review final screenshots/logs/files before staging. |
| Quit with active work | Native Command-Q/decline/continue/confirm stopped a fixture download and persisted Cancelled; inventory verified termination. Native account and download completion before confirmation preserved the prompt. Global lifecycle bindings work in modal focus. GPUI regressions cover deferred pending-download continuation and missing-worker race. | Native Library/version/revoke completion callbacks also preserved the quit prompt; declining after revoke closed stale account sheets. System credential prompts remain a live check. TestPlatform quit is a no-op. |
| Accessibility | Native AX exposes window chrome, not the custom controls. | Document upstream gap; do not claim screen-reader support. |

## FairPlay and delivery

The 2026-11-03 controlled Apple Silicon acceptance supersedes earlier synthetic-only
status for the primary FairPlay journey. The notarized GUI completed real setup,
then a different fresh download automatically reused the saved model after
restart and collection-access removal. The two IPAs covered 37 encrypted images /
179,040 pages with full available plaintext hashes and 16,546 member-content
comparisons against pinned UnfairPlay. Native mismatch, missing access,
cancellation/cleanup and output collision/preservation checks also passed. See
[the detailed acceptance record](PORTING.md#real-fairplay-acceptance-2026-11-03).

| Requirement | Current evidence | Remaining work |
| --- | --- | --- |
| Inspect, collect, recover, model decryption | Shared application adapters; native forms and task results. | Mode-specific App/IPA/capture/file-output/directory-output regression passed. Native synthetic selector mismatch and matched prerequisites, report collision, explicit retry and decryption-input handoff passed. The controlled macOS primary setup/decryption/reuse journey passed; broader enrollment/platform support remains open. |
| Private report and output preservation | Doctor reports stage privately and publish without replacement. Final full suites include output/report rollback/collision fixtures. Native synthetic report collision preserved the file; edited-path retry succeeded and reports had mode 0600. | Both real outputs passed plaintext hashes and matched reference member contents; the live collision preserved existing artifacts. |
| Pickers/drop inputs and artifact handoff | Native path pickers, typed drop targets, completed IPA to inspection. | Native model file and directory selection passed. Checked IPA/model handoff to decryption review passed without starting work. The signed primary GUI completed a real protected snapshot and model publication. |
| Expert command disposition | [GUI_FAIRPLAY.md](GUI_FAIRPLAY.md) inventories supported journeys, all retained expert CLI commands, combined download flags, and startup-profile exclusions. | Reconcile with final PR scope. |
| Native macOS bundle | Debug and release bundles built; Info.plist linted; strict ad hoc signatures passed; actual launch succeeded; application icon decoded natively. | Final debug/release rebuilds and strict signatures passed. Public release launch and native controls passed. The notarized bundle identity completed saved-account loading and a fresh entitled IPA download; live 2FA/session gates remain separate. |
| Release CLI | v0.3.0 signed/notarized archive passed version, signature, public catalog and controlled Store checks; the Homebrew upgrade passed `brew test` and byte identity. | Published CLI returns 0.3.0; broader account gates remain open. |
| Portable desktop builds | Native Linux x86_64 and Windows MSVC x86_64 CI passed shared fixtures, deterministic GUI controllers, strict Clippy and GUI linking. macOS CI also passed its app-bundle build/signature checks. Windows GNU GUI cross-build and strict all-targets Clippy passed locally. See the exact run in PORTING. | Native Linux/Windows desktop and account interaction remain open. GUI CI builds are debug executables; GUI distribution/release packaging is separate. |
| Complete local regression | Current default suite: 497 library + 45 CLI + 8 helper passed, 70 library tests ignored. GUI-test adds 46 passing desktop tests, including iOS startup over old macOS preferences, one-time setup and automatic follow-up. Strict default, production-GUI and GUI-test all-targets Clippy passed; the Developer ID release bundle and ARM64 CLI were rebuilt. The prior source `ca1f433` passed [all five native CI jobs](https://github.com/everettjf/ipatool-rs/actions/runs/40824972940); reusable-setup CI is tracked separately in PR #7. | Real desktop/account/private processing and distribution remain distinct gates. Repeat affected checks if source changes. |
| Reviewable PR, no main merge | Reviewed changes and current native screenshot pushed to `codex/gpui-catalog` / PR #7 after local verification. Shared workflows and desktop changes are recorded separately. | Keep remaining gates explicit; never merge main in this task. |
| Final controlled-account/private gates | The controlled native GUI loaded its saved account, downloaded entitled IPAs, prepared a real model, and automatically decrypted a different fresh IPA after relaunch and helper removal. | Continue only the remaining authorized manual checks after autonomous verification. User-reported sign-in does not close live 2FA, entitlement, package, or private processing gates. |

## Final controlled-account checks

These are the remaining manual gates, not evidence of completed live validation.
Use a controlled account and the native production GUI with a private state and
output directory. Select **Use encrypted file storage** before sign-in to keep
test credentials in that directory. A state-directory override does not isolate
the system Keychain's existing shared ipatool service; test that storage option
separately and only with the user's authorization. Enter secrets directly in the
GUI, never in a command, screenshot, PR, or test report.

1. Start from a public result's **Sign in to download...** action. Complete login
   and any actual verification challenge; confirm the pending app/offer survives.
   If Apple does not request 2FA, leave the live 2FA gate open.
2. Browse a purchased app and its versions. Download an already owned IPA and a
   Mac offer that actually returns a PKG into new paths. Check artifact identity,
   completion, reveal, cancellation acknowledgement, and explicit retry. Do not
   infer package type from the public catalog or use a paid checkout.
3. Quit/relaunch, load the encrypted saved account, try an incorrect passphrase,
   then unlock correctly. Confirm task history remains usable and no interrupted
   job starts automatically. Test real expired-session continuation only when a
   genuine expiration can be observed; synthetic coverage does not close it.
4. In a separately authorized system-Keychain check, verify the signed bundle's
   OS approval, account access and local credential removal. Removal affects the
   shared saved credentials; it is not an Apple server-session revocation.
5. With authorized exact-build app/SINF/capture/model materials, inspect, collect
   or recover, and decrypt into new outputs/reports. Verify resulting content and
   report permissions. Record denied private-state access or unsupported builds
   accurately; do not run the entire GUI as root or treat a prerequisite check as
   successful decryption.

Report only the affected step, non-secret error title and observed outcome.
Keep credentials, downloaded account packages, captures, models and detailed
private reports outside Git and public issue/PR attachments. Native Linux and
Windows desktop interaction and screen-reader support remain distinct platform
gates; they are not established by the macOS walkthrough above.

## Guided FairPlay follow-up

The four steps now explain preparation, optional versus required inputs, outputs,
and explicit result handoff. Native normal/narrow fixture captures are in the
[screenshot gallery](screenshots/fixtures/README.md). The 900×650 controller test
checks both footer actions in all four steps and proves step/results navigation
and an empty-input check do not enqueue private work. Readiness presentation tests
distinguish IPA-only inspection, matched models, and requirements needing attention.
A synthetic IPA without authorization data also exercised the shared diagnostic adapter: the result explained the missing data, kept technical details collapsed, and opened step 2 without collecting private files. Restarted history explained that detailed diagnostics are transient.
Final local checks passed 454 library + 45 CLI + 39 desktop tests, strict Clippy
for default/GUI/GUI-test, formatting, and signed GUI debug/release builds.

Run 40819067700 for the previous account-region revision passed four jobs and
failed only the Windows account-region fixture's missing backend setup. That
fixture now selects the synthetic backend explicitly. This does not change the
production Windows encrypted-store default. Guided source `0758f8b` passed
[all five native jobs](https://github.com/everettjf/ipatool-rs/actions/runs/40822892531),
including the Windows correction and 39 desktop tests on each GUI host. That run
predates the direct downloaded-IPA shortcut.
Private processing and distribution gates remain open.

## Downloaded IPA decryption entry

Completed package artifacts with an `.ipa` extension (case-insensitive) offer
Decrypt IPA... alongside compatibility inspection. The controller test clicks the
rendered action at 900×650, verifies PKG exclusion, clears stale model/output/report
values, and proves no job starts until a model is selected and submitted. The
synthetic request retains the chosen input and uses separate default output/report
paths; the original fixture bytes remain unchanged. Local default tests passed
454 library + 45 CLI cases (70 ignored); GUI-test passed 40 tests. Strict default,
GUI, and GUI-test Clippy, formatting, and signed GUI bundle builds passed. Native
screenshots remain synthetic and do not establish successful private decryption.

## Reusable FairPlay setup and automatic download follow-up

The new primary journey is one-time preparation, then automatic saved-model reuse.
Four synthetic crypto/service tests cover real sample import/decryption, reuse for
another application key within the same enrollment, missing/mismatched models,
conflicting candidates, receipt/model tampering, private permissions/symlinks,
output collision, mid-validation cancellation/cleanup, and conservative report
validation. They contain no real account material. Four additional desktop tests
cover review-before-start, model readiness, independent download/decryption tasks,
setting snapshots/persistence, idempotent parent links, no restart replay,
cancellation suppression, PKG/already-decrypted exclusion and missing-model handoff.
An allowlisted-failure test excludes private causes from history.

Local checks passed **459 library + 45 CLI + 44 desktop = 548 active tests**,
with 70 opt-in library tests ignored. Formatting and strict all-targets Clippy
passed for default, production GUI and GUI-test configurations. Apple Silicon CLI
and ad hoc signed debug/release GUI bundles rebuilt successfully. Native 900×650
fixture captures verified the home, all setup stages, final advanced timeout field,
fixed footer, successful synthetic download and separate missing-model task.
The native harness disables private setup; positive cryptographic reuse is tested
in the synthetic service suite. New-head portable CI is tracked in PR #7.

The authorized real preparation and independent download/reuse gates passed on
2026-11-03; see the acceptance record above. Explicit import also passed in the
signed v0.3.0 production bundle: the real sample passed complete available page
hashes, the private model matched its source bytes, and temporary staging was
removed without enabling collection access. Windows managed private storage
awaits ACL support; Linux/Windows live
interaction and broader account/enrollment gates remain open. Synthetic suites
and screenshots alone do not establish those gates.

## iOS startup default

The desktop starts Explore and Library with iOS (iPhone), overriding the target
stored by older preferences while retaining the other settings. A constructor
regression seeded saved macOS settings and a Mac download request, verified iOS
startup, preserved region/output/automatic-decryption settings and the original
Mac request, and confirmed manual platform switching remains available. The
focused test and all 549 active local tests passed, along with formatting,
strict default/GUI/GUI-test Clippy and signed macOS debug/release bundle builds.
