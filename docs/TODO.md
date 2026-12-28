# Remaining work

The CLI and desktop release target is macOS on Apple Silicon. See [PORTING.md](PORTING.md) for prior platform coverage and verification evidence.

## Verified so far

- Carryseed's optional Mac-side browser recognizes the 0.7.0 integration protocol and completed
  public iPhone catalog searches with artwork on Apple Silicon. With an existing local account,
  the CLI installed through a temporary Homebrew formula completed free-license acquisition,
  download, full plaintext verification, and Carryseed installation for ScriptWidget and
  Runestone. Both icons appeared on an iPhone Duo. A third free app, iVim 2.55, was acquired
  through the same signed-in CLI, downloaded with full plaintext verification, installed and
  opened to its Vim buffer on the iPhone Duo. ScriptWidget opened to its own "Library
  Unavailable" screen and returned Home; Runestone stayed on a blank first screen. Those two
  app runtime failures remain Carryseed compatibility issues. The user completed a
  manual GUI sign-in on the notarized 0.7.0 candidate; the window showed Signed in, the
  Homebrew CLI loaded the same stored account, and an authenticated purchase-history request
  succeeded. First-time resource preparation and 2FA were exercised with isolated synthetic
  desktop fixtures; their real-account paths remain unverified.
  The notarized 0.7.0 desktop bundle opens from the build directory. A local-file Homebrew cask
  installed it into `/Applications`; the window opened, and Load saved account restored the
  signed-in state. The installed bundle passed Developer ID signature, Gatekeeper and stapled
  notarization checks outside the restricted test sandbox. An earlier launch stall also affected
  the published 0.3.6 cask on this host, but both versions subsequently opened normally.

- Controlled-account login without a 2FA challenge, an already owned purchase, a new free-app purchase, purchase history, version metadata, and authenticated MCP `list_purchases` and `purchase_app`.
- Real native Mac PKG downloads, including ScriptWidget, with package and application inspection. ScriptWidget's Mac offer was a PKG.
- A compatible iPhone app's Mac offer: TouchLink downloaded as a valid IPA with a nonempty SINF on Apple Silicon. PhonePad's Mac offer was a PKG, while its iPhone offer downloaded as an IPA.
- The published `v0.1.0` Apple Silicon macOS archive is Developer ID signed and Apple notarization returned `Accepted` with zero issues. Its signed executable is byte-identical to the notarized ZIP payload and passed a public catalog search and controlled-account purchase-history request. The Homebrew tap fetched and installed the archive, passed style, strict audit, and `brew test`, retained a valid signature, and completed an account-backed purchase-history request. Preview.2 previously passed TouchLink version listing, version metadata, and IPA download. Preview.1's hardened runtime blocked the cached Unicorn library and its JIT; later versions include the two required runtime entitlements. The 0.1.0 release does not close the gates below.
- v0.3.0 passed 596 active local tests (497 library, 45 CLI, 8 helper, 46 GUI), formatting, strict default/GUI/GUI-test Clippy and ARM64 release builds. The 70 ignored library tests are opt-in checks, not a count of known failures. Five main platform CI jobs and native release CI passed; the public CLI and desktop were installed through Homebrew and verified.

## GPUI desktop

The shared CLI/GUI workflow architecture, implementation milestones,
and acceptance criteria are in [CLI_GUI_IMPLEMENTATION_PLAN.md](CLI_GUI_IMPLEMENTATION_PLAN.md).
Rust package publication and a workspace split are deferred. Implementation
checkboxes and local/CI evidence do not close the separate live-validation gates.

- [ ] Validate screen-reader accessibility and keyboard navigation. The pinned GPUI build's macOS accessibility tree currently exposes the window chrome but not the custom catalog controls.
- [x] Clarify iOS/platform selection and browsing versus account regions: refresh catalog results after filter changes, offer a searchable region dropdown and editable download target, and identify account-region catalog misses before package transfer. Real authenticated downloads remain a separate gate.
- [x] Default public browsing to the loaded account's region, preserve explicit overrides during same-account refresh, and display a persistent cross-region download warning with a return-to-account-region action.
- [x] Publish and verify v0.3.0: Developer ID signed/notarized Apple Silicon desktop ZIP and Homebrew cask alongside the three CLI archives. All five main CI jobs, native release CI, four public archive checksums, strict formula/cask audits, actual CLI upgrade/test, GUI installation/trust checks and model preservation passed. See the [release record](PORTING.md#version-030-desktop-and-homebrew-release-2026-11-03).
- [x] Publish and verify v0.3.3: CI packaging, Apple notarization, all public archive checksums, Homebrew formula and cask audits and installation, and the live website links passed. See the [release record](PORTING.md#version-033-release-2026-12-01).
- [x] Publish and verify v0.3.4: platform and release CI, Apple notarization, public archive checksums, Homebrew formula and cask audits and upgrades, and the official website download redirect passed. See the [release record](PORTING.md#version-034-release-2026-12-01).
- [ ] Finish fixture and live validation of the implemented account, download, and FairPlay desktop workflows, including 2FA, credential-store access, task recovery, safe cancellation, and output selection. Keep manual account/private-data checks last.
- [x] Complete the controlled macOS Apple Silicon FairPlay processing and interruption walkthroughs (2026-11-03): real setup, verified sample, automatic independent reuse after restart, cancellation cleanup, access removal and output preservation. See the acceptance record below.

- [x] Add a reviewed one-time FairPlay preparation guide, advanced validated-model import, private selector-bound model reuse, and independent automatic decryption after new IPA downloads. Advanced parameters/tools are collapsed and actions remain visible at 900×650. Synthetic crypto/controller tests and native captures pass; real macOS acceptance is recorded below.
- [x] Validate real one-time setup followed by a different matching IPA download, automatic decryption after relaunch, content checks, cancellation and collision protection on macOS Apple Silicon. Explicit model import also passed against the signed v0.3.0 production bundle, with complete available sample hash coverage, private storage and temporary cleanup; same Apple ID alone does not prove matching enrollment.

### FairPlay completion sequence (2026-11-01)

The detailed dependencies and exit evidence are in the
[FairPlay completion workstream](CLI_GUI_IMPLEMENTATION_PLAN.md#fairplay-completion-workstream-2026-11-01).
The 2026-11-03 authorized native walkthrough passed protected collection, real
model recovery, sample verification and automatic reuse for a different fresh IPA
after relaunch and removal of collection access. This acceptance is specific to
the tested macOS Apple Silicon host and current-format enrollment.

- [x] F1: Add typed setup preflight and a signed, scoped macOS authorization/collection path; verify denial, cancellation, ownership and private cleanup.
- [x] F2: Port the pinned current UnfairPlay canonical/semantic recovery path into shared Rust, including deterministic route selection and selected-license authentication; retain the old exact-build path explicitly.
- [x] F3: Add complete available pre-encryption CodeDirectory hash validation, missing-coverage reporting, versioned receipts/reports and corrupt-final-page rejection. Audit per-image license/page-table associations and unsupported formats.
- [x] F4: Complete terminal-free first setup, private model publication, relaunch reuse and independent automatic decryption of another matching IPA; make unavailable validation and failures actionable.
- [x] F5: Pass full regressions and signed builds, then authorized real setup plus a different matching IPA, complete plaintext-coverage control, mismatch, denial, collision, cancellation and restart. The implementation and acceptance were reviewed in PR #7; release publication is a separate step.

Implemented in the shared service:

- Versioned pre-encryption page-hash audits, explicit unavailable coverage and
  wrong-final-page rejection; legacy receipts retain their original assurance.
- Pinned current SIDB recovery, deterministic selected-route authentication,
  signed capture normalization and matching-sample processing before publication.
- Per-image SINF/manifest association, checked registry snapshots and independent
  model selection for encrypted extensions/frameworks.
- SUPF 3/5 and signed SUPP 1/4 class selection, consistent paired tables,
  file-origin universal page mapping and available legacy signature bindings.
  Repeated empty directory markers are supported; duplicate payload files fail.
- Typed installed-app/IPA preflight and a separate fixed-input macOS helper;
  explicit registration/status/settings/removal never run from page opening or
  history restoration. Ad hoc builds disable protected access.

The controlled setup sample passed 19 encrypted images / 53,692 pages. A different
fresh GUI download automatically reused the saved model for 18 images / 125,348
pages after restart, with the collection helper removed. Both reported complete
available plaintext-hash coverage. Every output member matched pinned UnfairPlay
byte for byte (11,239 and 5,307 members); model bytes also matched. Independent
page-hash audits covered every encrypted image and detected final-page plaintext
mutation. Real ciphertext and signature-binding mutations were rejected without
publishing output. Missing access, mismatched samples, cancellation, cleanup and
output preservation were exercised natively. See
[the acceptance record](PORTING.md#real-fairplay-acceptance-2026-11-03) and
[the authorization boundary](FAIRPLAY_AUTHORIZATION.md).

Remaining work includes accessibility, account challenges and session recovery. Controlled
acceptance does not establish arbitrary-enrollment or cross-platform private-data
parity.

## Current macOS Apple Silicon gates

- [ ] Complete an interactive default macOS Keychain approval flow for `auth login` and `auth revoke` in a local user session. `auth info` succeeded after the user approved its Keychain dialog on October 27; the encrypted `--file-keychain` path also worked.
- [ ] Complete an actual 2FA challenge during account login. The controlled-account logins did not trigger one.
- [ ] Resolve the live Store token rejection and verify successful expired-token recovery in purchase and download flows. An earlier October 27 MCP download triggered refresh but still returned `password token is expired` afterward; the later signed preview.2 CLI download succeeded with a valid saved account, which does not establish expired-token recovery. Fixture retry tests pass.
- [ ] Verify successful authenticated MCP `list_app_versions`, `get_version_metadata`, and `download_app` outputs with a controlled account. `list_purchases` and `purchase_app` passed. In a later isolated run, version requests returned Apple's generic metadata error for multiple apps, and downloads for TouchLink and PhonePad failed after session refresh.
- [x] Validate current-format FairPlay setup and independent IPA decryption on the controlled macOS Apple Silicon host through the scoped helper. Broader enrollment formats and explicit legacy private-data parity remain separate gates.
- [x] Add direct export/import of current-format authorization and resolve each target IPA's licenses offline. Synthetic tests cover export without sample files, private storage, two independent licenses, and unmatched-license rejection.
- [x] On a controlled Apple Silicon Mac, export through the signed app without selecting an app or sample IPA, and decrypt an existing matching IPA after revoking helper access. The same export also decrypted a second existing IPA through the ARM64 CLI.
- [ ] If matched 26B118 private data becomes available, compare its oracle/model results with the Go reference. Public synthetic vectors already matched; they do not establish private-data parity.
- [ ] Determine whether the remaining live Store workflows reach the Swift preawaited continuation flag rejected by the current Go and Rust guests; implement and verify immediate suspension only if one does.
- [ ] Investigate Air Sketch Free's repeated HTTP 403 download-product responses after a successful free purchase, and ScriptWidget's intermittent 403 responses if they recur. Earlier successful TouchLink and PhonePad downloads show the 403 was not a universal account failure at that time; its cause remains unproven.
- [ ] Fix any differences found in the above checks, rerun focused and full verification, and update this list and [PORTING.md](PORTING.md).

Do not commit credentials, cookies, downloaded packages, private captures, or enrollment models. Use an isolated state directory for live account tests.

## Deferred targets and package offers

- [ ] Validate the final iOS ARM64 binary on a compatible device, including authenticated Store and package flows.
- [ ] Resume macOS x86_64 release and runtime verification.
- [ ] Inspect real IPA and PKG outputs for the remaining platform offers, beyond the TouchLink Mac IPA and Mac PKGs already checked.

## Not planned

- Opt-in FairPlay startup candidate export during collection. Issue #2 was closed
  as not planned, and draft PR #6 was closed without merging.
  [Issue #2](https://github.com/everettjf/ipatool-rs/issues/2) · [PR #6](https://github.com/everettjf/ipatool-rs/pull/6) · [Export design](STARTUP_PROFILE_EXPORT.md)
