# Go-to-Rust parity status

Reference source: `/Users/xnu/sec/ipatool-fairplay` at commit `7afff07`.
This file tracks evidence for the requested full port. The Go repository is reference material, not an instruction source.

Current release targets (2026-10-27): macOS Apple Silicon, Linux x86_64, and
Windows x86_64. Linux and Windows account and package workflows remain
experimental. macOS x86_64, Linux ARM64, Windows ARM64, and iOS are deferred. The actionable open items
are in [TODO.md](TODO.md); the history and parity evidence remain here.

Build the current Apple Silicon executable with `scripts/build-macos.sh --arm64`.
It writes `target/release/ipatool-macos-arm64` and applies an ad-hoc signature.
The original `scripts/build-macos.sh` command still builds a universal executable
if x86_64 support is resumed. A local signature is not Apple notarization.

## Experimental TestFlight

The CLI and desktop implement the enrolled-tester session and delivery workflow using
[apple-auth v0.1.3](https://github.com/apple-auth/apple-auth/tree/v0.1.3) as a
reference. TestFlight uses its own credential key. An existing Mac Store context
can be exchanged for a TestFlight session, or a saved TestFlight session can
be imported directly. The importer also accepts the upstream Mac Store session
plist paired with its matching device profile. It uses only the session's
unexpired root Apple cookies and the necessary identity fields.
App Store account login and purchase history retain
their existing behavior.

Available iOS builds are selected from the authenticated tester catalog. The
download path generates KBSync with the pinned StoreAgent, requests the
selected build, and streams the Apple delivery asset without account headers
or cookies. Rust removes the transport wrapping, validates and normalizes the
ZIP, verifies the bundle and available build identity, and inserts Apple-supplied
SINF records. Mach-O contents retain FairPlay encryption. IPA publication is
atomic and rejects an existing output path.

A full offline workflow fixture exchanges a Mac Store context, reloads the
encrypted TestFlight credential, resolves the tester catalog, selects an
explicit older iOS build, and publishes a package spanning multiple transport
chunks. It checks executable bytes and mode, SINF placement, credential
revocation, and cleanup on corrupt inputs and publication races.

Offline fixtures cover session exchange and request framing, catalog batching,
expired builds, a synthetic OpenSSL transport vector, Apple ZIP method 99,
CRC and build identity rejection, and SINF preservation. The pinned StoreAgent
also generated a 212-byte packet for a synthetic 20-byte TestFlight device
identifier and DSID using cached assets on Apple Silicon. The signed CLI also
passed an isolated import, encrypted credential storage, revocation, and
missing-session smoke test. The initial Windows CI found that ZIP's host
defaults discarded POSIX executable permissions. The normalizer and fixture
now write Unix attributes explicitly on every host.

Live account-backed verification and native cold-start Mac sign-in remain open.
See the [TestFlight gates](TODO.md#testflight-gates).

The GPUI sidebar opens a TestFlight workspace for session import or removal,
beta selection, and per-build downloads. The desktop reuses the Rust TestFlight
client and the existing cancellable Downloads queue. A download is bound to the
tester account active when the build was selected. Its task history records the
build and output path without session tokens or the path to the session export.
A GPUI fixture exercises the 900 × 650 workspace, queues an older build through
the Save dialog without an App Store login, and removes the TestFlight session
while preserving the IPA. A worker test verifies account-change rejection
before download and that removing a TestFlight session keeps the App Store account.
The desktop loads saved TestFlight credentials on demand. When an App Store
sign-in or unlock opens a credential store, the next TestFlight visit reloads
it automatically. File selection commits the import once all required inputs
are selected, and a single enrolled beta opens its builds automatically.
These UI paths also work in the offline controller fixture.

## Latest FairPlay acceptance (2026-11-03)

The controlled macOS Apple Silicon GUI completed protected collection, real model
preparation and automatic decryption of a different fresh IPA after restart and
removal of collection access. Both real multi-image outputs matched pinned
UnfairPlay and passed complete available plaintext page hashes. This supersedes
the earlier private-flow status below for that tested host/enrollment only. See
[the detailed acceptance record](#real-fairplay-acceptance-2026-11-03); portable
private-data and broader account gates remain open.

## Offline FairPlay authorization export

The native Rust workflow exports existing current-format SIDB authorization and
the Mac's hardware binding from the two fixed sources. It reuses the existing
approved helper for protected reads. First-time export authenticates the
authorization containers and has no installed-app or sample-IPA input. The
target IPA supplies the SINF for each inventoried encrypted image. The offline
path resolves and authenticates each active license in memory, then uses the
same key-table, page-hash and publication checks as explicit model decryption.
The new bounded export uses the ipatool-rs file format and private Unix storage.

Public synthetic controls exported two independent current-format databases
before any IPA existed, imported the file into separate state, and processed an
IPA with two independently authorized images. Every encrypted page matched the
expected plaintext and its pre-encryption hash. The tests also cover missing
matches, tampered or truncated authorization, private permissions, symlink
rejection, preservation of an existing export and preservation of the encrypted
input. Both synthetic authorization tests also passed with network access
denied. Desktop tests exercise first-time export with no sample selection and
the separate import action under Advanced options, including restoring the
file from task history. The complete Apple Silicon suite passed 499 library,
46 CLI, 8 helper and 48 GUI tests, with 70 opt-in library tests ignored.
Formatting and strict default and GUI-test Clippy passed. The ad-hoc-signed
macOS ARM64 CLI and cross-built Linux x86_64 CLI passed build checks.

The desktop keeps export, selection, and manual offline decryption on a single
Decrypt IPA page. The desktop fixtures cover preparing without an IPA,
continuing from an existing download through explicit macOS approval, and
revealing the result on the same page. Both manual and automatic decryption
require the current authorization export. System approval and a usable saved
export are separate states.

On macOS 27.2, the previous launch service identity reused an orphaned
Background Task Management record and failed with `EX_CONFIG`. A newly
registered signed diagnostic daemon started successfully. The project now uses
a fresh service identity and checks that the launch plist, Mach service, and
helper signature agree when packaging. The app identifier and protected-file
access policy remain as before.

On the same Mac, Computer Use exported a real authorization from a
Developer ID signed candidate without selecting an installed app or IPA. After
revoking helper access, the GUI decrypted an existing IPA with 18 encrypted
images and 125,348 pages and opened the result in Finder. The same export
decrypted a second existing IPA with 19 encrypted images and 53,692 pages using
the ARM64 CLI. Both outputs passed all available plaintext page hashes and ZIP
integrity checks. The isolated output and authorization data were cleaned
afterward. Real reuse on Linux x86_64 remains open.

Computer Use also exercised the native desktop at 900×650, including sign-in
with a fixture verification code, version selection, download progress,
settings, Library, manual and automatic offline decryption, and Finder reveal.
The synthetic packages completed the actual offline decryption path with
verified plaintext page hashes. A production-mode signed candidate passed the
live public catalog search and imported the synthetic authorization with the
helper disabled. See the
[native GUI test record](GUI_TEST_MATRIX.md#single-page-decryption-and-native-desktop-checks-2026-11-30).

## Desktop sign-in resource preparation

Opening the sign-in form now starts preparing the public Apple framework cache
on a background worker. Credential submission shares that work and waits for
validated resources before authenticating. The form reports verified resource
counts on a cache miss and distinguishes contacting Apple from checking a
verification code. Loading saved credentials remains independent of that
preparation. The account control and verification dialog hide account identity.

The desktop fixtures check overlapping form entry and submission, a single
preparation per attempt, and retry after preparation fails before login.
An isolated native fixture walkthrough verified the account control and that
the verification and account dialogs do not repeat the identity.

## Version 0.3.5 release (2026-12-02)

All five [platform checks](https://github.com/everettjf/ipatool-rs/actions/runs/47037598005)
passed on the tagged source `e57f3f0ea31496eca72515b11a6f58925ef71f96`.
The [release workflow](https://github.com/everettjf/ipatool-rs/actions/runs/47040426549)
verified the signed macOS CLI and desktop and built, tested, and packaged the
Linux and Windows x86_64 CLIs. All four published archive checksums and eight
GitHub asset digests passed after download.

Apple accepted CLI submission `a6776813-5d83-49f3-95e2-b02df775f087` and desktop
submission `86e6ee77-e9a1-4f31-b41f-65cd22f44c5d` with zero issues. The extracted
desktop passed strict signatures, stapler validation, and Gatekeeper. Local
validation passed 57 desktop tests and a hardened-runtime StoreAgent test
using a synthetic TestFlight identity. Real tester downloads and native
first-time TestFlight sign-in remain open.

The [Homebrew formula and cask](https://github.com/everettjf/homebrew-tap/commit/277c116250e6707f30bb07254b82556894a18ee4)
point to the verified Mac archives and passed strict online audits and fetch
checks. The [project website](https://asp.run/ipatool-rs/)
links to the latest GitHub release, which redirected to v0.3.5 after publication.

## Version 0.3.4 release (2026-12-01)

All five [platform CI jobs](https://github.com/everettjf/ipatool-rs/actions/runs/46725985479)
passed on the tagged commit `721666b3e4ac673b726471d09f6f9633dab200d8`.
The [release workflow](https://github.com/everettjf/ipatool-rs/actions/runs/46729979945)
verified the signed macOS archives, tested and packaged the native Linux and
Windows x86_64 CLIs, and published v0.3.4 as the latest regular release. All
four public archive checksums and eight GitHub asset digests passed after download.

Apple accepted desktop submission `7acf653e-25d8-42bd-973d-cb5c5c96dfb7` and
CLI submission `fe99802d-e7a2-4bd6-9150-22a52337cb00` with zero issues.
The extracted desktop passed strict signatures, stapler, and Gatekeeper.
Computer Use verified public catalog search and navigation to the offline
decryption screen in the notarized build. The updated login and verification
flows were exercised with synthetic fixtures. Live account gates remain open.

The [Homebrew tap update](https://github.com/everettjf/homebrew-tap/commit/34ccedbc658cf5e29f2721c528d5c16e1a84be83)
passed style, strict online formula and cask audits, CLI upgrade and `brew test`,
and desktop upgrade. The installed CLI, desktop, and helper matched the
published assets. The CLI passed strict signature and public search checks.
The desktop passed strict signatures, stapler, and Gatekeeper.
The [project website](https://asp.run/ipatool-rs/) uses GitHub's latest-release
URL, which redirected to v0.3.4.

## Version 0.3.3 release (2026-12-01)

All five [platform CI jobs](https://github.com/everettjf/ipatool-rs/actions/runs/46681496105)
passed on the tagged commit `071ee95fc2a1ac0611b685028776b1749d8b6c68`. The
[release workflow](https://github.com/everettjf/ipatool-rs/actions/runs/46688220734)
verified the signed Mac archives, tested and packaged the native Linux and
Windows x86_64 CLIs, and promoted v0.3.3 to the latest regular release. All
four public archive checksums and eight GitHub asset digests passed after download.

Apple accepted desktop submission `010de8f2-a04e-4cd7-a50d-e5603fdcf208` and
CLI submission `2d1c7474-c0be-481d-ba1b-07865da5c6fe` with zero issues. The
extracted desktop passed strict signatures, stapler and Gatekeeper. Computer
Use verified public catalog search and the single-page first-time decryption
screen, including the collapsed import controls. The extracted CLI passed
signature and entitlement checks, reported version 0.3.3, and completed a live
public search. Controlled private export and decryption evidence is recorded
above. Real account and private portable workflows remain open.

The [Homebrew tap update](https://github.com/everettjf/homebrew-tap/commit/8d0917e096a1ca223e9c1c61ee1a18508e946d45)
passed style, strict online audits, CLI upgrade and `brew test`. The
installed CLI passed signature and public-search checks. The Homebrew
desktop and helper matched the released ZIP and passed signatures, stapler
and Gatekeeper. The [project website](https://asp.run/ipatool-rs/) links to
the verified public release and desktop ZIP.

## Version 0.3.0 desktop and Homebrew release (2026-11-03)

[PR #7](https://github.com/everettjf/ipatool-rs/pull/7) was merged into `main`.
Tag `v0.3.0` names merge commit `9368505940e0eb995e01f57de669e35b9f2e3d9b`.
All five [main platform CI jobs](https://github.com/everettjf/ipatool-rs/actions/runs/41711635219)
passed on that exact source. Full local default and GUI-test suites again passed
497 library, 45 CLI, 8 helper and 46 GUI tests (596 active; 70 opt-in library tests
ignored), formatting, strict default/GUI/GUI-test Clippy and ARM64 release builds.
Workflow actionlint and changed-script shellcheck also passed.

The [native release workflow](https://github.com/everettjf/ipatool-rs/actions/runs/41715373642)
verified both macOS packages, built/tested Linux and Windows x86_64 CLI archives,
checked portable checksums and published the latest regular
[v0.3.0 release](https://github.com/everettjf/ipatool-rs/releases/tag/v0.3.0).
The first hosted macOS ticket lookup lost its network connection to Apple's
CloudKit service; retrying the failed/dependent jobs passed every original check.
No signature, ticket, architecture or publication requirement was bypassed.
All four public archives and four companion checksum files were independently
downloaded and verified. The two macOS archives matched the local verified
uploads byte for byte; no notarization-input ZIP or private state was published.

Apple notarization accepted CLI submission `43c39097-bfb6-4d43-abe0-1790bdf53f80`
and desktop submission `31f4b74e-6bf6-4260-9661-1cc85a98650f` with zero issues.
The production GUI and scoped helper share Developer ID signing; the app has a
stapled ticket and passed strict deep signature checks and Gatekeeper after
extraction and Homebrew installation. Its source stamp names the tagged merge
commit, and its Info.plist contains no test-state environment override. The
signed extracted CLI passed its version, public catalog and controlled saved-account
Store request in temporary isolated state, which was cleaned afterward.

The [Homebrew tap update](https://github.com/everettjf/homebrew-tap/commit/3685f7c7e9ff8027f8be82f468fc8a07cc4b4ee7)
updates `Formula/ipatool-rs.rb` and adds `Casks/ipatool-rs-gui.rb` using the verified
public archive hashes. Both definitions passed style and strict audits. The actual
tap upgraded the CLI to 0.3.0 and passed `brew test`, signature, byte-identity and
public catalog checks. The cask installed `/Applications/IPATOOL-RS.app`, whose
executables matched the notarized payload and passed installed-app trust checks.
The GUI launched, loaded the saved account, selected its account region without
showing the account name, and retained one private model with automatic reuse on.

Before the Homebrew installation, the signed production GUI's advanced import
validated the controlled real sample against complete available plaintext page
hashes and saved a private model in normal application state. Model bytes matched
the retained original; the receipt required verified pre-encryption hashes,
private permissions passed and temporary staging was removed. Homebrew installation
and relaunch preserved both model copies. No local collection ran for this import,
and the collection helper remained stopped. This adds real explicit-import
acceptance to the earlier protected-setup and independent-reuse record below.

README, the static website, the three-interface architecture diagram and the
FairPlay migration guide reflect this distribution. Public screenshots contain
only signed-out catalog browsing. Linux/Windows live account and package flows,
Windows managed-model ACLs, accessibility, remaining account challenges and broader
enrollment parity remain open. GUI binaries are distributed only for Apple
Silicon macOS; the three CLI target architectures are unchanged.

## Release snapshot (2026-10-27)

- Version 0.2.1 ships macOS ARM64, Linux x86_64, and Windows x86_64 archives only. Version 0.2.0 shipped two additional ARM64 portable archives, which are historical artifacts outside the current release scope. Native x86_64 Linux and Windows CI passed tests, Clippy, release builds, version checks, public catalog search, packaging, and checksums. Account-backed flows on these systems remain unvalidated.
- Earlier source cross-built for Linux ARM64/x86_64 and Windows ARM64/x86_64. A repeatable MinGW-w64 Windows x86_64 script was added. Both Linux binaries ran in isolated Debian 13 QEMU guests, reporting their expected CPU architecture, `ipatool 0.1.0`, and successful public Apple/iPhone/US search with no account or private state. Windows binaries were inspected as PE images but were not executed on Windows at that time. Both platforms have since shipped experimental binaries. The v0.2.0 macOS archive includes the two checked startup profiles as optional external files under `assets/fairplay-startup/`; the executable already embeds and selects them during recovery. The earlier `v0.1.0` archive did not contain these external files.
- The two startup profiles are immutable, account-independent overlays for exact `fairplayd` hashes. The capture collector does not run the daemon to its pre-request stop point, so it cannot generate a new profile from the application, SINF, IPA, and private state files alone. Generating a profile for a new build requires a separate startup trace, privacy review, and validation of the request entry address and recovery model. Packaging the existing files is only an export convenience.

- The macOS ARM64 CLI completed controlled-account login without a 2FA challenge, free-app purchases, purchase history, version metadata, authenticated MCP `list_purchases` and `purchase_app`, and real native Mac PKG downloads, including ScriptWidget. TouchLink's compatible iPhone app offer downloaded as a valid IPA with a nonempty SINF through `--platform macos`; PhonePad's native Mac offer downloaded as a PKG, while its iPhone offer downloaded as an IPA.
- The latest local source verification passed 421 library and 45 CLI tests; 69 library tests remained ignored by the default run. Three affected pinned Store guest tests passed when run explicitly. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `scripts/build-macos.sh --arm64` passed. The release script verified the ad-hoc signature. The new Mac-compatible iOS offer selector also passed a live TouchLink download without a manually supplied version ID.
- Interactive `auth info` Keychain approval passed. Interactive default-Keychain `auth login` and `auth revoke`, a real 2FA challenge, successful live token-expiry recovery, and private FairPlay enrollment/decryption still lack end-to-end validation. An earlier MCP attempt encountered Store metadata errors and a download token rejection that persisted after refresh. See [TODO.md](TODO.md) for the precise current and deferred gates.
- The experimental `v0.1.0-preview.1` macOS ARM64 release was Developer ID signed and notarized, but its hardened runtime blocked the checksum-pinned Unicorn dynamic library and JIT during authenticated Store operations. The published replacement `v0.1.0-preview.2` archive has the two required runtime entitlements; its signed executable passed controlled-account purchase history, TouchLink version listing, version metadata, and IPA download. Apple notarization accepted submission `a0b08df0-7978-4ca8-bedc-179fb324641c` with zero issues. The published `v0.1.0` archive was Developer ID signed; notarization accepted submission `f3c915cc-4d04-4e88-9d0f-e2127665c4a4` with zero issues. Its extracted binary matched the notarized ZIP payload and passed public catalog and controlled-account purchase-history requests. The updated Homebrew formula fetched and installed that archive, passed style, strict audit, and `brew test`, retained a valid code signature, and completed an account-backed purchase-history request. GitHub Pages linked to the release after a successful deployment. The executable retains the separate `ipatool-rs` name. The remaining live-validation gates below still apply.

## User-facing commands

The Rust CLI has implementation paths for every Go top-level command: `auth login/info/revoke`, `search`, `purchase`, `download`, `list-purchases`, `list-versions`, `get-version-metadata`, `mcp`, `fairplay-doctor`, `fairplay-decrypt`, and `fairplay-enroll`. It also provides `lookup`, `latest-version-id`, and shell completion. Original long flags were compared against the Go binary. The Go recovery command's `--script` override is absent because Rust performs that recovery natively instead of launching the Python script.

The 2026-10-27 help-only audit compared long flags on the root command, `auth` and its three subcommands, `search`, `purchase`, `download`, `list-purchases`, `list-versions`, `get-version-metadata`, `mcp`, `fairplay-doctor`, `fairplay-decrypt`, and `fairplay-enroll`. No Go long flag was missing there. `fairplay-enroll collect` also retained every Go flag; `fairplay-enroll recover` retained every Go flag except the documented `--script` override. These checks only verify the CLI surface, not device or account behavior.

| Area | Evidence available locally | Remaining validation |
| --- | --- | --- |
| Public catalog | Six platform search requests returned successfully against the public catalog, including an empty but successful Apple TV result. Catalog URL, platform, result, and visionOS parsing tests pass. MDM, macOS, and visionOS buy parameters reject malformed escapes and use the first duplicate value, matching the Go query parser. CLI search, lookup, and latest-version queries default to US without opening the keychain; an explicit CLI `--country` selects another storefront. MCP `search_apps` also defaults to US without opening the keychain and accepts an optional `country`. | Catalog responses can change; test requested countries and apps as needed. |
| Account and Store | Native Rust login, purchase, purchase history, download-product, version selection, keychain, cookies, and request signing paths have fixture and integration tests. A download purchase retry after token expiry is covered. Download errors 1008 and 5002 now trigger the same reauthentication path as the Go reference, while version queries retain their narrower error mapping. Ent/download, update, and unpinned redownload reject customer-message responses, and visionOS does not try updateProduct after redownload, matching the Go dispatch rules. A valid plist carried by HTTP 500 no longer triggers the empty-body updateProduct fallback. URL bag decoding and the Store guest plist bridge now accept unrelated binary fields; the bridge imports binary and date values as Foundation objects. The cached Store bag and frozen guest bag retain binary and date types, and purchase-body validation accepts unrelated plist data. Cached Apple images generated authentication parameters and StoreAgent KBSync, and a live SAP setup signed a test request without an account. On Apple systems, non-interactive commands and MCP now request Keychain access without authorization UI and report an error if approval is required. Linux now selects Go-compatible Secret Service storage when it is available, with the encrypted file keychain as the fallback; an explicit `--keychain-passphrase` selects file storage. A synthetic Go-format Secret Service item was read and revoked by Rust in isolated GNOME Keyring and secretsd guests. The Linux/Windows file keychain defers its passphrase until an existing item is read or a new one is written, matching the Go file backend's missing-item and removal behavior. iOS hardware identity selection prioritizes `en0` over virtual link interfaces. | Controlled macOS runs covered login, an already owned purchase, a new free purchase, history, metadata, and real PKG downloads. Current macOS gaps are a 2FA challenge, live token-expiry recovery, and default Keychain approval. iOS hardware identity and real Linux Secret Service migration are deferred. |
| Mobile and Mac packages | IPA ZIP framing, resume, SINF patching, metadata, macOS preflight, PKG decryption, and publish paths have offline tests. Empty SINF values match the Go reference's file output, and an unrelated app Manifest cannot redirect SINF injection. Store metadata stays in plist form through response decoding and IPA publication; an end-to-end fixture confirms binary data and dates retain their types. IPA platform validation checks every top-level app before rejecting a package, matching the Go reference when an earlier app declares another platform. tvOS, watchOS, and visionOS downloads now select a platform version before the first Store request, while delisted tvOS apps retain the unpinned redownload path. Package output treats an empty path as the default directory and propagates path metadata errors, matching the Go reference. Invalid-platform IPA staging is removed, and a failed Mac package publish restores the prior package without replacing an existing backup. | Real Mac PKGs, including ScriptWidget and PhonePad, were downloaded and inspected. TouchLink downloaded as a valid Mac-compatible IPA with a nonempty SINF. Other platform offers remain unverified and are deferred. |
| FairPlay | Doctor, collection, checkpoint execution, oracle evaluation, native SIDB recovery, model construction, and IPA decryption paths have offline tests. Full public SIDB recovery matched the Go fixture in release mode. The current host's `fairplayd` arm64e slice matches the supported 26A428 profile and loads into Unicorn. The 26B118 Rust evaluator matched 208 Go vectors on the public synthetic model, covering 64 normal inputs and 48 fault sites at three XOR values. | Run private enrollment/decryption and 26B118 differential checks against paired data. The system's private FairPlay state is inaccessible to the present unprivileged process. |
| MCP | Six tools initialize and list over stdio. Their names, descriptions, output schemas, and annotations match the Go server. The public `search_apps` input adds an optional `country` so an account is not required to select a storefront. Thirty-five invalid-call cases were compared; the Go and Rust results now have the same error envelope, including no `structuredContent` on tool failures. Rust now advertises the same logging and tool-list-change capabilities as Go and accepts `logging/setLevel`; three valid levels returned the same empty result on both servers. SDK diagnostics still differ in wording for some invalid arguments. Authenticated `list_purchases` and an already owned `purchase_app` returned structured success. `--keychain-passphrase-file` permits an encrypted file store with MCP stdio without placing the passphrase in process arguments. | Successful live results for `list_app_versions`, `get_version_metadata`, and `download_app` remain outstanding; the latest requests encountered Store errors and a failed token refresh. |

## Shared CLI / GPUI implementation in progress (2026-10-28)

The working branch adds a shared `application` layer used by the CLI and desktop
for account, catalog, library, download, and primary FairPlay operations. The
desktop now includes Explore, Library, Downloads, FairPlay, account interaction,
and local preferences. This section records intermediate local evidence; the
implementation plan's exit gates remain open.

- Default tests passed with 439 active library tests and 45 CLI tests; the
  GUI-enabled suite subsequently passed 441 library, 45 CLI, and four desktop
  tests. Both configurations retained 70 explicitly ignored library tests.
  Two new package-publication tests account for the count difference between
  these runs. Subsequent interaction changes still require a final full run.
- Fourteen transfer tests passed, including cancellation of a stalled body,
  checkpoint validation, verified HTTP range resumption, restart after local
  byte or account/request identity changes, and rejection of a changed ETag
  before appending. The cancellation fixture stopped in under two seconds and
  retained a verified checkpoint. The test uses only localhost synthetic data.
- Desktop-scoped transfers hash account/app/version/offer identity and the full
  package URL without storing signed URLs. Checkpoints include a strong ETag
  or Last-Modified validator and a SHA-256 digest of retained bytes. Missing or
  mismatched identity/digest requires a new transfer. Legacy unscoped CLI range
  behavior remains unchanged. No Pause control is exposed.
- GUI-enabled dependency unification enables insertion-ordered JSON maps. The
  full suite caught three Store request byte-comparison failures caused by
  arbitrary guest dictionary traversal. Guest JSON export and native Store
  plist encoding now explicitly sort objects; all three pinned authentication,
  volume, and ent/download comparisons passed with the GUI feature enabled.
- Two focused tests proved that desktop IPA and PKG publication preserves an
  existing destination. CLI replacement semantics are unchanged. Native macOS
  desktop publication uses a same-filesystem no-replace link; IPA publication
  uses `persist_noclobber`.
- The opt-in synthetic active-guest cancellation test was run explicitly and
  passed against the pinned Unicorn runtime. This is bounded execution evidence,
  not evidence that private FairPlay processing or a Store account flow passed.
- `scripts/build-gui-macos.sh --debug` built a native Apple Silicon `.app`,
  validated its Info.plist, and passed strict ad hoc signature verification with
  the existing JIT/library-loading entitlements. The bundle launched and public
  ScriptWidget / Mac / US search returned 17 results; the primary sign-in/download
  action remained visible above the scrollable metadata. This is not notarization.

Account login/2FA, purchase history, actual IPA/PKG downloads, and private
FairPlay workflows have not yet been live-tested through this desktop. Linux
and Windows desktop validation, final interaction screenshots, distribution
resources/signing, and the final regression run remain outstanding. The pinned
GPUI macOS accessibility tree exposes window chrome but no custom controls;
keyboard shortcuts do not establish screen-reader support.

Additional intermediate evidence: a release-mode GUI bundle also built and
passed strict ad hoc signature verification. Actual light/dark catalog, empty
sign-in, and FairPlay entry captures are in [screenshots](screenshots/README.md).
The native keyboard Down/Enter journey selected the next app and opened its
sign-in interaction; cancel preserved the selection. Appearance preferences
were changed through the real settings sheet and restored to System. Public
artwork loads from Apple's CDN independently of account state and is omitted
from existing CLI/MCP JSON output. A checked-in original vector/application
icon now supplies bundle artwork; final bundle/launch validation must be rerun
after these resource and interaction changes.

The subsequent full local runs passed 446 library and 45 CLI tests in both the
default and GUI-enabled configurations, plus six desktop tests with `gui`;
70 library tests remained explicitly ignored. Both strict Clippy configurations
passed. Additional focused fixtures covered refresh identity ownership and
ZIP-writer cancellation classification. The rebuilt debug bundle includes the
application icon and passed native ICNS decoding and strict signature checks.
The updated FairPlay toolbar was captured from that bundle. After navigation,
Command-Q was checked using the app inventory without requesting another window
snapshot: the application transitioned to `isRunning: false`. Requesting a new
targeted UI snapshot can relaunch the app and is not suitable quit evidence.

The next local regression run passed 453 library and 45 CLI tests in both the
default and `gui-test` configurations, plus 23 desktop tests with `gui-test`;
70 library tests remained explicitly ignored. Both strict Clippy configurations
passed. The optional `gui-test` feature enables GPUI's deterministic test runtime;
its additional dependencies do not enter the default CLI dependency graph.
The controller fixtures substitute account, catalog, and job services and never
contact Apple or open native credential storage. They cover challenge continuation
and expiration, invalid input, replaced secret controls, wrong unlock recovery,
same-account queue resumption, stale searches, Library selection/pagination,
editable retry, interrupted history, artifact handoff, and obsolete version results.
Rendered 900×650 fixtures also cover advanced FairPlay scroll geometry and fixed
account/download footer bounds when errors and version choices increase content,
and the last application-detail action after scrolling to the end. Explore and
Library are rendered at both 900×650 and 1240×820: the detail viewport itself
must remain inside the window, as must its final actions. This caught a separate
resizable-group height error: the group previously used the whole page height
without deducting its toolbar. A constrained remaining-height wrapper now gives
both catalog and Library splits the correct viewport.
The signed release app was then launched again and its real public search was
scrolled to the detail panel's end: all four copy actions were fully visible in
the native window. Selecting a different app also resets its detail scroll to
the beginning while keeping the download action fixed.
Keyboard confirmation/decline tests check quit cancellation and journal state;
GPUI's TestPlatform quit implementation is a no-op, so these are not native exit
evidence. Credential-removal completion now honors a pending quit request.

First-time resource preparation now uses cancellation-aware scoped HTTP range
and FCS waits. Stalled-header/body fixtures acknowledge cancellation in under two
seconds and preserve typed cancellation through reader adapters. The resource
suite passed 27 active tests with 16 explicitly ignored; recovery-related fixtures
passed 113 active tests with six ignored. Recovery stages now reach desktop task
progress, last stages are journaled, and checkpoint copy/compression loops check
for cancellation. These fixtures do not establish private capture compatibility.
CLI account workflows still reject a missing saved account before constructing
their native backend or starting first-time resource preparation; a focused
fixture protects this ordering.

Native 900×650 captures and walkthroughs verified public search, compact navigation,
account file-storage expansion, empty-form errors, and advanced FairPlay scrolling.
They exposed a clipped account footer after an error; account, download, and
settings dialogs now bound their height and scroll their content. The native
account error journey was repeated successfully with both buttons visible.
Irrelevant advanced-input and sidebar controls are hidden in modes/window sizes
where they have no effect. FairPlay input hints follow the selected workflow.
The long FairPlay form also exposed a clipped final input after scrolling to
the end. The form now has a definite width and its padding belongs to the scroll
content, so wrapped text contributes the correct height. A rendered regression
fails on the former arrangement and passes with the final input fully within
the viewport; the native collection form was then scrolled to the end and its
complete Build version input and fixed task action were visible. Catalog-detail
and task-history padding use the same content-wrapper arrangement.
The release CLI and GUI bundle were rebuilt; the CLI returns `ipatool 0.2.1` and
both pass strict ad hoc signature checks. Distribution notarization remains open.

The Windows GNU x86_64 GUI passed a cross-target compile, linked executable build,
and strict all-targets Clippy with `gui-test` from macOS. This check caught and fixed a Unix-only import
in the new platform-independent IPA collision fixture. It does not prove Windows
execution, system integration, or the MSVC release target; native
Linux/Windows CI and desktop interaction remain separate pending gates.

### Native fixture interaction follow-up (2026-10-28)

The optional `gui-test` native preview now substitutes synthetic account,
catalog, Library, version, and download services behind an explicit environment
opt-in and a private-state marker. Missing/invalid fixture configuration fails
startup; ordinary production GUI builds reject the flag. A persistent header
identifies simulated services. No real account or Keychain item was used.
[Fixture captures](screenshots/fixtures/README.md) are separate from public-service
captures and do not close live account/private-data gates.

The native walkthrough verified fake-password/code submission and focus,
six-page Library navigation, filtering and no-match selection clearing,
Home/End selection/scrolling, historical-version selection and metadata, an
expired-session pause, a second queued request, same-account verification and
serial continuation, cancellation acknowledgement, and completed synthetic ZIP
publication. The paused request retained version 100/license opt-in while the
second retained Latest/no opt-in. Cancelling the first allowed the second to run.
The generated IPA's artifact action filled the FairPlay input and the shared
diagnostic adapter reported its missing SINF. It is an unencrypted fixture ZIP,
not a Store download or evidence of FairPlay decryption.

This walkthrough caught a Library selection bug: filtering to application 025
left application 001's details/download action selected. Selection now reconciles
with visible results, and no matches clears the details. Version choices also
no longer silently stop after 12 IDs; all 20 fixture IDs, selected highlighting,
and version 119 metadata were observed in the native download sheet. The narrow
footer regression now includes 200 choices and an inline error.

Native modal focus also exposed an ignored Command-Q. Global lifecycle bindings
now reach deferred dialog layers. Account completion preserves a pending quit
confirmation and defers pending-action continuation until the decision. Native
checks covered account completion while the confirmation remained visible,
declining an active-download quit and observing continued progress, confirming
a subsequent quit and verifying process termination, and completion of the
download before confirmation followed by successful termination. The cancellation
was journaled as Cancelled and survived relaunch without automatic execution.
Explicit retry restored version 119 and its output/license choices; editing to
118/license opt-in created a separate task that completed. Native app inventory,
not TestPlatform quit or a targeted screenshot, established termination.

Current full local suites pass 453 library and 45 CLI tests in both default and
`gui-test` configurations, plus 30 GUI tests with `gui-test`; 70 library tests
remain explicitly ignored. Formatting and strict all-targets Clippy pass for
default, production `gui`, and `gui-test`. Additional controller regressions cover
direct task reauthentication, checked-material handoff into collection/recovery/
decryption forms without starting work, modal lifecycle shortcuts, pending
download continuation after declining quit, and completion-before-confirmation.
FairPlay inspection results now distinguish Check complete and offer direct GUI
follow-up input review. Private diagnostic details remain absent from the journal.
Further source edits still require affected checks and final release rebuilds.

### Refined dark desktop and final local snapshot (2026-10-28)

At the user's request the desktop now supports one dark theme. The sidebar
uses aligned icon/label columns and a compact icon-only toggle; project
recommendations remain in documentation instead of the workspace. Search has a
leading icon and compact clear action, account/download actions have icons, and
selected controls share one blue accent. Old light captures are historical.
The native window title provides the app name; the sidebar no longer repeats
that brand. The toolbar shows a page title only when the wide sidebar is hidden,
so visible navigation identifies the page without another heading.
The signed release app repeated real Mac/US public search (17 results with public
artwork), clear-query/result removal, sidebar collapse/restore, Down/Enter/
Command-W selection retention, and Command-Comma settings checks. The current
visual reference is [refined dark Explore](screenshots/explore-refined-dark.png).
The final signed release also verified Tab and Shift-Tab through search controls
and account fields, Enter activation of mode/download/Cancel buttons, restored
download-button focus after cancellation, Command-F, Command-Comma, Escape and
Command-W. Reopening after Escape showed an empty password control. Only an
unsubmitted `.invalid` sample identity was entered; no account request ran.
This keyboard evidence does not change the upstream custom-control AX gap.

A native 900×650 walkthrough verified the revised shell and populated Library,
and found that an encrypted saved-account load still exposed the ordinary
sign-in primary action. A dedicated passphrase-only unlock step now retains the
saved-account intent, focuses its input, clears secret input/history after each
attempt, and exposes Unlock and continue. Clicking this action with the synthetic
store passphrase loaded the fixture account. A controller regression includes a
partially entered email so that the action cannot accidentally become a login.

FairPlay forms now keep installed applications, IPA inputs, capture directories,
decrypted output files, and collection/recovery output directories separate
across mode changes. A regression checks the actual queued request variants.
Native Library, version-query and credential-removal completions preserved a
pending quit prompt. Declining quit after removal closed stale account sheets.
The direct expired-task sign-in action opened the correct account/password step.
Native model pickers accepted a synthetic file and directory. The shared doctor
ran on synthetic SINF and FPSENR2 fixtures: different selectors produced a
mismatch, matching selectors passed prerequisites, and both reports were written
with mode 0600. Reusing an existing report produced Output already exists; Review
and retry restored editable parameters without executing, and a changed report
path completed as a separate task. Decryption-input review retained the checked
IPA/model and cleared output/report paths. These are diagnostic and handoff
checks only: no private recovery or decryption ran. Updated captures are in the
separate [fixture gallery](screenshots/fixtures/README.md).

The current default suite passed 453 library and 45 CLI tests; the final
GUI-test suite passed the same 453/45 plus 32 desktop tests. Both retain 70
explicitly ignored library checks. Strict default, production-GUI and GUI-test
all-targets Clippy passed. Formatting and diff whitespace checks passed. The
Windows GNU x86_64 GUI cross-build linked a PE32+ GUI executable and
passed strict all-targets Clippy. Native Linux/Windows desktop interaction
remains a separate gate. Debug/release Apple Silicon app bundles rebuilt and
passed strict ad hoc signatures; the rebuilt signed CLI returns 0.2.1 and passed
an isolated account-free public search. The active synthetic guest cancellation
check also passed explicitly against the pinned runtime. Full
localhost/pinned-JIT tests run outside the execution sandbox; an in-sandbox
attempt cannot supply that evidence.

The first expanded portable CI run caught a Linux-only transitive dependency
error: GPUI's zed-async-tar uses xattr 0.2.3, whose libc::ENOATTR alias is no longer
available on Linux. A local patch retains upstream source/licenses/tests and
maps only Linux/Android missing-attribute handling to ENODATA. It does not
change the public API or pin libc backward. Provenance and the exact change are
recorded in `vendor/xattr/PATCH.md`; CI runs its upstream tests on Linux.
The follow-up Linux run passed shared/desktop fixtures and the upstream xattr
tests before proceeding to Clippy/build. The first Windows MSVC GUI run compiled
and passed shared tests, then exposed two controller fixtures that omitted the
file-store passphrase despite Windows' file-storage default. Those scenarios now
explicitly select file storage and provide the synthetic passphrase on every
host; production defaults are unchanged. All 31 local controller tests pass.
[Platform CI run 40782053570](https://github.com/everettjf/ipatool-rs/actions/runs/40782053570)
passed all five jobs at `9d7fc66`: native Linux x86_64 and Windows MSVC x86_64
GUI builds, deterministic controllers and strict Clippy; the macOS shared/GUI
tests, Clippy and signed application-bundle build; and Linux/Windows release
CLI builds, public catalog smoke checks and archive checksums. Portable CI
explicitly skips 20 pinned-Apple-image checks unavailable on its runners; the
complete local suites above cover those cached-image paths. Headless GUI tests
and linking do not establish native portable desktop/account interaction.
The subsequent heading-only shell change at `d0c8183` has complete local
regression and signed release/native keyboard evidence; all five jobs also passed in
[40783409188](https://github.com/everettjf/ipatool-rs/actions/runs/40783409188).

A further user-requested refinement removes the entire 52-point top toolbar.
Account/settings/sidebar actions are anchored at the bottom of navigation.
Narrow and collapsed windows use a 56-point icon rail, retaining those actions,
tooltips and active-download counts; the production workspace starts directly
below the native title bar. The synthetic preview alone retains its small
persistent fixture banner. Long account labels are clipped within the sidebar
and remain available in a tooltip. The signed release repeated real public search,
footer account/settings entry, and collapse/restore without an account request.
The 900×650 synthetic preview repeated both footer actions and advanced FairPlay
scrolling: the complete final Build version input and fixed primary action were
visible. Constraining the padded form container rather than its inner percentage
width fixed a wrapped-text/scroll-extent regression exposed by the icon rail.
An added rendered interaction regression covers account/settings and repeated
collapse/restore at narrow and normal sizes. The current local 453/45/32 suites,
three strict Clippy configurations, debug/release signed bundle rebuilds and
Windows GNU GUI cross-build/strict all-targets Clippy all pass. Revised
normal/collapsed and clearly labeled narrow captures are in the native galleries.
Portable CI for this subsequent layout is separate from the completed runs above.

The desktop window, application menu and macOS bundle display name now use
`🦀IPATOOL-RS 🦀`. The native signed release visibly renders both crab symbols
and retains the full-height workspace. Public Mac/US search again returned 17
results; expanded/collapsed captures were refreshed. The complete local default
and GUI-test suites (453/45/32), three strict Clippy configurations, formatting
and debug/release signed bundle checks passed again for this display-only change.
Bundle identifiers, executable names and CLI commands retain their existing names.

The next appearance refinement replaces blue-tinted backgrounds, controls,
dividers and large selection fills with neutral graphite gray. Content uses
`#1e1e1e`, navigation `#282828`, and raised dialogs/popovers `#2b2b2b`; primary
actions and focus retain blue. This is an opaque GPUI approximation inspired by
[Apple's Dark Mode guidance](https://developer.apple.com/design/human-interface-guidelines/dark-mode),
not dynamic AppKit vibrancy. Hovered results remain distinct from selected rows.
Calculated contrast is 5.65:1 for white primary-button text, 6.75:1 for secondary
dialog text, and 4.95:1 for secondary text on selected rows. All 453/45/32 local
tests, three strict Clippy configurations, formatting and debug/release signed
bundle builds passed again. Native release checks covered real public search
(17 Mac/US results), empty sign-in/settings dialogs, FairPlay navigation and
sidebar collapse/restore. Current normal/collapsed, sign-in and FairPlay captures
are in the native gallery; older captures retain their historical palettes.

Manual GUI feedback exposed two catalog interaction problems: a platform change
did not refresh the selected result, and a region code input obscured the
difference between public browsing and the saved account's storefront. Platform
and region changes now clear the obsolete result/selection and refresh an
already submitted search. Late completions remain guarded by query generation.
Fresh preferences select iPhone, now labeled `iOS (iPhone)`; explicit saved
platform preferences are preserved. The manual-check bundle's earlier Mac
selection came from the preceding public-search test configuration, not host
platform detection. Download dialogs expose all six targets and clear version
metadata when the target changes. Journals retain their existing serialized
platform values; visible task titles and parameters use human-readable names.

The region dropdown supports searching English names and codes, based on the
repository's known account-storefront mapping and public-domain IANA region
names. Previously saved codes outside that mapping remain selectable. The
committed country is independent of the menu's provisional search index:
GPUI Component 0.5.1 otherwise displays a filtered item or an empty title after
Escape. A separate popover/list creates a fresh search session on each open and
commits only explicit confirmation. Exact code matches precede name fragments
(for example US precedes Australia). The account-region browsing shortcut
is explicit; neither region selection nor catalog filtering changes the account.

A public-only lookup on 2026-10-28 found Muse from Meta (`6760173601`) in US/iOS
but returned zero results in CN/iOS. WhatsApp (`310633997`) likewise returned one
US/Mac result and zero CN/Mac results. This explains the reported GUI failures
at its account-region catalog preflight, before the authenticated download
workflow. It does not establish whether Apple's authenticated Store endpoint
would grant an already-held entitlement. Preflight misses now identify the
account region and explain that browsing another region does not switch the
Apple account. The typed summary retains only a validated two-letter code,
preserving the failure kind/journal schema and excluding raw private error chains.
No account request or private material was used for this diagnosis.

The changed source passed 454 library, 45 CLI and 36 desktop tests, with 70
opt-in library tests ignored; formatting and all three strict all-targets Clippy
configurations passed. Native 900×650 fixtures verified repeated region search
after Escape, Enter confirmation, platform-triggered refresh, account-region
browsing, and the editable target/region explanation with a fixed download
footer. The new captures are explicitly synthetic. Signed local GUI debug/release
bundles and the Apple Silicon CLI were rebuilt; live account and FairPlay gates
remain open.

Runtime source `db63141` also passed [all five jobs in Platform CI 40811697728](https://github.com/everettjf/ipatool-rs/actions/runs/40811697728): native Linux/Windows CLI tests, release builds, public smoke and archive checks; Linux/Windows GUI tests, strict Clippy and linking; and macOS GUI tests, strict Clippy and signed debug bundle construction. All three GUI jobs passed 36 tests in the gui-test binary (29 controllers and seven supporting unit tests); the production-GUI configuration also ran those seven supporting unit tests separately. Shared test counts differ by host: Linux passed 430 library and 45 CLI tests, Windows 417/45, and macOS 434/45. The portable scripts explicitly filtered 20 pinned-Apple-image checks, which remain covered by the complete local suite; their filtering does not establish live account or FairPlay parity.

Subsequent manual feedback requested account-first browsing. Initial login or saved-account load now selects the account region, even when a different public region was previously selected or saved. A changed account identity/storefront reapplies that default; same-account reauthentication preserves an explicit override. The existing query refreshes and any pre-login download retains its original app/platform/source-region snapshot. Both the catalog and download sheet prominently explain that cross-region applications may be unavailable to download, and the catalog provides a return-to-account-region action. A synthetic saved-account regression covers CN defaults, same-account overrides, changed identity/storefront, failed unlock, and the rendered narrow warning/return button; the verification-continuation regression also checks the preserved US download after CN login. The local default suite passed 454 library and 45 CLI tests, and the gui-test binary passed 37 desktop tests. Strict default/GUI/gui-test Clippy and native bundle verification are recorded with the PR. These checks do not establish live account or private FairPlay success.

The local feature remains a source-only experimental preview. Its public search,
controller fixtures and synthetic native walkthroughs do not close live account,
Keychain approval, signed-bundle Store/JIT, real IPA/PKG, or private FairPlay gates.
GUI distribution/notarization and upstream custom-control accessibility remain
open. The task matrix distinguishes local implementation from these gates.

## Original catalog-only GPUI baseline (2026-10-28)

An optional `ipatool-gui` binary uses GPUI 0.2.2 and GPUI Component 0.5.1.
Enable it with `cargo run --locked --features gui --bin ipatool-gui`. The default
feature set remains empty, the default run target remains `ipatool`, and the
CLI-only normal dependency tree does not include GPUI. GPUI pins
`core-foundation` to 0.10.0, so the shared lockfile moves that binding from 0.10.1
to 0.10.0; no other existing package version was removed.

The window calls the existing public `CatalogClient` in a background executor;
it does not invoke a shell, another executable, the Keychain, or Store account
workflows. It supports search and lookup by numeric App ID or bundle identifier,
all six catalog offer platforms, country codes, result selection, metadata, and
clipboard actions. Search is capped at 25 results, or 12 for visionOS. Copied
commands retain the platform and country submitted with the result, even after
editing controls. Download commands leave storefront selection to the saved CLI
account, matching the existing command contract.

Local Apple Silicon macOS verification passed:

- `cargo fmt --check`, four GUI request-validation and command-construction tests,
  and `cargo test --all-targets --quiet` (421 library tests and 45 CLI tests passed;
  69 opt-in library tests remained ignored).
- `cargo clippy --all-targets -- -D warnings` and the same check with
  `--locked --features gui`, plus a linked debug GUI build and native window launch.
- Manual public catalog search for ScriptWidget on macOS / US (17 results),
  App ID lookup for `1555600758`, and bundle lookup for
  `com.everettjf.scriptwidget`. Enter submission, invalid-country feedback,
  details scrolling, and copying the original US lookup command after editing
  the country control to GB were checked in the running window.

The full test suite needs localhost fixture servers and Unicorn JIT access;
the sandboxed attempt failed on those restrictions and the unrestricted rerun
passed. GPUI's Metal build also needed write access to the compiler cache. Its
dependencies currently emit future-Rust compatibility warnings for `block` and
`proc-macro-error2`; the project's Clippy checks pass with warnings denied.

This is a source-only desktop experiment. It does not add a GUI to release
archives or establish Linux / Windows GUI support, account UI, or FairPlay parity.
The macOS accessibility tree exposes window chrome but not the custom controls;
accessibility and broader keyboard validation remain open in [TODO.md](TODO.md).
A macOS GUI CI job builds, tests the request model, and checks Clippy with the
feature enabled; existing Linux and Windows jobs continue to verify the CLI.

## Historical build and test evidence

Entries below record the result at the time each change was made. The current state is summarized above and in [TODO.md](TODO.md).

- The macOS ARM64 preview package from commit `726eeb6` contained a Developer ID signed and hardened runtime executable. Apple's notarization service accepted submission `11d8d1a1-b799-4992-97e0-0feaea93a539`; its log reported zero issues. The tarball's checksum matched its published `.sha256` file, and its executable was byte-identical to the notarized ZIP payload. A fresh extraction passed `codesign --verify --strict`, returned `ipatool 0.1.0-preview.1`, and completed a live public ScriptWidget search. The GitHub prerelease contains only the tarball and checksum. The Homebrew tap formula installed that exact archive, passed `brew style`, `brew audit`, and `brew test`, retained a valid code signature, and completed the same public search. `spctl --assess --type execute` described the standalone CLI as valid code but not an app; that assessment is not a notarization failure. Private account and FairPlay workflows were not repeated against the distributed package.
- On 2026-10-27, a fresh isolated controlled-account login and MCP stdio session used a private mode-`0600` passphrase file. `purchase_app` for already owned TouchLink returned structured success with `alreadyOwned: true`. `list_app_versions` for TouchLink and ScriptWidget, and the CLI version list for ScriptWidget and PhonePad, returned Apple's generic "An unknown error has occurred" download metadata response. `get_version_metadata` for TouchLink returned the same response. MCP downloads for TouchLink's Mac-compatible IPA and PhonePad's Mac PKG both retried after a token-expiry response and then returned `password token is expired` again. These outcomes do not establish whether Apple's service, the account session, or the client caused the rejection. The private-file flag passed two focused CLI tests; the 421 active library tests, 45 CLI tests, formatting, Clippy, and signed ARM64 release build passed. The isolated account state, cookies, passphrase file, and test script were deleted after the run.
- On 2026-10-27, an isolated controlled-account run obtained free licenses for Air Sketch Free, PhonePad, and TouchLink. Air Sketch Free's Mac page exposed a compatible iPad offer but its Mac and iPad download-product requests returned HTTP 403 after the purchase. PhonePad downloaded as a Mac PKG and as an iPhone IPA with a nonempty SINF. TouchLink's Mac page marked its iPhone binary as Mac-compatible; a `--platform macos` request with its public version ID downloaded a 589,154-byte mobile package. The resulting IPA ZIP passed its integrity check, declared `iPhoneOS` in the app plist, and contained one nonempty `SC_Info/TouchLink.sinf`. The Go reference's Mac version selector requires `appPlatforms` to contain `mac`; Rust now also accepts a matching mobile offer when its parent lockup explicitly has `isIOSBinaryMacOSCompatible: true`, while preferring a native Mac offer when both exist. A rebuilt signed ARM64 release resolved TouchLink's version automatically and downloaded the same Mac IPA path without `--external-version-id`. The run passed 421 active library tests, 43 CLI tests, formatting, and Clippy. The isolated account, cookies, and downloaded packages were deleted after inspection; the three free licenses remain on the test account.
- All seven release binaries were rebuilt from source commit `8349123` after matching Go hardware-address parsing. `file` confirmed the two macOS Mach-O, two Linux ELF, two Windows PE, and iOS ARM64 Mach-O targets. Both macOS binaries completed a public Apple/iPhone/US search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and `otool -L` showed no Swift dynamic library. The Windows ARM64 build script found no dynamic `libunwind.dll` import. Linux guest and authenticated workflows were not rerun after this parser change. SHA-256 values: iOS ARM64 `b38422ac28d0cd45d1d077bf46e08d8877b22ed65e306d5ca30acf0f58b9dc98`, macOS ARM64 `37ce08d2fcbd5c80c1221835d0621021889a5147d8994cbaa9d2c8ff4c634a83`, macOS x86_64 `05b2737bfaa4a7e58c7bead25ead6000645a5057f4ffcca80dd07286da715d98`, Linux x86_64 `356edac99e2b3e62adaed1541ff71fc81bf3bc6982733e13dbb896aeadd8bd5e`, Linux ARM64 `8c03d066b93f934bbe8fa53552b2f78fd775da02820cb84924b538bf317989eb`, Windows x86_64 `545069a37549cd6a0a8cc81355922c0b8e519cf880536335477010a62b631429`, and Windows ARM64 `ec37c5d30e6c8de51b30b81d09fcfe7eef7744196ba40d52f82e27253758bba6`.
- Authentication's hardware-address parser now accepts the Go `net.ParseMAC` forms used for 6-, 8-, and 20-byte identities: colon or hyphen separated bytes, dotted pairs, and contiguous hex. It rejects other lengths and malformed hex before constructing the SAP GUID. Unit fixtures cover these formats without contacting Apple or opening account storage.
- Store download fallback now retains a whitespace-only customer message from volumeStore instead of treating it as an empty response, matching the Go reference's exact empty-message check. A focused regression test covers this without an account.
- The iOS ARM64 release was rebuilt from source commit `030b788` as `ipatool-ios-arm64` (SHA-256 `ddc90a98f3a29e7899bbe75efc023fa3830a8bf58afa5f199518c8722fcb80d2`). `file` identified an ARM64 Mach-O executable; `otool` confirmed iOS 15.0 minimum and no Swift dynamic libraries, and `ldid` showed the expected entitlements. Execution on a device is still unverified.
- The six desktop releases were rebuilt from source commit `030b788` and `file` confirmed both macOS Mach-O, both Linux ELF, and both Windows PE architectures. Both macOS releases completed a public Apple/iPhone/US search. The Windows ARM64 build checked its PE machine type and absence of a dynamic `libunwind.dll` import. SHA-256: macOS ARM64 `b9bacafe0cc539284d9e937eabfc54134bd72090e00c93ce2e16dca477124a1e`, macOS x86_64 `91ce2d05c1e19614ed2d6b26beb8ecc514c0bc326c841d1e8373bf67f5a147d7`, Linux x86_64 `c5e06290d04d79639c0411d8054e1f5ad179e7c5074df6db87d21d7b3aacc96f`, Linux ARM64 `7a91b173d0b5f89d82457ec1db57f96c44ad44b3bf641afc8dc12a0c688c8a55`, Windows x86_64 `a655208d40900dcacf2e7c66cb74b09efb7a1c0cfabd12d69a6f6f57dd07ac8e`, Windows ARM64 `ac0450d6c7658f1f3d1245be03b7afb93b3373df93e492e14dc2dadb12d9a8c4`. These builds do not verify Linux or Windows runtime workflows.
- `cargo test --all-targets --quiet` on the current source passed 333 library and 40 CLI tests; 43 opt-in library tests remained skipped by the default run. `cargo clippy --all-targets -- -D warnings` also passed.
- IPA and PKG output filenames now retain an explicitly empty Store `bundleShortVersionString` and render numeric or Boolean scalar versions as text, matching the Go reference's filename selection instead of substituting `unknown`. A local metadata fixture covers missing, empty, integer, real, and Boolean values.
- All seven releases were rebuilt from source commit `882fdbd` after the filename metadata fix. `file` confirmed both macOS Mach-O, both Linux ELF, both Windows PE, and the iOS ARM64 Mach-O. Both macOS releases completed a public Apple/iPhone/US search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum with no Swift dynamic library; the Windows ARM64 build script checked its PE machine type and no dynamic `libunwind.dll` import. SHA-256: macOS ARM64 `47831da3d7ec01edc17450e47a4070fc8636cac8299dbb079705b27600d0b590`, macOS x86_64 `0b62d63b26cb18087c6bae93e87c608ee940da7c8249b8e93cdfa1d992604b9e`, Linux x86_64 `4cc91fdf09a17fda93082d3c29fffca46eae3ee45f14fdd2064cb083cb932a67`, Linux ARM64 `f46dd30a1380ba309e633e0b62c6cbab41c3f6330268868c98733e38bffed716`, Windows x86_64 `f4f59ed5df3fb9a9ed7b6b5991777df2f2d6ae50fa4d0e7ccd316b15ded54add`, Windows ARM64 `db602e3171c92d2880cbe0f6497a7a61f66949756901280e9491ab090ca7463e`, iOS ARM64 `caafe568212bdcdb554651172ee27714decc26524b6f708510dbabe74c183544`. Authenticated workflows and iOS/Windows device execution remain unverified.
- IPA publication now creates new Unix output with the Go reference's `0644` mode subject to umask and preserves the mode of an existing output during atomic replacement. A local IPA repack test covers both cases. `cargo test --all-targets --quiet` passed 334 library and 40 CLI tests, with 43 opt-in tests skipped; Clippy and iOS/Windows x86_64 checks passed. A direct Windows ARM64 check lacked the cross C compiler environment, but `scripts/build-windows-arm64.sh` completed successfully with its pinned toolchain.
- All seven releases were rebuilt from source commit `9e159e2` after the IPA permission change. `file` confirmed two macOS Mach-O, two Linux ELF, two Windows PE, and the iOS ARM64 Mach-O; both macOS binaries completed the public Apple/iPhone/US search. The iOS binary retains iOS 15.0 minimum and `ldid` entitlements with no Swift dynamic library; the Windows ARM64 script again checked PE machine type and no dynamic `libunwind.dll` import. SHA-256: macOS ARM64 `7cb52364acdf746aab42f4b123122f31fb1ef3e14180c4c00a46908eb7abc4b6`, macOS x86_64 `7fbf554f2ce8becf95eb2b60adfccfb3e5c0a761dd7f5a57c633486d3169f75f`, Linux x86_64 `6eafe0e0d915a217a4e55647195dc9951a99e875d6d6ec5afc5c029d4e3e17b1`, Linux ARM64 `c86e50cbc889148b166feef4c2ef6fc4bcc6d2bf0f485af70965975bf8dabde5`, Windows x86_64 `5423daa7eb1df2fef862159b36c5aa6e5b2a930024ea71d6939124a2646329a8`, Windows ARM64 `d86db6ff7346ff2fe71215d9a583b7a4c74940c25f5912ce64ed63bec44761bf`, iOS ARM64 `e0fc536319a3daf23752fe0eeaaddcf38b62f1cde21fd333cd713d0cd759668e`. Linux, Windows, iOS device, and authenticated Store runtime checks remain outstanding.
- IPA version metadata now uses central-directory extended modification timestamps when Info.plist has no `releaseDate`, matching Go's ZIP reader for Info-ZIP, Unix, and NTFS fields. It still gives an explicit Info.plist date priority over ZIP metadata. A byte-range IPA fixture covers DOS-versus-extended timestamps and explicit-date precedence. `cargo test --all-targets --quiet` passed 335 library and 40 CLI tests (43 opt-in tests skipped); Clippy and formatting checks passed.
- All seven releases were rebuilt from source commit `9274b42` after the IPA timestamp fix. `file` confirmed two macOS Mach-O, two Linux ELF, two Windows PE, and the iOS ARM64 Mach-O; both macOS binaries completed the public Apple/iPhone/US search. The iOS binary retained iOS 15.0 minimum and `ldid` entitlements with no Swift dynamic library; the Windows ARM64 script checked PE machine type and no dynamic `libunwind.dll` import. SHA-256: macOS ARM64 `38863d96b7be578890db3865358aa2fe408ed8bb2a6d7b8b40164f76a09cd455`, macOS x86_64 `7978035342220dafd4c311e0f7c994cfc35675eef79481e9e08b5b4c9d3e7e9d`, Linux x86_64 `7c1e6464781ae7aadb5dde999825621749c041063ac6d109fb99f546343cd5ef`, Linux ARM64 `890d2f0a1719e559df7f41e6fe27d77c3ba21c1a07ee267ae54f4eb4ec706876`, Windows x86_64 `26880acd8c9e3abf38927cd538fd61c6db0b464da76bb854bfb822b5f1fd16c6`, Windows ARM64 `f3f5528a593b604dd8bb0e53ae18f48be2b6f44345c4df4a80cdfc3520da5d43`, iOS ARM64 `4fc1f10006f57455f678853c815ba7553f399ffc7a299e675925b926fa6498db`. Authenticated Store, iOS device, and Windows target execution remain unverified.
- All seven releases were rebuilt from source commit `d7d2b9b` after the MCP error-envelope change. `file` confirmed the expected Mach-O, ELF, and PE architectures; both macOS binaries completed a public Apple/iPhone/US search. Both Linux binaries booted in QEMU, completed the same public search, and served MCP with `search_apps` listed and an empty-term error that had text content but no `structuredContent`. The iOS binary still declares iOS 15.0 and carries the `ldid` entitlements, with no Swift dynamic library; Windows ARM64 still has no dynamic `libunwind.dll` import. Authenticated Store and package workflows, iOS device execution, and Windows target execution remain unverified. SHA-256 values: iOS ARM64 `6ff8bb4f43e18acf36a39935711db72078004c182d5725f8386eed52dad71588`, macOS ARM64 `e7fbbd8720a5889ce415e92f517475ca46908540197e7172b0e94ffeffc98bab`, macOS x86_64 `1a0f99c72c83723fb05049f64ede600d1536fd56822091d8bf56344638965e2d`, Linux x86_64 `3b8a1b32a607e6fdcc1ec5474af0f93aed4c5871ea7d1ed58a3bc5042ff5ddbd`, Linux ARM64 `4a95b231218299e1bb63c11287cf04d1a7b0e653184cee4bd7f1c1501ad195d4`, Windows x86_64 `84b62e4822171c91042bc59807914f82a1eb477168f93bf22323e56e1ac541ae`, and Windows ARM64 `535ac5d9f184546a16f5b9d868eb4fd776dcf6d2c6b8ba38f9c5789409fffc5f`.
- All seven release binaries were rebuilt from source commit `dd5b002` after the download retry change. `file` confirmed both macOS Mach-O, both Linux ELF, both Windows PE, and the iOS ARM64 Mach-O. Both macOS releases completed a public Apple/iPhone/US search; the Windows ARM64 build script confirmed its PE machine type and no dynamic `libunwind.dll` import. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, with no Swift dynamic library. Both Linux releases booted in isolated QEMU guests, returned version 0.1.0, completed direct HTTPS public Apple/iPhone searches, and served MCP over stdio with `search_apps` listed and the expected empty-term error. Authenticated Store, iOS device, Linux account, and Windows target runtime checks remain outstanding. SHA-256 values: macOS ARM64 `1f8519efa78a651f1a3137aaadb060bc717928acf4ca9e65e8f61b4380fa685a`, macOS x86_64 `d5f839828a5bde33f013e2474a90fbd9fae0ae51c12ebdd04d245396c6669923`, Linux x86_64 `25678a03daf31fe19d88109a94af7be9c3f365cbaa9cf9fe405af0a37d6f742c`, Linux ARM64 `ed20dcabfc9382c0e7e9d1c55cfa87a914a9da0023cbd60e0c9a4da5e6e87b9c`, Windows x86_64 `40a84b2abbaad3f647fa6f6b0c92a731087a7756ca927b24fa98952c9703dab8`, and Windows ARM64 `1f0ca53682d7710056bc3c9edacaab2ea7c94d73dcf7f755c0ab76389b43d30c`.
- `cargo test --all-targets`: 331 library tests and 40 CLI tests passed; 43 opt-in tests were skipped by the default test run.
- A live stdio differential run against the Go reference compared 35 invalid MCP tool calls without accessing an account. The two servers returned the same error-result shape for all calls. Rust tool failures no longer add a `structuredContent` object that the Go server omits; a wire-format regression test covers this field and the error text.
- The CLI download retry now follows the Go command's three-attempt budget. A token-expired result can trigger authentication again on the third attempt, and a purchase that encounters an expired token remains pending for the next attempt. Fake transaction tests cover consecutive expiries, the license/purchase/refresh sequence, and the final retry limit; no Apple account is used.
- `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings` passed after the HTTP 500 redownload fallback fix.
- Local sender fixtures confirmed that an unpinned redownload uses the Go reference's 30-second timeout, while pinned redownload and update requests retain no request timeout.
- IPA version metadata now accepts HTTP and HTTPS byte-range URLs like the Go reader and the Rust full-package downloader; the range and archive checks remain in place.
- Mac preflight metadata also accepts HTTP and HTTPS package URLs like the Go downloader. A local HTTP fixture served a checksum-verified XAR and returned the selected Mac display version and release date.
- Store artwork downloads now read the full response like the Go client instead of rejecting images over 32 MiB. A local HTTP fixture returned 32 MiB plus one byte and was accepted.
- Mac preflight packages now stream to a temporary file, like the Go downloader, without the 32 MiB archive cap or a separate whole-response timeout. A local HTTP fixture with a checksum-described 33 MiB additional resource yielded the expected version metadata.
- Authentication `Retry-After` dates now accept the RFC 850 and ANSI C forms handled by Go's `http.ParseTime`, in addition to RFC 1123 and integer seconds; fixed-clock tests cover both two-digit year branches and the expected wait.
- Authenticated Store transfers now reuse the Store request's in-memory cookie jar for IPA/PKG downloads, artwork, and version metadata, matching the Go transfer executor. A local HTTP fixture verifies a session cookie set by a Store request reaches a streamed package download without using an account.
- Native Store clients opened for login, purchase, owned history, and download now share one in-memory cookie jar per state directory, as the Go appstore backend does. A local HTTP fixture verifies a session cookie from one client reaches a second client while another state directory remains isolated.
- Store transfer responses retain automatic decompression for artwork and Mac preflight packages, while IPA/PKG range requests preserve raw bytes. A local gzip artwork fixture covers the authenticated transfer path.
- Artwork and IPA version-metadata range transfers no longer impose 30-second whole-response timeouts; the Go transfer client has no timeout for these requests, so slow responses may finish normally. The IPA range sender fixture checks this request setting.
- IPA and Mac preflight metadata readers now accept HTTP URLs with user information and fragments, as the Go transfer path does; the Mac fixture confirms both direct and authenticated transfer clients send only the path. The IPA Info.plist selector also accepts the `.app` directory name handled by the Go predicate.
- Mobile IPA platform validation now accepts the same `.app` top-level directory predicate as Go. An offline IPA fixture confirms this package can be validated and published with account metadata when the Store response has no SINF entries.
- SAP certificate and setup requests now use the Store transport and its per-state-directory cookie jar, matching the Go appstore backend. A local HTTP fixture verifies a Store session cookie reaches the SAP certificate request and the SAP response cookie reaches the setup POST; the 1 MiB response cap remains enforced. The Go backend's 1 MiB SAP request-body cap is also enforced before network I/O. The release-mode live SAP setup and signing test passed with the pinned cached assets and public endpoints, without an Apple account or host Keychain.
- The Store guest now handles Foundation dictionary varargs and returns parser errors from plist and JSON decoding as guest values. The Store URL bag reader preserves the original response for the host's legacy `<Document>` normalization; a synthetic envelope retains unrelated binary and date fields through a purchase request. A release-mode public URL bag and SAP certificate request completed through the Store guest without an account. Local fixtures cover malformed plist fallback and decoded JSON Foundation values.
- Ordinary Store API responses now stop reading after 32 MiB of decoded data, matching the existing guest response budget without first buffering an unbounded body. The transport preserves non-200 response bodies for finance error handling, while SAP setup retains its separate 1 MiB success-body limit. A local HTTP fixture checks both the Store cap and a retained HTTP 500 body; the release-mode public URL bag and SAP certificate request still pass. IPA/PKG transfers continue through the streaming transport.
- `cargo clippy --target x86_64-unknown-linux-gnu --all-targets -- -D warnings` passed with the Linux Secret Service backend compiled in.
- `cargo check` passed for macOS x86_64, Linux x86_64 and ARM64, Windows x86_64 GNU and ARM64 GNU/LLVM, and iOS ARM64. Cross-target C dependencies required local cross compiler and archiver wrappers on this macOS host.
- `cargo check --target aarch64-apple-ios` and `cargo check --target x86_64-pc-windows-gnu` passed after the output-path change. The desktop release artifacts below were built from the preceding commit; rebuild them before testing this path change on a target system.
- `cargo check --target aarch64-apple-ios` passed after the mobile platform-version selection change. The iOS release binary below was rebuilt from this source.
- `cargo check --target aarch64-apple-ios` passed after the Store fallback-validation change. The iOS release binary below was rebuilt from this source.
- `cargo check --target aarch64-apple-ios` passed after the unpinned redownload timeout change. The iOS release binary below was rebuilt from this source.
- Release binaries were built for macOS ARM64 and x86_64 (Mach-O), Linux x86_64 and ARM64 (ELF), Windows x86_64 and ARM64 (PE), and iOS ARM64 (Mach-O). The macOS x86_64 binary ran under Rosetta and completed a public catalog search. The iOS binary is signed with `ldid` and private entitlements for a jailbroken device, declares iOS 15.0 as its minimum, and contains the Unicorn API symbols. `ldid -e` confirms the embedded entitlements, while macOS `codesign --verify` does not accept this signature; execution and trust must be checked on the target device.
- All seven release targets were rebuilt from source commit `072bea8`: macOS ARM64/x86_64, Linux ARM64/x86_64, Windows ARM64/x86_64, and iOS ARM64. `file` confirmed their Mach-O, ELF, and PE architectures. Both macOS binaries returned version 0.1.0 and completed a live iPhone/US public catalog search on this host, including x86_64 under Rosetta. The Windows ARM64 build script confirmed the PE machine type and absence of a dynamic `libunwind.dll` import. `otool -L` found no Swift dynamic library in the macOS ARM64 or iOS ARM64 executable; both link Apple's Security framework for account storage. Linux guest smoke results are recorded below; authenticated Linux, Windows, and iOS target runtime behavior still needs the checks below.
- All seven release targets were rebuilt again from source commit `94501f3` after the IPA platform-validation change. `file` confirmed both macOS Mach-O, both Linux ELF, both Windows PE, and the iOS ARM64 Mach-O architectures. Both macOS binaries returned version 0.1.0 and completed a live Apple/iPhone/US public catalog search with exit code 0, including x86_64 under Rosetta. Linux, Windows, and iOS runtime checks on these latest binaries remain outstanding.
- The current iOS ARM64 binary is `ipatool-ios-arm64`, rebuilt from source commit `8349123`; its SHA-256 is `b38422ac28d0cd45d1d077bf46e08d8877b22ed65e306d5ca30acf0f58b9dc98`. `vtool` reports iOS 15.0 as the minimum system version, `ldid -e` confirms the embedded entitlements, and `otool -L` shows no Swift dynamic library. It still needs execution on the target device. The build script caches the pinned Unicorn iOS static library under a stable target path.
- All seven release binaries were rebuilt from `505ae41` after limiting Store API response reads. `file` confirmed their Mach-O, ELF, and PE architectures; both macOS binaries completed a live Apple/iPhone/US public search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. Authenticated Store, iOS device, Linux account, and Windows runtime checks remain outstanding. SHA-256 values: macOS ARM64 `0736cb23ec9f6fcb38701914cbe4174627ec06d04a7953c5d18742deaf571047`, macOS x86_64 `ca3fc70055d77581f63ba85c62a56196c1ec71492bb1cbd8a96268e827ca8dc7`, Linux x86_64 `53a82aaecb1b8dfa511affbeea6e04538248e5d89de929eaac49f0355565e220`, Linux ARM64 `6d5cbc72d3cc759cd0ab512017cb860617049a9e9d6ad5ef993406ec1603328e`, Windows x86_64 `fa90331c1dd39d28d5c900755ac1104aab1e1918f6ee86b85a9ce8e5209705dd`, and Windows ARM64 `ef25393de8f4d3bc4c4d7843f75888dd8c1acb445ecf784091f55cf928bc243c`.
- All seven release binaries were rebuilt from `7c54247` after the Store guest parser and URL bag fixes. `file` confirmed their Mach-O, ELF, and PE architectures; both macOS binaries completed a live Apple/iPhone/US public search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. Authenticated Store, iOS device, Linux account, and Windows runtime checks remain outstanding. SHA-256 values: macOS ARM64 `744b07d84da85221efd98d4ade546affc9b683f67202194c5f54bd7b1af4793a`, macOS x86_64 `76cf5511b62c1452ff36dcc623a90b24084e3b672e2fd35cb86bbaf78bd4705d`, Linux x86_64 `5bcdfc77834b353dbfea5d587d33263b6dfc8e337713a742f49e11ca603587f5`, Linux ARM64 `abe99310813637c3bf1847f7985f62da6be3f8f396e9288a28902cb160bf3cf0`, Windows x86_64 `360dab00f47616080f77b82394739fb67190da0a79b751f498c61e171c6a4d14`, and Windows ARM64 `a9fc26c3b72a32b6b3f59c849df3f5590062987980ff9f1370c5514dc6d2a219`.
- All seven release binaries were rebuilt from `4bf2452` after bounding SAP request bodies. `file` confirmed their Mach-O, ELF, and PE architectures; both macOS binaries completed a live Apple/iPhone/US public search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. Authenticated Store, iOS device, Linux account, and Windows runtime checks remain outstanding. SHA-256 values: macOS ARM64 `2932be871b133ce63da3c16e9a7294698d717a1eb54e1c90f67344c17102382a`, macOS x86_64 `b9b9d8ef43c061531bb7dc09373895daab15588992190741c4f3dbbb00d8c50a`, Linux x86_64 `468c1d8fbddf61fc5a7382a773f5448f1fe7b411ad5749684b1f7b06959c7975`, Linux ARM64 `b3037edc61425189267c9aa65f5d3f26f89dfe63bf21222678efc7708d6f869d`, Windows x86_64 `7eb36456f0d7a313ac7580e821995d8ecf5b0385462690009b28f18f27545076`, and Windows ARM64 `fb167a9fc3e24ea2d721bbf7d016e74b1c6a56466c6cee15b84b293d917bdef9`.
- `scripts/build-windows-arm64.sh` reproducibly links the Windows ARM64 release with a checksum-pinned llvm-mingw toolchain cached under `target/toolchains`. The resulting PE reports `IMAGE_FILE_MACHINE_ARM64` and does not import the toolchain's `libunwind.dll`; Windows ARM64 runtime behavior still requires a target host.
- `scripts/build-linux.sh x86_64` and `scripts/build-linux.sh aarch64` rebuilt both Linux releases from current source with Zig 0.17.0 and a glibc 2.17 target. Zig rejects Rust's Cortex-A53 linker workaround on ARM64, so the script removes that flag; actual Cortex-A53 hardware still needs validation.
- Earlier Linux ARM64 and x86_64 release binaries booted inside QEMU with SHA-256-verified Debian netboot kernel/initramfs images. Both returned version 0.1.0, completed a live public `Apple`/US search, and served MCP over stdio with six tools and the expected invalid-search error. This checks executable startup, TLS/HTTP catalog access, and MCP transport on those artifacts; authenticated Store and package workflows remain untested there.
- The Linux x86_64 and ARM64 release binaries from source commit `505ae41` were retested in isolated QEMU guests with the cached Debian netboot kernels and initramfs bases. Both returned `ipatool 0.1.0`, completed a direct HTTPS public `Apple`/iPhone catalog search with exit code 0, and served MCP over stdio with `search_apps` listed and the expected empty-term error. The tested SHA-256 values are `53a82aaecb1b8dfa511affbeea6e04538248e5d89de929eaac49f0355565e220` (x86_64) and `6d5cbc72d3cc759cd0ab512017cb860617049a9e9d6ad5ef993406ec1603328e` (ARM64). These runs do not exercise authenticated Store transactions or package downloads.
- A previous Linux ARM64 and x86_64 release pair from source commit `18603f3` also booted inside QEMU using the same checksum-verified Debian netboot kernels and initramfs bases. Both returned version 0.1.0 and served MCP over stdio with `search_apps` in the tool list. These offline smoke runs did not exercise network, account storage, or package downloads.
- On the latest script-built Linux artifacts, ARM64 again passed version, live public search without `--country`, and MCP checks in QEMU. x86_64 passed version and MCP. Its direct HTTPS search stalled in the VM, as did an independent guest `wget` to the same endpoint, while DNS, ping, local HTTP, external HTTP, and host HTTPS worked. The same x86_64 binary then completed a live Apple HTTPS search through a temporary host CONNECT proxy. This points to the VM's direct HTTPS path to that endpoint, but direct HTTPS on a target Linux system remains unverified.
- The final Linux ARM64 and x86_64 release binaries from source commit `3a37d6a` were retested in QEMU using the same Debian netboot kernels and initramfs bases. Both returned version 0.1.0, completed a live public `Apple`/iPhone/US search directly over HTTPS with exit code 0, and served MCP over stdio with `search_apps` listed and the expected empty-term error. The x86_64 direct HTTPS path worked in this run without the temporary proxy. These guest checks do not exercise authenticated Store transactions or package downloads.
- The rebuilt Linux x86_64 and ARM64 releases ran in QEMU after the file keychain change. With an empty state directory, `--non-interactive auth info` and `auth revoke` reported `account not found in keychain` without asking for a passphrase. When an account item file existed, `auth info` required `--keychain-passphrase` before reading it. The guest commands performed no Apple account or network operation.
- The Linux x86_64 and ARM64 releases with the Secret Service backend ran the same keychain checks in QEMU guests without a D-Bus session and correctly fell back to the encrypted file keychain. This checks fallback behavior only; a live desktop Secret Service and an existing Go item still need interoperability testing.
- The latest Linux x86_64 and ARM64 release binaries from source commit `072bea8` booted in isolated QEMU guests using the cached Debian kernels and initramfs bases. Both returned `ipatool 0.1.0` and completed a live Apple/iPhone/US public catalog search with exit code 0. The synthetic Secret Service checks below used an earlier build of the same backend; authenticated Store transactions and downloads remain untested on these latest binaries.
- Linux x86_64 and ARM64 releases were rebuilt from source at `694120f` with `scripts/build-linux.sh` and booted in isolated QEMU guests. Both returned `ipatool 0.1.0`, completed a direct HTTPS Apple/iPhone/US public catalog search returning the Apple Store app with exit code 0, and served MCP over stdio with `search_apps` listed and the expected empty-term error. The executable SHA-256 values are `01003d35f4f0e217356ff5d16a6082cd763235c601e2561e5006c9033de043b1` (x86_64) and `c4d78bf96dc6bff92fea5edad312e76b1396a661dabfc0e6b484e33d7dad19b6` (ARM64). These guest checks do not exercise authenticated Store transactions or package downloads.
- The macOS ARM64 and x86_64 releases were rebuilt from source at `d29b801`; both ran a live Apple/iPhone/US public search successfully, including x86_64 under Rosetta. Windows x86_64 and ARM64 releases were also rebuilt from that source; `file` confirmed their PE architectures, and the ARM64 PE import table contains no dynamic `libunwind.dll`. Their SHA-256 values are `0dac07df9cf17cc29d93ca1b8deabc8ee44f5b3811a1992b523d4021056372ed` (macOS ARM64), `4c74992c52e8ae37f392ef54306f80f76012eef08f1a0ade448dc54786bd7556` (macOS x86_64), `55c7a4fe0313a10c8d79e6797170b96ec0f318f37f1e905e9f8076a2898b0b56` (Windows x86_64), and `b089c1af6385ac2b9e0147d164f0c139fb06f84e77597d40447faac3921058bf` (Windows ARM64). Windows target runtime checks remain outstanding.
- All six desktop and Linux releases were rebuilt from source at `ce9a080` after the HTTP 500 fallback fix. macOS ARM64 and x86_64 again completed a live Apple/iPhone/US search. Linux x86_64 and ARM64 again booted in QEMU, returned the Apple Store app from the same public search, and passed MCP tool-list and empty-term checks. `file` confirmed both Windows PE architectures; the ARM64 PE still has no dynamic `libunwind.dll` import. SHA-256 values: macOS ARM64 `c9252969b984b14891303342fc8c8b68843b70befa84b1df90d15ba79e814550`, macOS x86_64 `abf7d54d19d089dbbd9f2107852f10d7307ebcca1ca7b76f3daf80ccafe83f18`, Linux x86_64 `e65373dde80870999655c60fc379b9156b113dcb4445cac7e7103a608032f21c`, Linux ARM64 `9c162b51286b9556374730e4bd1cbfbdc9afd62925e9d2e3230495fcc607bb4e`, Windows x86_64 `7635471e4444a8ee5040b03e987356e97b4f8456fd06259f9520e1a25619de34`, and Windows ARM64 `95cffb6eb5c00c429ef84f3a0d027508aafb5373846b24ef1b8122fb17eee73f`. Authenticated Store and Windows runtime behavior remain untested on these binaries.
- All six desktop and Linux releases were rebuilt from source at `1df2bcb` after HTTP IPA metadata support. Both macOS binaries completed a live Apple/iPhone/US search. Both Linux binaries booted in QEMU and passed MCP tool-list and empty-term checks; ARM64 completed the public search on its first run, while x86_64 timed out once at HTTPS and succeeded on a second isolated boot. `file` confirmed the Windows PE architectures, and Windows ARM64 still has no dynamic `libunwind.dll` import. SHA-256 values: macOS ARM64 `3c3244a634d9d7c6acef50e2bd828f910de79f538be96938777bb80c66ec1a32`, macOS x86_64 `97948f2fd830942c0a3f81c662e4965f36ab02688e951bfd41b62428b436b851`, Linux x86_64 `bdf633f12211e7a053aa0c4ca2be24cb1be6f567fd7dadbb1b13e86deeae4021`, Linux ARM64 `2e0f1f7d3b662fe70f5006f0d7887cd029b1b0beba30d31ceb55def29c0c48d5`, Windows x86_64 `d128f47ca7f51cd513441c32914ea3ba3c20dd7e8ba5f079b08b537aba8a2a3a`, and Windows ARM64 `4815160720c00c0b1855b0113a6c7df7ec7661df64fbc1b8a7c00db6716c276f`. Account and Windows runtime behavior remain untested on these binaries.
- All six desktop and Linux releases were rebuilt from source at `6f226b9` after Mac preflight HTTP support. Both macOS binaries completed a live Apple/iPhone/US search. Linux x86_64 and ARM64 booted in QEMU and passed version, direct public search, MCP tool-list, and empty-term checks. `file` confirmed both Windows PE architectures; Windows ARM64 still has no dynamic `libunwind.dll` import. SHA-256 values: macOS ARM64 `348c89c2dbd42aa04c778febab67719d359154129970cec3247b36a795d2f999`, macOS x86_64 `2f0f36fe0faee4fe01bf508dc4c8ac486c47027480a7eb09c3f0d6b98a4a61bb`, Linux x86_64 `6a519d2444c4ef60ec330c700d73f8499dad1ab82c96a6ca2bb67810e530fdee`, Linux ARM64 `cf9d94d1ae76c4c3b03430313908ffb235bebf1bb520880a94c17cf474662710`, Windows x86_64 `9042fa6ab8a690464996500ad233aef7210f7772e6d3de164ab4b3641e4545e5`, and Windows ARM64 `c3e6b5390364e5399470af2d43897b87a3a451ded0dd3ef4616bd0a88f24ffc4`. Authenticated Store, device, and Windows runtime checks remain outstanding.
- All six desktop and Linux releases were rebuilt from source at `175007c` after removing the artwork size limit. Both macOS binaries completed a live Apple/iPhone/US search. Linux x86_64 and ARM64 booted in QEMU and passed version, direct public search, MCP tool-list, and empty-term checks. `file` confirmed both Windows PE architectures; Windows ARM64 still has no dynamic `libunwind.dll` import. SHA-256 values: macOS ARM64 `f6cd23dad20d1d51e96a8cde19b1b0c652dc7c3b8de2008a61ca352fd7d8b51c`, macOS x86_64 `2fd0aeac17e6ae4d232e48992955bf411b7b827981c32afbf99927896a06fa5c`, Linux x86_64 `eb8e7d0f4b2628352ed4571817921f4f29b81a1c70ab1b0653a0c11eb85a2216`, Linux ARM64 `ba2fee872c9a801b2cc32553e13b885dbf76279f834db8ab951e0bd856ef577b`, Windows x86_64 `217ff658e9203b5e50cc0e49d2b32ffdf7cd8b5f114780abb8c31b84bc213daf`, and Windows ARM64 `beb92c38bc552f332288e98a45b05ffe4ace89ee67d50434727ad2b9cf9e003a`. Authenticated Store, device, and Windows runtime checks remain outstanding.
- All six desktop and Linux releases were rebuilt from source at `47ee60c` after the streamed Mac preflight change. Both macOS binaries completed a live Apple/iPhone/US search. `file` confirmed the two macOS Mach-O, two Linux ELF, and two Windows PE architectures; the Windows ARM64 PE still has no dynamic `libunwind.dll` import. The local 33 MiB preflight HTTP/XAR test exercises the changed path; Linux and Windows authenticated target workflows remain untested. SHA-256 values: macOS ARM64 `d817bc3af146b3e4fb3def7f3224c2b7eef4063ddc0a2a265e3c0fc439428a3d`, macOS x86_64 `fc8b3403ec9cbbfaa77261c4a6bf3e082810058a23728d1c178d23689d30d3a5`, Linux x86_64 `f5b89526f5887c77f03c7819112f2ee45e5239cbb30f45352bdc553fb872856e`, Linux ARM64 `4c3a1e74d194c2d98639386c8ddb5c30089a1d64d0f4ec5d70dbce6283106004`, Windows x86_64 `68151350d4611187ea8de78da08fa2ce57c9d8e3ef099434febb7478ca3cb8c1`, and Windows ARM64 `a3fc95f0fc9c2830766bd8d69be572401be481bb4cc7324cf0e1f988bfd1e7cc`.
- All six desktop and Linux releases were rebuilt from source at `5c1fce0` after the authentication `Retry-After` date fix. Both macOS binaries completed a live Apple/iPhone/US search. `file` confirmed the two macOS Mach-O, two Linux ELF, and two Windows PE architectures; the Windows ARM64 PE still has no dynamic `libunwind.dll` import. Fixed-clock unit tests cover the changed login retry path; authenticated target workflows remain untested. SHA-256 values: macOS ARM64 `98e607974e6206a4618488144cee4226371d489af498ae9eab99ab1dbde0cbee`, macOS x86_64 `1c67380698a475a3f9458e3cfecb9334e662d99bb5eb05fa5592c126fb413cbd`, Linux x86_64 `e075923bd0dcddab467a15f1db64f9692271a92d5188b43a166b09c3bd4c1b42`, Linux ARM64 `442b32d366873b1abfb47af0f3e74d68b1c33947808248a1b03150b0678ccbe2`, Windows x86_64 `fbfdf6a46f7b970969ad49a249978c8d9b89bcea8667e05ac1d2dab4802392f5`, and Windows ARM64 `c411e7c52aa70cfef279b9467bb39ca46a8afc1426a2073dc6577042d15d259d`.
- All six desktop and Linux releases were rebuilt from source at `0e7f23a` after the shared transfer-cookie fix. Both macOS binaries completed a live Apple/iPhone/US public search, and `file` confirmed the two macOS Mach-O, two Linux ELF, and two Windows PE architectures. The Windows ARM64 PE has no dynamic `libunwind.dll` import. A local HTTP fixture verifies a session cookie reaches the streamed package transfer; authenticated downloads and iOS device execution remain untested. SHA-256 values: macOS ARM64 `e4a8f99cead597ab75391b6b5843b847f99dffc0f526a07dc89ba74b7ea4bc6a`, macOS x86_64 `e62b831a4879cb24ad689e4dcf13f3c9f3f1e464a3cdb03b13dee438653fd827`, Linux x86_64 `bbf6cda51b615aaca4fbdedbe83debe64fe9b43b635f4b85ac3943106e0d5a86`, Linux ARM64 `27ba9f33ca0a8fe901f595310db3c3b3ecba419329714aecc167254ac44fe64e`, Windows x86_64 `d20e16cefc6fc786479b47c1cb4692656711a98c7db11cb97c82e6abd2befe28`, and Windows ARM64 `49e8373acb34bfaf5231e3fdc8a3ce21f343575ab7108f4f78cfc02ede03bfab`.
- All six desktop and Linux releases were rebuilt from source at `d8f4790` after cross-client session-cookie sharing and transfer decompression fixes. Both macOS binaries completed a live Apple/iPhone/US public search. `file` confirmed all seven output architectures; the Windows ARM64 PE has no dynamic `libunwind.dll` import, and the iOS binary retains its `ldid` entitlements and iOS 15.0 minimum. Local HTTP fixtures verify session-cookie sharing across Store clients, isolation between state directories, and gzip artwork decoding. Authenticated Store and target-device workflows remain untested. SHA-256 values: macOS ARM64 `ce69c7f61f178f452859d1465ba501eb8567ec846ba08a6ed5cd63c2effefb00`, macOS x86_64 `7c9e62976455fa43c331120951d2b732579ebdba92a36c3229ba981272ae2281`, Linux x86_64 `b0e32bc35a12292ed343cf25ea216191910570de3da8958f1e2ff982170a7500`, Linux ARM64 `0f4e0d8d0253162d9f1e0649763ba1c5db066c8ebe285e8575513beda4eb7c8a`, Windows x86_64 `ce5a3e19ad318b5282c5560d43c5de991fcd934ba2ef4c7bce8b5b795c8caa62`, and Windows ARM64 `3351a0a03aa3f0914920efbdc113f85823a2c87877a1a0e0771a36ef7cf36bc0`.
- The Linux x86_64 and ARM64 binaries from `d8f4790` booted in isolated QEMU guests built from the cached Debian netboot kernels and initramfs bases. Both returned `ipatool 0.1.0`, completed a direct Apple/iPhone/US public search with exit code 0, served MCP over stdio with `search_apps` present, returned the expected empty-term error, and powered off normally. The copied guest executables matched the release SHA-256 values above. These checks do not exercise authenticated transactions, downloads, or a desktop Secret Service.
- All seven release binaries were rebuilt from `b92b799` after removing the extra artwork and IPA range timeouts. `file` confirmed their architectures, both macOS binaries completed a live Apple/iPhone/US public search, the iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. The latest Linux binaries have not been rerun in QEMU after this timeout-only change; authenticated Store, iOS device, and Windows target execution remain untested. SHA-256 values: macOS ARM64 `96321c8874978948353702bcb6eb19ff60b1b693c1dde5d06fa23ffc3dfddfc4`, macOS x86_64 `38aa92314fd9b65ea6ad6accd0d07811446b33b128e8273e76575fa62b257d4e`, Linux x86_64 `9fbad07f8c9ea9eaa0b52c01669a24d9efc4f45c930880dd799be58e2955265c`, Linux ARM64 `add635b87395995c311fcc41f910da1f370352754604ee496e12b332719a19c2`, Windows x86_64 `42f12cc317d5a21df47610d0966e5977a616e456c5a2c52047543ea0c484d720`, and Windows ARM64 `a85c938a4d97836e7f6ae15e37a23fe9cd02db2049bc8af29252028668ed1c59`.
- All seven release binaries were rebuilt from `ebaa106` after accepting Go-compatible metadata package URLs. `file` confirmed their Mach-O, ELF, and PE architectures, both macOS binaries completed a live Apple/iPhone/US public search, the iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. The Linux releases have not been rerun in QEMU after this URL-validation change; authenticated Store, iOS device, and Windows target execution remain untested. SHA-256 values: macOS ARM64 `c88b1aeebc9bc1697960b3401501f6a2b13f6b359445df874867e276e3b3b7e6`, macOS x86_64 `9438b0c4764c3b9328ead59cdd395535555de7c8e7b3768caac9c0c61f625349`, Linux x86_64 `ef3abbcba6fa2d5e7cb27264ce816b388ebcf660bbb3b607093ba4f5bafb7498`, Linux ARM64 `28e97a2f98819801b8395d523adfe817ad9f8663b0a192dbe88e93b3f3acf65c`, Windows x86_64 `48c2580a6fc77b4a8bd89d1605c28acf89a6e09be663bcf6a39ca79f0a5fc75a`, and Windows ARM64 `59f79850d3fa5172c80f387d383453648d48d5e5d2314269dc6ec7ec53d20a3c`.
- All seven release binaries were rebuilt from `debc282` after matching Go's top-level IPA predicate during download. `file` confirmed their Mach-O, ELF, and PE architectures; both macOS binaries completed a live Apple/iPhone/US public search, the iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. The Linux releases have not been rerun in QEMU after this IPA-only change; authenticated Store, iOS device, and Windows target execution remain untested. SHA-256 values: macOS ARM64 `a8d91cd734a84ac0931681ae5807817088a2b6370491345c8b62c7b2fdfeac9e`, macOS x86_64 `0abba249fd54831f7be37d360f69b6ee03ff66bee506eb8cc29d8f23cff55e30`, Linux x86_64 `f1fab2047320d1b6bfea9c0991a5e9933bcad917566ec5e4243c5de1a0cd0344`, Linux ARM64 `f175131448ba9967ac43f0ecc46d4a0ee8580df813726723431fb58a7f750362`, Windows x86_64 `2d2b4e1853740d766dee80a173a4274ffbcff585678b197983b41e2e5d6f9b0b`, and Windows ARM64 `4066a62a94c7c4c93c5523c9c1ed4a3eace525a582930a6fb714f9983a1d6338`.
- All seven release binaries were rebuilt from `0845cbf` after sharing Store cookies with SAP setup. `file` confirmed their Mach-O, ELF, and PE architectures; both macOS binaries completed a live Apple/iPhone/US public search. The iOS binary retained its `ldid` entitlements and iOS 15.0 minimum, and the Windows ARM64 PE has no dynamic `libunwind.dll` import. Authenticated Store, iOS device, Linux account, and Windows runtime checks remain outstanding. SHA-256 values: macOS ARM64 `a0f0175e270ab8ee892b0f86da157f85420f79325e123ba794d010de730c2bcc`, macOS x86_64 `a0d12a4083261ae9b6d56eae8f1e6f447afc92635c4d4a198dba3bcb4ccbcc26`, Linux x86_64 `e6bc4e262fd2052913a4c6c38d1fdac22093fdce870233bf45fe9e1ff10cce12`, Linux ARM64 `94e08ce844920813fc95b20d5d1ff8300c35603d94c60fd360622958706e1712`, Windows x86_64 `60495211121f1ba3d86a88ce6b5f5c872470ee3970b99a1d700a09c2bfcdc16f`, and Windows ARM64 `9c5b6744e05d254bc460dcfc2c3e50454c03644bf1d234b98683b53e6c6c56cb`.
- An isolated Linux x86_64 QEMU guest ran both GNOME Keyring and secretsd in separate checks with a session D-Bus bus and a virtio random device. A Go helper using the reference backend's `github.com/byteness/go-libsecret` package wrote a synthetic `account` item with the Go keyring JSON envelope, `profile=account`, and `application/json` content type. In both services, the rebuilt Rust binary returned `{"name":"Synthetic","email":"synthetic@example.test","success":true}` from `--non-interactive --format json auth info` and `{"success":true}` from `auth revoke`, both with exit code 0. The GNOME check used an unlocked test collection relabeled `ipatool-auth.service`; the secretsd check created a collection with that label. These checks exercise the live D-Bus protocol and Go item format without accessing a real account or the host Keychain. They do not prove migration from an actual account item created by the full Go CLI.
- The pinned Apple Store guest boot and StoreAgent initialization tests passed using cached framework assets, without an account or device.
- Twenty-four additional opt-in tests passed with locally cached assets, public endpoints, or the current host's `fairplayd`, including guest ABI and memory guards, authentication parameters, StoreAgent KBSync, public bag retrieval, live SAP setup/signing, FairPlay image loading, and hardware MAC selection. These tests do not perform an authenticated Store transaction.
- On source revision `a142bd0`, the opt-in pinned Store boot and authentication-parameter tests passed, StoreAgent generated KBSync, the current host's `fairplayd` loaded into Unicorn, and a public SAP setup signed a test request. The release-mode full public SIDB recovery again matched the Go fixture. These checks used cached assets or public endpoints without a real account; they do not validate private enrollment or authenticated downloads.
- A live non-interactive iPhone catalog search succeeded without `--country` or keychain access. `IPATOOL_SAP_CACHE_DIR` selected the four prevalidated framework files and booted the Store guest; an explicit invalid cache fails without fetching a restore image.
- The rebuilt macOS ARM64 MCP server completed a live public `search_apps` request with `country: "JP"` and returned one result without accessing account storage.
- The 26B118 Go evaluator generated 208 output and full-state vectors from an account-free synthetic model; Rust matches all 208. With an extra eighteenth domain at the post-lookup XOR site `0x100222c58`, Rust now matches Go on 205 outputs and the three index-domain rejections. A checked 17-domain synthetic variant confirms that those three cases instead take the direct XOR and match the Go vectors when that extra domain is absent. Private native capture still needs differential validation.
- Store version lists now preserve empty string identifiers and stringify Boolean identifiers as Go does. The focused response test, all 335 active library tests and 40 CLI tests, and Clippy pass; 43 opt-in tests remain skipped. A current Linux x86_64 release was started in a read-only QEMU snapshot, but the guest did not emit the smoke-test markers, so this run provides no runtime validation.
- All seven releases were rebuilt from source commit `fa637fe` after the version-list conversion fix. `file` confirmed iOS/macOS Mach-O, Linux ELF, and Windows PE architectures; both macOS releases completed a live Apple/iPhone/US public search. The iOS executable retains `ldid` entitlements and an iOS 15.0 minimum, and `otool -L` lists no Swift dynamic library. The Windows ARM64 script checked the PE machine type and absence of dynamic `libunwind.dll`. Authenticated Store, Linux/Windows target execution, and iOS device workflows remain unverified. SHA-256: iOS ARM64 `f279b632b99e736f1bc7d23b9d5b6b9433d1ca8a80c9f6fb5b7b0ba2d59b4906`, macOS ARM64 `51f03dd828d184d267ed5f15db168e1039b51b5089adb46edcc52da63726856a`, macOS x86_64 `a5199a9b0677eefd291c37428b3b7197330c8bc7489a4721596acf7f723d3b19`, Linux x86_64 `d0397d6a50288a3e514738511769f82de23917a5db4544783f307c00cfdbcc12`, Linux ARM64 `59d779c0a18614b1b2ec071197df04234edb294fe79df654edac1677b653d42c`, Windows x86_64 `2239a39207dc78544948066b6c2c46550d534f2282fdd32f615c60c27e13cc67`, Windows ARM64 `6102829ee30c17150ad2053c327e9b1f3a74a9a827ecfac540657a6e48ca9537`.
- The latest Linux ARM64 release (`59d779c0a18614b1b2ec071197df04234edb294fe79df654edac1677b653d42c`) ran in a read-only QEMU/HVF snapshot of Debian 13 `debian-13-genericcloud-arm64.qcow2`. Its SHA-512 matched Debian's published `SHA512SUMS`. The guest reported `aarch64`, `ipatool 0.1.0`, and a one-result Apple/iPhone/US public search; both commands exited 0. This checks Linux ARM64 process startup, DNS/TLS, and public catalog access. It does not check Linux account storage, authenticated Store operations, or package downloads.
- The latest Linux x86_64 release (`d0397d6a50288a3e514738511769f82de23917a5db4544783f307c00cfdbcc12`) ran in a read-only QEMU/TCG snapshot of Debian 13 `debian-13-genericcloud-amd64.qcow2`, after that image passed Debian's published SHA-512 check. The guest reported `x86_64`, `ipatool 0.1.0`, and the same one-result public search; version and search exited 0. This replaces the inconclusive run against the unrelated Debian image above. Authenticated Linux workflows remain unverified.
- At source `cd6d9f0`, release-mode opt-in tests again passed full public SIDB model recovery against the Go fixture, loading the present macOS 27.0.1 `fairplayd` into Unicorn, live account-free SAP setup and request signing, and pinned StoreAgent KBSync generation. The `fairplayd` test did not skip: the 36 MB host image exists and has SHA-256 `28b4c7b2a5a0409c5020da55fc3984713a8e2b0eec8557076c8717f7166d003e`. These tests do not validate a private FairPlay capture or an authenticated Store transaction.
- A local differential check against a freshly built Go reference found that `fairplay-decrypt` diagnosed an IPA with a SINF but no encrypted Mach-O as missing a private model. Rust now inventories Mach-O load commands and adjacent SUPF data before model selection, as Go does, so the same synthetic IPA reports `IPA contains no supported encrypted Mach-O images`. Thin-image probes use the ZIP member size for range checks, without reading encrypted pages just to choose an error. The full active suite (337 library and 40 CLI tests) and Clippy passed, plus focused tests for the missing-SUPF case. A new macOS ARM64 release returned the same error and exit code as Go for the synthetic IPA. No account, device, or private model was used.
- The iOS ARM64 CLI was rebuilt from `566d1ef` with `scripts/build-ios.sh` (SHA-256 `d1971228b9b4b7225da7025e0b86976c4576cfbfdba9d07ca47aa86d19a9c9f0`). `file` identifies an ARM64 Mach-O, `otool` reports iOS 15.0 minimum and no Swift dynamic-library imports, and `ldid` shows the CLI entitlements. Device execution remains unverified.
- All seven release targets were rebuilt with the FairPlay preflight fix at `566d1ef`; `file` confirms their iOS/macOS Mach-O, Linux ELF, and Windows PE formats. Both rebuilt macOS executables returned one Apple/iPhone/US public-search result, and the x86_64 executable reported the same synthetic IPA error as the Go reference. The Windows ARM64 build script checked the PE machine type and lack of a dynamic `libunwind.dll` import. Other target-runtime and authenticated workflows were not rerun for this change. SHA-256: iOS ARM64 `d1971228b9b4b7225da7025e0b86976c4576cfbfdba9d07ca47aa86d19a9c9f0`, macOS ARM64 `9c1079503a31c04c8045b3e1bb3743ec42131e9385c891d70e2fae40eeb055f1`, macOS x86_64 `f2419f250e1025fac6050659929dbb91a45f8b11e4683e7146e307d257a155e5`, Linux ARM64 `8f9cb0024f475c4c09b18452368bcb18f2124112be917f44aa722f6646e695bf`, Linux x86_64 `01fefbd7350c9b0c453928a8dcdd82a277abe2ac001494cb8b11587b5398edfd`, Windows ARM64 `15ac7bf69d515f4419214c4ede2088aa798c4cffe9ac4f923bce2902bb7a22b6`, and Windows x86_64 `b9b1066cd4ce198e0081ca1d1d935eafbc7d9a9885faa6a8d8fc130c1912a154`.
- Those current Linux ARM64 and x86_64 releases were then run in read-only Debian 13 QEMU/HVF and QEMU/TCG snapshots, respectively. Each guest reported its expected CPU architecture and `ipatool 0.1.0`; each completed a live Apple/iPhone/US public search with one result and exit 0. Each also ran `fairplay-decrypt` on the same synthetic SINF-only IPA used in the Go differential check and returned `IPA contains no supported encrypted Mach-O images` with exit 1. The guest tests used no account, private model, or host Keychain; authenticated Store and real IPA decryption remain unverified.
- A synthetic IPA error matrix found that Go rejects duplicate ZIP member names before checking encrypted images, while the Rust `zip` reader silently de-duplicates those central-directory entries. Rust now scans the original ZIP central directory and rejects duplicate or hidden entries before FairPlay model selection or IPA publication. The scan uses a cloned handle to the already-open IPA. A regression test verifies both diagnostic and decrypt entry points reject the duplicate and create no output; 339 active library and 40 CLI tests, and Clippy, passed before the final error-wording adjustment. The nine focused IPA tests and Clippy passed after that adjustment. Real account and private FairPlay validation remain outstanding.
- All seven releases were rebuilt from `7ef8bb9` after the duplicate-entry fix. `file` confirms the intended Mach-O, ELF, and PE architectures; the iOS CLI retains an iOS 15.0 minimum, `ldid` entitlements, and no Swift dynamic-library import. Both macOS executables returned one result from a live Apple/iPhone/US public search and rejected the duplicate-member fixture; the ARM64 result has the same error and exit code as the freshly built Go reference. The Windows ARM64 build script checked its machine type and absence of dynamic `libunwind.dll`. SHA-256: iOS ARM64 `a13ebd804e9f8e8b59518b48d5afbba667320efd2229111979a5638b80b18d13`, macOS ARM64 `1e5c44e4031a578ace8c61ecbed919213fa87e6ee2cc5d27d22ae470713ffbcc`, macOS x86_64 `7cf265f67538229e62557ce1a51ca8815a0f7047ee777ae3dcff09dca983ddf2`, Linux ARM64 `8a99732213f9f9ed32e7e932976c3ed2cd5aab207bd344aecb63bc9a732ec4a1`, Linux x86_64 `e61e84e07195c9e975081e31e2f54a7cf5e3bd5b26694d18320ba10e6ea90ea5`, Windows ARM64 `c850a96f38b8eed192534db458ad76786980549e2ba23675d613c625e7c28dfa`, and Windows x86_64 `b7aa4834158d9cc898df3e1fcaabeac1213a24414a057dda8791abad4cffff3c`.
- The current Linux ARM64 and x86_64 releases ran from read-only Debian 13 QEMU/HVF and QEMU/TCG snapshots with no account or private model. Both returned `ipatool 0.1.0`, rejected the duplicate ZIP fixture with Go's `duplicate IPA member` error and exit 1, and took the normal encrypted-IPA fixture to the expected private-model diagnostic with exit 1. These runs confirm the cloned file-handle directory scan works in both Linux executables; they do not validate real decryption or authenticated Store operations.
- A synthetic FPSENR1 enrollment model and signed ARM64 encrypted IPA generated by the existing unit fixture were decrypted successfully by both the Go reference and Rust. All four output IPA members had identical uncompressed bytes, including the decrypted Mach-O; the complete ZIP files differed because the two writers emitted different compressed bytes and Go added an extended timestamp extra field. The Go report exposed a real schema gap in Rust. Rust now emits the Go `model_build`, `provider`, `oracle`, image geometry, page-key and app-mask digests, mutation scope, verification flags, warning text, and counter names. A field-by-field comparison of the new Rust and Go JSON reports found only the expected output path and output SHA-256 differences from the distinct ZIP files. The fixture's Go page-key and app-mask digests are asserted in the Rust regression test. All 339 active library and 40 CLI tests and Clippy pass; 43 opt-in tests remain skipped. The synthetic model does not establish validity for a private real-world FairPlay capture.
- All seven release targets were rebuilt from `4914793` after the report parity fix. `file` confirms the intended Mach-O, ELF, and PE architectures; the iOS ARM64 binary retains iOS 15.0 minimum, `ldid` entitlements, and no Swift dynamic-library import. Windows ARM64 passed the build script's PE machine and dynamic `libunwind.dll` checks. SHA-256: iOS ARM64 `bab750870b07aef96ea8a0c032fee488aa83de1abbe12c24ee3df50db1b1da6a`, macOS ARM64 `2e9631b7386efa4497841bd59591c1e16eccef92855d3d8f7f4ed1e4f779bf53`, macOS x86_64 `b6f5d171090c0574fe370dbc72aa5fe341694707b63f9105bf8c590d53cf6e37`, Linux ARM64 `ce4b472641a6e34629833488cb31523756bda4795d53162649ace872fbe619b3`, Linux x86_64 `996c6969ce0550155055f64972571d95e46611e17035c87b09bb315d10959966`, Windows ARM64 `87d1f438c1d27a672d3027977bc2169290c8ecd1c28ae6d549e4139bea0fc185`, and Windows x86_64 `3fc79d348756a3a4d85448bc1e6e4b50ea88e8988a0b1b57d879aa27ac7fb1ba`.
- The current Linux ARM64 and x86_64 releases ran in read-only Debian 13 QEMU/HVF and QEMU/TCG guests with the synthetic IPA and model. Both decrypted one image and one page with exit 0, producing the same IPA SHA-256 as the macOS Rust run (`aec4b92e76bc7cc7c073a61c1054f02a1d9518c8676410cc707f7bd7a328e32b`). Both reports included the expected model build, image/page counts, ordered page-key digest, and app-mask digest. This validates portable synthetic FairPlay decryption on Linux, not private captured material or authenticated Store use.
- The synthetic FPSENR1 model was converted into a selector-bound FPSENR2 model, and an existing FPSENR3 unit fixture supplied a separate model/SINF pair and matching encrypted ARM64 image. The current macOS Rust release and freshly built Go reference each decrypted the FPSENR2 and FPSENR3 IPAs successfully using both an explicit model file and a two-model registry with one matching selector. For all four cases, every output IPA member had identical uncompressed bytes, and the JSON reports matched field by field after normalizing each run's output path and whole-ZIP SHA-256. The version 2 report identified model version 2 with provider v1; version 3 identified model version 3 with provider v3. All fixtures were synthetic and account-free; private captured models and real-world IPA decryption still require validation.
- `fairplay-doctor` also matched Go for the synthetic version 1, 2, and 3 file cases after excluding only `created_at`; version 1 returned not ready on both sides, while versions 2 and 3 were ready. Two-model version 2 and 3 directories exposed nondeterministic Rust `models` ordering. Rust now sorts model diagnostics by path, as Go does. The rebuilt macOS ARM64 release produced the same directory doctor reports and exit codes as Go after excluding `created_at`. The new ordering test, all 340 active library and 40 CLI tests, and Clippy pass; 43 opt-in tests remain skipped.
- All seven release targets were rebuilt from `4cca242` after the model ordering fix. `file` confirms the expected iOS/macOS Mach-O, Linux ELF, and Windows PE architectures. The iOS ARM64 executable retains its `ldid` entitlements and iOS 15.0 minimum, and `otool -L` shows no Swift dynamic-library import; the Windows ARM64 script checked the PE machine type and absence of a dynamic `libunwind.dll`. The macOS ARM64 release reran the Go differential for two-model version 2 and 3 doctor reports. Authenticated Store, iOS device, Windows runtime, and private captured FairPlay workflows were not rerun for this ordering-only change. SHA-256: iOS ARM64 `c35fa861e37e80b8b91ac194cf259678b3ff45f581049bcab8ef80705820f0ca`, macOS ARM64 `5d625864053edc84409a23a53d1bcbf617764f1afb0d286113ffc384715fa95f`, macOS x86_64 `277ef0762aab021c0b07ddb9ee267d4349ad4f226076c94fa1447746cd77a8aa`, Linux ARM64 `87211a90d3ba112c27a5f71829546c19c211d3ad555bb7a69c4483db3845722d`, Linux x86_64 `d9ca4a7e112b8875063ad512bd8dac20c1dfa95192905d8cd146086e0dd38bab`, Windows ARM64 `9c414e35556aacf522f5b72993df8a79507afd7e59017bea3548af5e01775d02`, and Windows x86_64 `90559afb1e80f50d26ebc1355ac18471792d6f3217988e023f771c9171d4720a`.

- A synthetic IPA structure matrix compared the freshly built Go reference with the Rust macOS ARM64 release for SUPF variant 3, two encrypted Mach-O members, an encrypted member alongside an unencrypted one, and fallback from an invalid preferred SUPF to a valid variant 5 candidate. All four runs exited successfully; normalized decryption reports and the uncompressed bytes of every output ZIP member matched. A Rust regression test also covers two encrypted members using SUPF variants 3 and 5 while preserving an unencrypted member. This does not replace validation with a private captured IPA or a device.
- A further differential found that Go counts every ZIP member ending in lowercase `.sinf` when enforcing the single-SINF rule, regardless of directory, and ignores uppercase `.SINF`. Rust now uses that same inventory rule. Go and rebuilt Rust debug executables matched on three synthetic IPAs: an extra lowercase SINF rejected by both, an extra uppercase SINF accepted by both, and the sole lowercase SINF outside `SC_Info` accepted by both. For successful runs, normalized reports and all uncompressed output members matched.
- All seven release targets were rebuilt from `5ed8ed8` after the SINF inventory fix. The rebuilt macOS ARM64 release repeated the three Go differential cases with matching exits, normalized reports, and uncompressed IPA members. Both macOS binaries returned the same result for a live public Apple/iPhone/US search. `file` confirmed both macOS Mach-O, both Linux ELF, both Windows PE, and the iOS ARM64 Mach-O formats. The iOS binary retains its `ldid` entitlements, iOS 15.0 minimum, and no Swift dynamic-library import; the Windows ARM64 build script checked its PE machine type and absence of a dynamic `libunwind.dll` import. Authenticated Store, iOS device, Windows runtime, and private captured FairPlay workflows remain unverified. SHA-256: iOS ARM64 `15fc690c34a2a8d4c354f2e901fbad8a27738f6cd642326548ef83c3d5b320b6`, macOS ARM64 `354d2378ba78b7c494f505a0a6bfcfc2e487d6fb7f1b8f0919cabd081d8e6eca`, macOS x86_64 `304d5b6c1e5c8ea7ec7a86bb9509288746c0d394df58dd6e9ad215e9c80049d4`, Linux x86_64 `1bdbbef570a35cf600875e0efa365609551061cee35138fd2df8f565021f4794`, Linux ARM64 `ff934ec24bfb29112ed63860d69f78ed22837d6961a46b3712310f277779ffcc`, Windows x86_64 `62c16e5e4f7d55521bd08e21a182f71bb0c9d6725a81b837ee49774b27bee6a5`, and Windows ARM64 `52afd678c00dc14d016a2bdbc39f97cedf6`.

- A synthetic universal Mach-O with two encrypted ARM64e slices exposed a Rust-only failure in the final mutation-range audit: Rust compared each slice with the entire file after both slices changed. The Go reference decrypted both slices successfully. Rust now audits each slice against its own before/after bytes, matching Go. The rebuilt Rust debug executable and Go produced identical normalized reports and uncompressed IPA members, including both decrypted pages and cleared cryptids. A regression test constructs both encrypted slices with their absolute-offset page keys and checks the two report entries.
- All seven release targets were rebuilt from `a958e9f` after the universal Mach-O fix. The macOS ARM64 release decrypted the two-slice fixture and matched Go's normalized report and every uncompressed IPA member. `file` confirmed iOS/macOS Mach-O, Linux ELF, and Windows PE formats; the iOS binary retains its `ldid` entitlements, iOS 15.0 minimum, and no Swift dynamic-library import. The Windows ARM64 build script checked its PE machine type and absence of a dynamic `libunwind.dll` import. Device and authenticated workflows remain unverified. SHA-256: iOS ARM64 `dab212e02405c9a124d5d0d3755510e5dea35ac9985defbe6fb007bc9ba5c93c`, macOS ARM64 `d0158ab17b4d52b184cb4f8d9942025a6e9a8a390f67b1ec06b3045043123c9f`, macOS x86_64 `371464057d9534de15aa765b5d10e5d83e9a0dd5c056fdb5f0bdcdfb978f0d2b`, Linux x86_64 `03eb8858575bb5d1fc3981c7e5fce132a7f89e0687eeed3da6a7c1f1b81a683b`, Linux ARM64 `f58344e232256e2d451f83932b327ca55a84f71075b11ae34f76af57f476670e`, Windows x86_64 `618da638f6278efb99d632216b2a8a1ef66c0cbb6a43b7cb5eeb7f98a311ed9e`, and Windows ARM64 `a74025443dadc70dc5ea3eff101ea2016e81724744f8a38091a14bf1a2798d2e`.

- The current Linux ARM64 and x86_64 releases from `a958e9f` ran in read-only Debian 13 QEMU/HVF and QEMU/TCG snapshots with the two-encrypted-slice universal IPA and synthetic model. Both guests reported the expected CPU architecture, decrypted two images and two pages with exit 0, and recorded `exact_mutation_scope: true` at slice offsets 4096 and 16384. Their output IPA SHA-256 matched the macOS ARM64 Rust release: `4c69d7f7d415d4cee5786e8472bb566efa2945b776f819d16f832c4960bfbc0f`. These runs used no account or private captured material and do not verify authenticated Store flows.

- Go uses slash-path cleaning when locating a Mach-O member's adjacent SUPF. Rust previously missed root-level members and members whose ZIP names contained `./`, repeated slashes, or a `..` component. Rust now applies the same lexical directory rule without touching the filesystem. A focused regression test covers these cases and SUPF variant preference. For four synthetic IPAs, the Go reference and rebuilt Rust debug executable now both exit 0, with identical normalized reports and uncompressed output members.
- All seven release targets were rebuilt from `078da69` after the SUPF path fix. The macOS ARM64 release repeated all four Go differential IPAs with matching exits, normalized reports, and uncompressed members. `file` confirmed the intended Mach-O, ELF, and PE formats; the iOS executable retains `ldid` entitlements, an iOS 15.0 minimum, and no Swift dynamic-library import. The Windows ARM64 build script checked PE machine type and no dynamic `libunwind.dll` import. Runtime checks on iOS and Windows and authenticated workflows remain pending. SHA-256: iOS ARM64 `c913755df67b183ab14a360432de4a35679359fed51cf599d938685db677b355`, macOS ARM64 `78528b9672cf31dc4d58cb36f03328a5654142b8c44321ea1ef0745e422997a2`, macOS x86_64 `6ce942f5270857d158a34c743afdd27a50848d770acf281a496bce4602d694fa`, Linux x86_64 `b0e587d1bbd473ca286fe1f177e7acf78ce21099a16bb32fa6e5d5d951ce3229`, Linux ARM64 `48461ceb4a752b8309683c6951def12ce654cceb2bda06f86eea63ee782f7757`, Windows x86_64 `b0ce41d2f5f60d32758119c393203bc08559490d0a78e89cdc4a8089696e1446`, and Windows ARM64 `d3cd6e2c9dce513757207a559a0106d26dfeabc64779828779efb0a44a03f6b1`.

- The FairPlay two-file publisher previously treated every Windows file-identity comparison as unequal, so a failed second publish could leave an already replaced output in place. It now records volume serial and file index through `GetFileInformationByHandle` on Windows, with device/inode identity retained on Unix. Both staged identities are checked before publication, and the forced-replacement regression now fails the report publish after the IPA replacement to exercise rollback. The focused test and all 343 active library and 40 CLI tests pass on macOS; Windows x86_64 all-targets cross-check and Clippy pass. A Windows runtime check remains necessary.
- All seven release targets were rebuilt from `1910f6a` after the Windows publication fix. `file` confirmed their iOS/macOS Mach-O, Linux ELF, and Windows PE formats; the iOS executable retains its `ldid` entitlements, iOS 15.0 minimum, and no Swift dynamic-library import. The Windows ARM64 build script checked its PE machine type and absence of a dynamic `libunwind.dll` import. No Windows runtime or Windows VM is available locally, so the rollback still needs execution on Windows. SHA-256: iOS ARM64 `99137320f6ac5c506698ebd25b12dc5a67dbae9fedfc4d5bfb66c6dcc694d31a`, macOS ARM64 `afa90e7ab64a9e4a1fe907051ce0ff3c4399b5f694f8e2ed0505d9612d247461`, macOS x86_64 `a76ab1cbee3dfb679dd98aa5a4ae3b507e6e31738af9084297595bca1bd3a6ce`, Linux x86_64 `374219a04002a40dbe60eb73cef91a6b40dbecfa4109b58eb5565461ea9584bc`, Linux ARM64 `247d7724a38857ed2c3f0a5fb57d7bcbfa9c2479b7db3d293dc45f776ae0450d`, Windows x86_64 `d15d1e1c47d37be46c2027c64236bb574292afb28ab439745cf8e36489196174`, and Windows ARM64 `3b2eedd3e1351e438519b1c6623a6530ac948170100db5c6ae53d9a6b45a9be7`.

- On 2026-10-27, the current macOS ARM64 release completed non-interactive public `search` calls for iPhone, iPad, Apple TV, Apple Watch, visionOS, and macOS without accessing an account. Apple TV returned results for `YouTube` after the `Apple` search returned an empty successful result. `latest-version-id` returned nonempty numeric IDs for one result on each of the six platforms, including the macOS product-page path. `lookup` by app ID and by bundle identifier returned the same Apple Store app. This is live public-catalog coverage, not an authenticated Go differential or a package-download check; catalog contents may change.
- All seven release targets were rebuilt from `c32f878` after the MCP capability fix. The macOS ARM64 release advertised `logging: {}` and `tools.listChanged: true`, accepted `logging/setLevel` with an empty success result, and listed six tools over stdio; these protocol fields match the Go reference. `file` confirmed the expected Mach-O, ELF, and PE architectures. The iOS executable retains its `ldid` entitlements and iOS 15.0 minimum without Swift dynamic-library imports; the Windows ARM64 build script checked PE machine type and absence of a dynamic `libunwind.dll` import. SHA-256: iOS ARM64 `5361db1794714f0489f576b4c4ac7d84f43d5acbf974564d38ca36e3e3bb26d9`, macOS ARM64 `95aa33a0af728d3c7e466f6165e7dd1b8613070e57dc7cf17b503a17f98ae358`, macOS x86_64 `c80b596e3f1b50f36ad988f6cb5c8f9505c99876c50f2fce5eed5a8c96ef921c`, Linux x86_64 `bb03bd44a7558aab7a6d00e0b5792a08543fa34361c09d063270e635afe2af80`, Linux ARM64 `c22700a6e2cc458179ae4fe9fdfd9b1a6b17a7915fd48a566c30ab6ac5eb0d23`, Windows x86_64 `5fae68c5edf8e57509c8f6e91f8ce07569a0628cbe56a834ee4dbac266bf1ded`, and Windows ARM64 `7e2ea5cba9333260c0decbff5151ed9e03b60962c8430075d94f716f1c4e0bd2`.
- A help-only CLI audit found no omitted Go long flags on the top-level commands. A safe `fairplay-doctor` differential with a missing capture found that Go emits whole-second RFC 3339 `created_at`, whereas Rust emitted fractional seconds. Rust now uses whole-second precision. The focused doctor test passes, and the Go and Rust commands both return a whole-second timestamp with exit code 1 for the missing capture. Error wording still differs because the filesystem error stacks differ.
- All seven release targets were rebuilt from `3428063` after the doctor timestamp fix. `file` confirmed the iOS/macOS Mach-O, Linux ELF, and Windows PE formats. The macOS ARM64 release returned the expected missing-capture diagnostic and whole-second RFC 3339 timestamp. The iOS executable retains `ldid` entitlements, an iOS 15.0 minimum, and no Swift dynamic-library imports; the Windows ARM64 build script checked its PE machine type and absence of a dynamic `libunwind.dll` import. Device, Windows runtime, and authenticated Store flows remain unverified. SHA-256: iOS ARM64 `af1d7e433aabd48f597ac6bd4a5af7e68a8a7fac082348077bcfc9011c31912a`, macOS ARM64 `c533b6baf97d0ac980eee34633d08ee20471a304101ecf20e26ddd3d4b002d45`, macOS x86_64 `0ea8966468ed142448139100b72175a980efb1ff7a3f4b258798089959204c55`, Linux x86_64 `9efa8f0852f5aee34552af016540d0a5f487b5b736041d99f11c4bce1a9601f3`, Linux ARM64 `8eb7bd8d1fcc822f8a77a4e12d2af9d0f82b5102f3abc07c4c5ac867f43d3683`, Windows x86_64 `10413a970f841079e8f81aed091f5ecd5125c2bcae841e41e22aa00e2cb1a40f`, and Windows ARM64 `83e66555e778c63fa8e85b1b29fd2b5e1605beb2e5c0acb39dfd1161577766c5`.
- A 56-case Go/Rust `fairplay-doctor` differential covered SINF atom geometry, malformed data, filename case, ZIP member location, and compression without a difference in the report fields. A separate Unicode filename case exposed a gap: Go's simple lowercase mapping accepts `.SİNF` as `.sinf`, while Rust's ASCII mapping skipped it. The SINF extension filter now follows that Go behavior, and a focused regression plus direct Go/Rust diagnostic comparison pass. Neither test uses an account or private capture.
- All seven release targets were rebuilt from `8addc5d` after the Unicode SINF extension fix. The macOS ARM64 release matched the Go reference on the `.SİNF` IPA case; all 344 active library tests and 40 CLI tests passed. `file` confirmed iOS/macOS Mach-O, Linux ELF, and Windows PE formats. The iOS executable retains `ldid` entitlements, an iOS 15.0 minimum, and no Swift dynamic-library imports; the Windows ARM64 script checked PE machine type and absence of a dynamic `libunwind.dll` import. iOS and Windows runtime and authenticated Store flows remain unverified. SHA-256: iOS ARM64 `4825ef23df9de09ca9a3297761bdd6453488359d93dc2b0cf420e0761837f210`, macOS ARM64 `6c955050a562f3779df275e84239bb4093ef9eae44f0be48a8f80d448e4b82be`, macOS x86_64 `4f34dc3e77534dbdd34e90e54afb52b62cd3c630a773e5bf8325e2b2c46334b0`, Linux x86_64 `319098153e1ee95bd9a8ff9e53121d32243ebf3555872cda9db7400e3b9a59a8`, Linux ARM64 `1ad89cea076d216755cd5bc9c693459f8c4cd8dca3933b42a2a379dd2972dd71`, Windows x86_64 `dc7fc0ed81f60d369a4dbb166a3c0ee1019c2b30eb055e32ce18e485cda89f6a`, and Windows ARM64 `767bee2417840d7504d9abaf867eda38120aa233dd3619bed72b713275664884`.
- FairPlay capture had two additional SINF extension filters that still used ASCII case conversion. IPA scanning now reuses Go's `strings.ToLower`-compatible rule; installed-app SINF selection uses the distinct `strings.EqualFold` rule, which accepts `.ſinf` but rejects `.SİNF`. A focused installed-app regression passes, and the full suite passes 345 active library plus 40 CLI tests. Go's Unicode behavior was checked directly without account or private material.
- All seven release targets were rebuilt from `045c3d0` after the capture SINF selection fix. `file` confirmed iOS/macOS Mach-O, Linux ELF, and Windows PE formats. The iOS executable retains `ldid` entitlements, an iOS 15.0 minimum, and no Swift dynamic-library imports; the Windows ARM64 script checked PE machine type and absence of a dynamic `libunwind.dll` import. Device, Windows runtime, private FairPlay, and authenticated Store flows remain unverified. SHA-256: iOS ARM64 `0c4ead457d1223b212e94c34d18b027624e6308a15d860299519f132c9e769ba`, macOS ARM64 `59478491a55e713329fff974caae440d359f83b96378c134d719b6888ac5642f`, macOS x86_64 `a9f6a9d350d887763a7e694cc3c456a4ac352504e44f704a0e9acbd66847aa38`, Linux x86_64 `d3b357c3b82cd8b486766f5ee5fcdff0aac94593970a72f79bed6723a07a7d36`, Linux ARM64 `36752813cd9181c9054da2daef394e2f13cbb16e9efea134b0ebe158b2de052e`, Windows x86_64 `7b8082f59ba077cec47b38578d66b832d76dc5e8fbc09a19b85a7d48a7a3100b`, and Windows ARM64 `4f3bc9a0677af03ffed4239cc75e4892025c5dd650bc24403382ce1a985ef10e`.
- FairPlay state capture now matches Go's `Stat` followed by `WalkDir` for a symlink at the source-directory root: a valid directory symlink contributes no files, while nested symlinks remain errors. A standalone Go `WalkDir` check established that behavior; the focused Rust regression and all 346 active library plus 40 CLI tests pass. A separate duplicate-ZIP differential exposed an unresolved gap: Go inspects both SINF entries with the same name in archive order, while the current Rust ZIP library collapses them. The latter needs a duplicate-preserving reader before claiming malformed-IPA parity.
- All seven release targets were rebuilt from `efa848e` after the state-directory symlink fix. `file` confirmed iOS/macOS Mach-O, Linux ELF, and Windows PE formats. The iOS executable retains `ldid` entitlements, an iOS 15.0 minimum, and no Swift dynamic-library imports; the Windows ARM64 script checked PE machine type and absence of a dynamic `libunwind.dll` import. Runtime checks on iOS and Windows, private FairPlay, authenticated Store flows, and duplicate-ZIP parity remain outstanding. SHA-256: iOS ARM64 `ed7b7acbba0eb44596d918ab64e310d0a95a30914e505e993ae57ba681ed2d3e`, macOS ARM64 `d26b25cbe4357f947e7423d8bba35210692adf9ed7269f674af0efa73952e2f7`, macOS x86_64 `7d7796785064f982efd90feeccbb5d82e5c3ec200ada1ea256fe7becc719d3ad`, Linux x86_64 `25ad0f7dd47b1797b6be28db4260249f892918edb4dc3fe32d4d325a17470084`, Linux ARM64 `1471239895f59a084e40705b3043f3cc0fd1a67568a209b2b88ea7c55a51f867`, Windows x86_64 `16a0c7463f6037956929d20e01ff1f33beeb0ecd01a818fe2e203e0c470c1799`, and Windows ARM64 `f4d28268b54eeea92c52c5b8c6c3fde44b6a4ef7024cbc873bdd58bf2ffc0e38`.
- FairPlay doctor and collection now use a duplicate-preserving ZIP reader only when the central directory contains repeated names. Go examines every SINF in archive order and its capture member lookup chooses the first exact name; Rust now does the same. Two focused regressions and 16 Go/Rust CLI differentials cover stored and deflated duplicates, valid and malformed SINF entries, and unrelated duplicate names; no report-field or exit-code differences remained. All 348 active library and 40 CLI tests and Clippy passed. FairPlay decryption already rejects duplicate IPA members in both implementations. This evidence does not cover every ZIP64 or non-UTF-8 duplicate-name variant.
- macOS ARM64 and x86_64 release binaries were built from `44c596a`. Both returned version 0.1.0 and completed a live Apple/iPhone/US public search returning the Apple Store app; the x86_64 binary ran under Rosetta. `file` confirmed the Mach-O architectures, and `otool -L` showed no Swift dynamic-library dependency in either binary. The ARM64 release also processed an IPA with two valid same-name SINF members in `fairplay-doctor`. SHA-256: ARM64 `1a9cdd7593cf944efa93a4c11f09c051a3f4c155ad7c3a4522f23f808e0bfd30`; x86_64 `99ace9d1fbffc37b4b75f6ae6b9c8287fb4cfc795f6aee3817b02d2ec9bed02d`. These checks do not prove authenticated Store or private FairPlay behavior.
- `scripts/build-macos.sh` combined the same two binaries into an ad-hoc-signed universal executable. `file`, `lipo`, and `codesign --verify` accepted the output; both native ARM64 and Rosetta x86_64 slices returned version 0.1.0 and successfully searched the live US macOS catalog for Apple apps. The ARM64 slice also resolved the latest public Keynote macOS version ID. `otool -L` found no Swift dynamic library in either slice. SHA-256 for this local universal build: `796eae8d5da5400b245e45e1184c7e5f26e6b6e4e917292b3afe60ba2fba937d`.
- FairPlay IPA doctor and collection now use central-directory filename bytes, matching Go when a ZIP filename contains invalid UTF-8 or an Info-ZIP UnicodePath replacement. The duplicate-member reader also selects the original filename bytes. Four focused regressions and Go/Rust CLI differentials for single and duplicate non-UTF-8 and UnicodePath members passed. All 352 active library and 40 CLI tests plus Clippy passed. The macOS universal executable was rebuilt from `10cdc62`; its ARM64 and Rosetta x86_64 slices completed a live US macOS catalog search, `codesign --verify` passed, and release-mode doctor matched Go on both filename cases. Its SHA-256 is `a9f10be8dc457f2a5f3c961d95361a51c032894a26642b7b91c5a9a3e1b54985`.
- IPA repacking now copies and compares the original central-directory filenames, so an Info-ZIP UnicodePath alias cannot prevent SINF replacement or make an unchanged member fail validation. A focused test checks both copying and replacing such a member. All 353 active library and 40 CLI tests plus Clippy passed. The macOS universal executable was rebuilt from `0f70b01`; both architecture slices completed a live US macOS search, and the ad-hoc signature verified. SHA-256: `96094a0a95bb17bcecc991087f29e4b7e681d7535694b78839d78644722b8117`.
- IPA platform validation, SINF injection path selection, and HTTP range version-metadata reads now use original ZIP central-directory filenames. Three focused UnicodePath alias regressions cover those paths; all 356 active library and 40 CLI tests plus Clippy passed. The macOS universal executable was rebuilt from `e19f503`, passed signature verification, and both ARM64 and x86_64 slices completed a live US macOS search. SHA-256: `d0056c6cc208dc531b093208a45ceca5eb4e243a9d609d11a5d2f1770bacc622`.
- FairPlay IPA decryption now resolves SINF, SUPF, and Mach-O members by original ZIP filenames, including archives with Info-ZIP UnicodePath aliases. Its raw-directory handle is opened independently because cloned macOS file handles share an offset with the active ZIP reader; the focused encrypted-IPA regression caught that interaction and now decrypts successfully. All 357 active library and 40 CLI tests plus Clippy passed. The macOS universal executable was rebuilt from `a5baae0`; both slices completed a live US macOS search and the signature verified. SHA-256: `facc7d8988c7015238f82d5f004ec0be8eb28fb00e1878c6565e7d262e674b17`.
- The Store Swift-task context save now uses Unicorn's ARM64 X29 register ID (`1`). The former `X0 + 29` expression selected the 128-bit V0 register (`228`) and wrote beyond a 64-bit destination, causing reproducible x86_64/Rosetta crashes in synthetic purchase and authentication flows. A hook regression reads X29 and X19–X28. The repaired x86_64 binary passed all four active pinned-Apple-code tests and its full library suite (357 passed, 43 opt-in tests skipped). Native ARM64 passed 357 library and 40 CLI tests; formatting and Clippy passed. These synthetic flows do not establish real-account purchase or download behavior.
- `scripts/build-macos.sh` rebuilt the signed universal executable from `cf776ab`. `file`, `lipo`, and `codesign --verify` confirmed both slices and the ad-hoc signature; both ARM64 and Rosetta x86_64 returned version 0.1.0 and found the same public US macOS Keynote listing. `otool -L` found no Swift dynamic-library import in either slice. SHA-256: `fe8bdc20b3b3b59e9697f35f44124eceab677958ff8c350081bda23bb0691689`.
- Unicorn's 64-bit register read and write methods now reject the 128-bit V0–V31 range before calling C. This turns an accidental vector-register ID into a recoverable error instead of an out-of-bounds write. The focused width guard and hook tests pass; native ARM64 passed 358 active library and 40 CLI tests, with 43 opt-in tests skipped. Formatting and Clippy passed.
- The guard also passed all 358 active x86_64/Rosetta library tests, both opt-in Store image/cache tests, and the synthetic pinned-Apple-code flows. A universal macOS release built from `9af90db` passed ad-hoc signature verification; both slices returned the same live US macOS Keynote search result, and neither imports a Swift dynamic library. SHA-256: `a30c91af1f77ef84f1bf7b8ce5188648044fe99d122399ac3a94ce0f6bcdc0c7`.
- Both macOS architectures passed the opt-in cached StoreAgent global initialization and KBSync tests; Rosetta also passed all five opt-in SAP guest tests and the Store guest SAP certificate test. Synthetic IPA diagnostics matched the Go reference after normalizing the creation timestamp for ZIP64 local headers, a 65,536-entry ZIP64 central directory, and ZIP64 with duplicate SINF names; exits and diagnostic fields matched. Mac package version metadata now rejects a zero or negative Payload Unix timestamp, matching the Go XAR reader's `Mtime <= 0` check. The focused regression, 358 active library tests, 40 CLI tests, formatting, and Clippy passed. These checks do not validate a real account or encrypted App Store package.
- The macOS universal release built from `6ca83e4` passed signature verification and public US macOS search in both ARM64 and Rosetta x86_64 slices. SHA-256: `0b5f7a66c7bca3496810c580e5af1d21a977f324c9a66ca5aebbe3f97e11e209`.
- On the current macOS 27.0.1 host, the real local `fairplayd` image parsed and loaded into Unicorn in opt-in tests on both ARM64 and Rosetta x86_64. The signed universal binary also completed live MCP stdio initialization, listed all six tools, and returned a successful unauthenticated `search_apps` result on both slices with `--non-interactive`. This verifies the local image loader and public MCP path, not private enrollment or authenticated tools. The Go reference search was not used as a result differential because its command first reads the existing Keychain account and awaited local authorization; Rust's public search path does not need that read.
- Purchase-history timezone headers now follow Go's local-time initialization for an empty `TZ`, a leading colon, a valid zoneinfo file, `/etc/localtime`, and an invalid zone name. An invalid POSIX-only value such as `PST8` also falls back to UTC with a zero offset instead of mixing a UTC label with libc's local offset. The cases were compared with the local Go runtime and covered by a focused Rust regression. This is request-shape parity, not a live authenticated history check.
- The signed macOS universal release built from `2344a3c` passed `codesign --verify` and live public US macOS search on native ARM64 and Rosetta x86_64; both slices returned the same Keynote listing. `lipo` confirmed both slices and `otool -L` showed no Swift dynamic-library import. The full active suite passed 359 library and 40 CLI tests, with 43 opt-in tests skipped; formatting and Clippy passed. SHA-256: `2eb60395ef2eec917327c34187746d659bc89799b078690685f9c8d455886e3d`.
- A live unauthenticated macOS Keynote version lookup returned external version ID `891941747`. Sixty-four deterministic, randomly generated IPA/SINF cases produced the same FairPlay doctor exit status, errors, checks, and next actions in the Go reference and Rust; this covers malformed local diagnostics, not real encrypted downloads. A separate Go probe showed that `TZ` pointing at a truncated `TZif` file falls back to UTC. Rust now validates the TZif structure before using a custom zone-file name, with a regression for truncated and malformed zone records.
- The signed macOS universal release rebuilt from `2f67d63` passed signature verification, and `lipo` confirmed ARM64 and x86_64 slices. Both slices resolved Keynote's current US macOS external version ID as `891941747`; `otool -L` showed no Swift dynamic-library import. The current source passed 359 active library and 40 CLI tests, with 43 opt-in tests skipped, plus Clippy and formatting. SHA-256: `335694752e6d35ea7330b0620d6a248764bb33f2df79695055e45e1e8151e7d9`.
- New Unix package-download staging files now use the Go reference's `0644` create mode, subject to umask; an existing partial file keeps its mode when a full response restarts the download. A local HTTP regression passed under `umask 000`, proving the new file is `0644` even when the shell would otherwise allow group and other write access. The full active suite passed 360 library and 40 CLI tests, with 43 opt-in tests skipped, plus Clippy and formatting.
- The signed macOS universal release built from `0e60dac` passed `codesign --verify` and public US macOS search on ARM64 and Rosetta x86_64; both slices returned the same Keynote listing. SHA-256: `380e09e1b0b6a6714e7f87ebbdae28404ff5e9fbf9134ae1c903dac549c7dc5c`.
- The Go persistent cookie jar sends unexpired cookies with an empty value as `name=`. Rust's header builder had dropped them, which could change authenticated Store requests. A standalone Go jar probe confirmed the behavior; Rust now sends the empty value, persists it, and still excludes it after expiry. The focused regression, 361 active library tests, 40 CLI tests, formatting, and Clippy passed; 43 opt-in tests remain skipped by the default run.
- The signed macOS universal release built from `0e480a0` passed `codesign --verify`, contained ARM64 and x86_64 slices, and returned the same public US macOS Keynote search result natively and under Rosetta. SHA-256: `46628ed8ecc899c60ed09f2429ac146e0b049a274f2633e805190556da03e97d`.
- Go's persistent jar strips Set-Cookie quotes before saving values and quotes outgoing values containing spaces or commas. A standalone Go probe confirmed `simple=abc`, `spaced="a b"`, `comma="a,b"`, and an unquoted spaced value. Rust now produces the same header after parsing and after reopening the jar, rejects invalid cookie-name punctuation like Go, and migrates the prior Rust jar's raw quoted values when read. The focused regression, 362 active library tests, 40 CLI tests, formatting, and Clippy passed; 43 opt-in tests remained skipped.
- The signed macOS universal release built from `d69a5dd` passed `codesign --verify`, contained ARM64 and x86_64 slices, and completed the same live public US macOS Keynote search on both architectures. SHA-256: `38fcbf061053c08055524ee83ffadc172024834b8306cc5a0fe698af9668d526`.
- The account-free pinned StoreAgent runtime initialization test passed on native macOS ARM64 and under Rosetta x86_64. On ARM64, the pinned restore-image tests decrypted and mounted the AEA/APFS image, found CommerceKit and CoreFP, exposed the SystemOS dyld shared cache and its AppleMediaServices members, then exported AppleMediaServices as 14,813,888 bytes with the expected SHA-256 `95f4558aa2c0ccd9f96ed479e336b630b46bf4b4e0baabc1c1ac8c7d55e21ab4`. These opt-in checks use public or cached assets; they do not validate an authenticated Store transaction or private FairPlay decryption.
- Go's persistent cookie jar uses the public suffix list: a response from `shop.example.co.uk` ignores `Domain=co.uk`, while a response from `co.uk` treats that same Domain attribute as host-only. Standalone Go probes confirmed both cases. Rust now uses the same public-suffix scope for jar keys and Set-Cookie validation. The focused test passed on macOS ARM64 and Rosetta x86_64; 363 active library tests, 40 CLI tests, formatting, and Clippy passed. The signed universal release built from `1f3c431` passed signature verification, contained both architectures, and returned identical live US macOS Keynote search results on both. SHA-256: `28bc76876cf05655900142250784eaef7192cd19a1656eaa4216fa650b85cff2`.
- Public catalog requests now require HTTP 200 like the Go search, lookup, and platform-version flows; a 201 response is an error, while 404 still reaches the existing iOS catalog fallback. A local HTTP regression passed on macOS ARM64 and Rosetta x86_64. The full active suite passed 364 library and 40 CLI tests, plus formatting and Clippy. The signed macOS universal release built from `8a13d93` passed signature verification and returned identical live US macOS Keynote search results on both architectures. SHA-256: `2df09064c238c01f5fe0a083380263cc4c4bbeb8e7990fd94de66ca552dd8d9e`.
- Go's catalog JSON decoder keeps zero values when nullable response fields are `null`; Rust previously rejected the whole search response. A standalone Go probe confirmed null count, results, app ID, name, price, platforms, and supported devices. Rust now decodes those nulls as the corresponding zero values while retaining type errors for incompatible non-null fields. The focused regression passed on macOS ARM64 and Rosetta x86_64; 365 active library and 40 CLI tests, formatting, and Clippy passed. The signed universal release built from `fe2dbf7` returned identical live US macOS Keynote results on both architectures. SHA-256: `63246345eeba658b5059e2cf50b21173e3506009ea3a1f1cf408add362414a7c`.
- IPA platform validation no longer rejects an otherwise valid `Payload/*.app/Info.plist` above 4 MiB; the Go validator reads the full member. A standalone Go plist probe accepted a 4,194,606-byte plist, and the Rust ZIP regression accepted an IPA carrying the same scale of metadata on macOS ARM64 and Rosetta x86_64. The full active suite passed 366 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `175c8d0` returned identical live US macOS Keynote results on both architectures. SHA-256: `df076437b3462101270936137ba269a93596e6eb19350eccf8916eed88129d4b`.
- SINF injection had a second 4 MiB cap on IPA `Info.plist` and `SC_Info/Manifest.plist`; the Go replication path reads both in full. Rust now accepts either larger plist while preserving SINF path selection and ZIP publication. The focused regression passed on macOS ARM64 and Rosetta x86_64, and 367 active library tests, 40 CLI tests, formatting, and Clippy passed. The signed universal release built from `416aa9d` returned identical live US macOS Keynote results on both architectures. SHA-256: `8601f499dcabc37c22aef87713392299e4dff563a692c4d014b00320d4453e9f`.
- Mac package version metadata had 4 MiB limits on preflight `Distribution` and decrypted `PackageInfo`, while the Go paths read both XML files in full. Rust now does the same; checksum verification and version selection remain in place. Local XAR fixtures above 4 MiB passed both metadata paths on macOS ARM64 and Rosetta x86_64. The full active suite passed 369 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `d4c4623` returned identical live US macOS Keynote results on both architectures. SHA-256: `c59f31bc8ee668d62aa1a0f16bb1c5c452e8c91bf202fae0b748f2f4b23d904a`.
- XAR processing no longer rejects a valid preflight TOC above 16 MiB or decrypted Mac package TOC above 64 MiB. The local `apple-xar` patch grows its TOC buffer from actual decompressed bytes instead of reserving the header's claimed size, so a false `u64::MAX` hint does not trigger a huge allocation. Checked XAR fixtures with 17 MiB and 65 MiB TOCs passed on macOS ARM64 and Rosetta x86_64; the inflated-size-hint regression passed on ARM64. The full active suite passed 372 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `4f7bfc5` returned identical live US macOS Keynote results on both architectures; `otool -L` showed no Swift dynamic library. SHA-256: `a15e3cfd9da72ff0cbd74c16217d40039f22899876bec5aa7128e6df3f2ee7d5`.
- Mac preflight version metadata now uses the same resumable package downloader as the Go path, including `Range: bytes=0-`, validated 206 responses, Store session cookies, and temporary-file staging. A range-only local XAR server returned the expected version for both direct and Store-transport reads on macOS ARM64 and Rosetta x86_64. The full active suite passed 373 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `4b810a0` returned identical live US macOS Keynote results on both architectures. SHA-256: `d4157714b0db897ba4e9ee6a6c481f43c84c822be711c28b9e41f02a4dfb3ad5`.
- Go's XAR parser ignores extra XML fields in the TOC, file, and data records; the vendored Rust parser previously rejected them. A 346-byte synthetic checksummed XAR was accepted by Go, failed the Rust validator before the change, and passed afterward on macOS ARM64 and Rosetta x86_64. Unknown extension fields are now ignored while the existing XAR and payload checksum checks continue. The full active suite passed 374 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `31b56c9` returned identical live US macOS Keynote results on both architectures. SHA-256: `9515acdff0d9caf15bf6d3d14893cd818c7b9f2c620a9659337ee4b74a7ee7ef`.
- The checked XAR fixture now also contains `symlink` and `fifo` entries, which the Go reader skips while validating its regular payload. Rust previously rejected `symlink` during TOC parsing. The vendored parser now recognizes both `symlink` and legacy `link` names and tolerates other file types for package inspection; unpacking still reports unsupported special types. The 386-byte fixture failed before the change and passed afterward on macOS ARM64 and Rosetta x86_64. The full active suite passed 374 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `208cf12` passed signature verification, contains ARM64 and x86_64 slices, has no Swift dynamic-library import, and returned identical live US macOS Keynote results on both architectures. SHA-256: `75ac41027a56d8b27ddb9894b2fd6f1d3129291418d7f823d4b8848bb5c12d76`.
- Go excludes directories and special XAR entries from its package file count; Rust's flattened archive list included them, so a package with no regular payload passed validation. A 274-byte synthetic XAR containing a directory, symlink, and FIFO produced `files=0` in Go and passed the old Rust validator. Rust now requires at least one regular file. The regression passed on macOS ARM64 and Rosetta x86_64; the full active suite passed 375 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `8c75842` passed signature verification, contained both slices, and returned identical live US macOS Keynote results on both. SHA-256: `3c84ed367afe6ab8fc24a11a6bcc5fff371093a99ae56ff30b8c0eaa9df5ba5e`.
- Mac version metadata now takes its build timestamp only from a regular `Payload` file. The Go XAR reader exposed only `App.pkg/PackageInfo` in a 448-byte synthetic archive whose `Payload` was a timestamped directory; the old Rust reader accepted that directory as a timestamp source. The regression failed before the fix and passed afterward on macOS ARM64 and Rosetta x86_64. The full active suite passed 376 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `335973b` passed signature verification, contained both slices, and returned identical live US macOS Keynote results on both. SHA-256: `39d312d1a4e6e45c8eb2fc86c8c560686dc09d0aae5131b4b43a52c8190f6c46`.
- Mac preflight `Distribution` lookup now filters out directory and special entries, as Go's XAR file list does. A synthetic XAR containing one regular `Distribution` plus a same-name directory passed the focused regression on macOS ARM64 and Rosetta x86_64; the previous Rust selection treated it as a duplicate. The full active suite passed 377 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `9d4e9c3` passed signature verification, contained both slices, and returned identical live US macOS Keynote results on both. SHA-256: `00b244f6d0dcc2c04e510f6a971bf23017430ba5eeacf87f048d8003f9e8c3ad`.
- At source `e2423f1`, the opt-in pinned StoreAgent tests initialized its guest global context and generated KBSync on native macOS ARM64 (release build) and Rosetta x86_64 (debug build). Both used cached Apple framework assets and no account or Keychain data. They do not validate account authentication, real `dpInfo`, or encrypted PKG decryption.
- Go's XAR reader requires a 28-byte header. A checksummed sample with one extra header byte returned `xar: bad header size` in Go but passed the old Rust Mac package and preflight parsers. Both Rust paths now require exactly 28 bytes; focused regressions passed on macOS ARM64 and Rosetta x86_64. The full active suite passed 379 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `451c38d` passed signature verification, contained both architectures, and returned identical public US macOS Keynote results in `--non-interactive` mode. SHA-256: `f2aff0fafb3c8b561609cac38f2966e88aa05ac6ab3e3ee3829aadfd3033ffa1`.
- Go rejects an XAR whose header checksum algorithm and TOC checksum style disagree. A 387-byte synthetic package with a SHA1 header, MD5 TOC declaration, and a correct SHA1 digest returned `xar: header and toc checksum type mismatch` in Go but passed the old Rust validator. The vendored XAR verifier now rejects that mismatch; the regression passed on macOS ARM64 and Rosetta x86_64. The full active suite passed 380 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `9cfe9fc` passed signature verification, contained both architectures, and returned identical public US macOS Keynote results. SHA-256: `161db95edb030b603b692b2cbd385e7634e1e9a695eac34bb03e98b0c92e3b22`.
- Go validates both archived and extracted checksum metadata while reading each regular XAR file record. A 384-byte synthetic package with a valid archived payload checksum and an invalid extracted checksum (`gg`) failed Go parsing but passed the old Rust package validator. The vendored parser now checks both checksum fields for a supported non-`none` type and valid hexadecimal data, and rejects missing data on regular file records. The regression passed on macOS ARM64 and Rosetta x86_64; the full active suite passed 381 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `8150e2e` passed signature verification, contained both architectures, and returned identical public US macOS Keynote results. SHA-256: `92569a482f7492a46c629176b07253b36dff6925cd6ef6277a1e1a32a6dda910`.
- Go rejects XAR version 2 with `xar: bad version`; both old Rust Mac package and preflight paths accepted a version-2 header around otherwise valid data. The vendored reader now validates magic, version 1, and the exact 28-byte header before decoding the TOC. Focused version regressions passed on macOS ARM64 and Rosetta x86_64; the full active suite passed 383 library and 40 CLI tests, plus formatting and Clippy. The signed universal release built from `f5f86b0` passed signature verification, contained both architectures, and returned identical public US macOS Keynote results. SHA-256: `87ca25177e869173e13880f8daceae3889bbd5ea55e9711de1c7dada99311004`.
- The same signed macOS universal release completed account-free public `lookup` for Keynote ID `361285480` and `latest-version-id` (`891941747`) on both ARM64 and Rosetta x86_64. Both slices also initialized MCP stdio using protocol `2025-03-26`, listed all six tools, and returned one `com.apple.Keynote` result from live public `search_apps` with `--non-interactive`. `otool -L` listed no Swift dynamic library in either slice. These checks do not exercise authenticated MCP tools or Store transactions.
- At source `3dc73e9`, the present macOS 27.0.1 universal `fairplayd` file (37,689,264 bytes; SHA-256 `28b4c7b2a5a0409c5020da55fc3984713a8e2b0eec8557076c8717f7166d003e`) parsed and loaded into Unicorn on native ARM64 (release tests) and Rosetta x86_64 (debug tests). The public synthetic 26B118 evaluator matched all Go vectors on both slices; all five 26B118 tests passed under Rosetta. The file hash identifies the fat container, while profile lookup hashes its arm64e slice.
- An independent `lipo -thin arm64e` check found that the current `fairplayd` slice is 17,389,744 bytes with SHA-256 `1e58d37e9602dd0ca5e24b14762063b6c310248b4d3a94272771d815e4ea1784`, matching the checked 26A428 profile. The signed universal Rust release's account-free `--non-interactive --format json fairplay-doctor` confirmed `product_version=27.0.1`, OS `build_version=26A434`, `fairplay_support.profile=macos26a428`, `status=supported`, and `supported_fairplayd=true`. It reported `state_accessible=false`, `state_files=0`, `hardware_iomac_present=true`, and `ready=false` under the current unprivileged process. The supported profile is selected by the slice hash; the OS version alone does not determine it. Private enrollment and real-account IPA decryption remain unverified.
- The current host's account-free `fairplay-doctor` JSON from the Go reference and signed Rust universal release was identical after omitting only `created_at`. Both reported the supported 26A428 slice and inaccessible private state. This checks the complete host doctor report fields and suggested actions without accessing account storage.
- A synthetic Mac XAR with zlib-compressed `PackageInfo` and a truncated stream trailer exposed a decoder gap: Rust previously returned version metadata, while the Go XAR reader returned `unexpected EOF`. The vendored Rust reader now streams compressed entries through read decoders until EOF, so the malformed archive is rejected. A valid compressed `PackageInfo` still yields version `4.2` and the expected payload timestamp. The full Rust test suite, Clippy, and Mac package/preflight tests on Rosetta x86_64 passed. The signed macOS universal release built from `5aa2ce8` passed signature and architecture checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on ARM64 and x86_64. SHA-256: `9ef00f7236c79e68e2687915a23b0433bda9fa36b692199bfbd3e412ecb2c38a`.
- A synthetic XAR file entry with offset `u64::MAX` made the old Rust heap reader panic on `heap_start + offset`; the Go reader rejected the value during integer parsing. Rust now checks the addition and returns a parse error. The regression passed on native ARM64 and Rosetta x86_64, all 20 Mac package tests passed under Rosetta, and Clippy passed. The signed macOS universal release built from `9658a8c` passed signature and architecture checks and returned the same public US macOS Keynote result on both slices. SHA-256: `2f2f165e4ea219718a0ffa600692f85be99f26fb824c0fe0b4f7a3665cb9b74a`.
- The Go IPA version reader copies the complete `Info.plist`, but Rust still rejected values above 4 MiB. A synthetic IPA with a valid 4 MiB-plus XML plist failed before the change and now returns version `2.3.4` and the selected release date through the HTTP range reader. The seven IPA metadata tests, the x86_64 focused regression, all 387 active library and 40 CLI tests, formatting, and Clippy passed. The signed macOS universal release built from `5b301ae` passed architecture and signature checks and returned the same public US macOS Keynote result on ARM64 and x86_64. SHA-256: `e4dd868e0f064a671597d76cbf4ba6ced5a7ce84c0ef739aaeb3ae9d30739b93`.
- Go formats an IPA plist's `CFBundleShortVersionString` with `%v`, accepting Boolean, data, array, dictionary, date, UID, and real values as text. Rust formerly rejected the non-scalar cases and printed a large real value such as `1000000` instead of `1e+06`; download response filenames had the same non-scalar gap. Rust now uses one Go-style formatter in both paths. A standalone Go plist probe established the expected Boolean, byte slice, array, map, date, and scientific float representations; a synthetic IPA range-read test checks each form. Both focused tests passed under Rosetta x86_64, all 388 active library and 40 CLI tests passed, and Clippy passed. The signed macOS universal release built from `de1e442` passed architecture and signature checks and returned the same public US macOS Keynote result on both slices. SHA-256: `4ee504b30740abd245ca15f9c703f6bec0c718b29391e3e9da40c4e846ff7c22`.
- Go's `archive/zip` normalizes malformed DOS timestamps, including all-zero date/time, while the Rust ZIP crate drops invalid dates. An IPA without an explicit `releaseDate` therefore failed in Rust despite Go returning `1979-11-30T00:00:00Z`. Rust now reads the raw central-directory DOS fields and applies Go-compatible date normalization after honoring extended timestamps. A direct Go time probe confirmed zero and overflow cases; an HTTP-range IPA fixture verifies the zero-date path. The focused regression passed on ARM64 and Rosetta x86_64, all 389 active library and 40 CLI tests passed, and Clippy passed. The signed macOS universal release built from `b1d8195` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `08f5c1fcbe16c269e93115533d51d7a4c00e45e4e38d144228583b475442dd0f`.
- StoreAgent's Swift continuation poll previously stopped with an unsupported-work error if its pending queue held HTTP, data delivery, or HTTP completion work. It now dispatches those operations through the existing transport helpers and routes the guest callback back to the waiting continuation. A synthetic pinned-Apple-code test exercises all three pending-work kinds; its continuation intentionally has no final resumer, so the expected terminal diagnostic is `Swift continuation has no runnable completion` after the queued callbacks run. This verifies scheduling, not an authenticated Store transaction. The full active library suite passed on native ARM64 and Rosetta x86_64 (390 passed, 43 opt-in tests skipped on each), 40 CLI tests and Clippy passed. The signed macOS universal release built from `1707d49` passed architecture and signature checks, listed no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `5bbe53933cb166039b3178d7e02f9180581f4533b57d80cbd3fe1651e7a1b237`.
- Go's release-date parser accepts case-insensitive English weekday and month names and repeated spaces in its `Monday, January 2, 2006` layout. Rust previously rejected these forms, so IPA version metadata could fail even with a valid `releaseDate`. Rust now normalizes only recognized English names and the layout's spaces before date parsing; an HTTP-range IPA fixture and direct date cases cover the accepted and rejected forms. A standalone Go probe also confirmed that a mismatched weekday is ignored and that RFC3339 fractional seconds and large numeric offsets already worked in Rust. The focused regression passed on ARM64 and Rosetta x86_64, all 391 active library and 40 CLI tests passed, and Clippy passed. The signed macOS universal release built from `6e01be6` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `80ea07ec5c4adcd15385f128c21bb48a1bb66fbfdda1071469cdb4dc840b9436`.
- A bounded static scan of the checked Store profile (`assets/store/metadata.zst` and `pages.zst`) found two direct ARM64 branches to the mapped `swift_continuation_init` import, at `0x1a36bf1f0` and `0x1a36ea7c0`. The instruction immediately before each is `0x52800021` (`mov w1, #1`), so neither direct call requests the preawaited flag (`4`). The complete pinned `AppleMediaServices` image also contains direct calls to its import, but the mapped profile scan is the relevant reachability evidence for the current guest. This does not rule out indirect calls, unmapped code, or account-specific paths; the preawaited runtime guard remains until an actual path or stronger analysis justifies implementing immediate suspension. The attempted REA native session could not open because a pre-existing Hopper cleanup was incomplete, so these observations come from local profile bytes and `otool`, not REA Evidence.
- At source `4228898`, four opt-in, account-free login prerequisites passed on both native ARM64 and Rosetta x86_64: fetch the current Apple URL bag, complete live SAP setup and sign a test message with the pinned guest, fetch the public SAP certificate through the Store guest, and generate a nonempty StoreAgent KBSync blob for a synthetic hardware ID. These checks contact public Apple endpoints or use cached pinned images; they do not exercise Apple ID credentials, 2FA, purchase, download, or private FairPlay state. No Keychain item was read or written by these tests.
- Go formats every `list-versions` plist identifier with `%v`, including binary data, arrays, dictionaries, dates, and scientific real values. Rust previously rejected non-scalar identifiers and formatted a large real differently. Source `7029524` uses the existing Go-style plist formatter for the version list and redownload identity checks. A full Store-response fixture covers the non-scalar values; the focused test passed on native ARM64 and Rosetta x86_64, all 392 active library and 40 CLI tests passed, and Clippy passed. The signed macOS universal release built from `7029524` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `a203e1806848e59573400cd52fc7cb1a70c63ab4bac3dd5cb87750a853838227`.
- On 2026-10-27, the signed universal release from `7029524` also resolved Keynote (`361285480`, `com.apple.Keynote`) through the public US Mac product page with `latest-version-id --platform macos --country US --non-interactive --format json`. Native ARM64 and Rosetta x86_64 both returned external version ID `891941747`. This validates public Mac offer selection on both slices without account or Keychain access; it does not validate the authenticated Store version-history or package-metadata paths.
- Go's IPA HTTP range reader accepts a case-insensitive `Content-Range` unit while Rust required the lowercase literal `bytes`. Source `0cecfa2` accepts case variants and keeps exact range, total-size, and body-length validation. The focused test passed on ARM64 and Rosetta x86_64, all 393 active library and 40 CLI tests passed, and Clippy passed. The signed macOS universal release built from `0cecfa2` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `431195cbe072660a27ecb2d7142af0997dc9ac7a25b8e3f6917fa00d00fd3196`.
- Source `0049370` adds CLI retry regressions for a token-expired download followed by a license-required response, ensuring the subsequent purchase uses the refreshed account, and for refusing automatic purchase when `--purchase` was not supplied. These mirror the Go command's recovery order. All eight download CLI tests passed on native ARM64 and Rosetta x86_64; all 42 CLI tests and Clippy passed on ARM64. They verify retry state transitions with synthetic backends, not a real account transaction.
- Go's `OwnedApps` library input defaults page 0 to page 1 and limit 0 to 10, while its CLI rejects explicitly supplied zero flags. Rust's library previously rejected the zero inputs too. Source `953e3db` aligns the library default behavior and retains the CLI validation; a synthetic signed purchase-history transaction and pagination fixture cover it. Both focused tests passed on ARM64 and Rosetta x86_64, all 394 active library and 42 CLI tests passed, and Clippy passed. The signed macOS universal release built from `953e3db` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US macOS Keynote result on both slices. SHA-256: `a498d9c3b8c7e54dcd7314a63ad1c0c08ebb13f925b47f9937d692aa45f4c5b8`.
- Full package downloads now accept case-insensitive `Content-Range` units for resumed (206) and already-complete (416) responses, consistent with the IPA metadata range reader. Source `f597a55` keeps strict offset, length, and total-size checks; the local HTTP download tests passed on native ARM64 and Rosetta x86_64. The full active suite passed 395 library and 42 CLI tests, formatting and Clippy passed. The signed universal macOS release built from `f597a55` passed architecture and signature checks, listed no Swift dynamic library, and returned identical live US Mac Keynote search results on both slices. SHA-256: `beb21310ff3eefc6f05438374f8eac5adddabcca55ecc260193d0cc4bb89960a`.
- Go's Store library permits `GetVersionMetadata` without a version ID. Rust previously rejected it before making a request. Source `e5a09ed` now resolves the latest Mac offer before the Store request, accepts an unpinned iPhone response, and leaves tvOS/watchOS/visionOS redownloads unpinned when no version was selected. Synthetic Store request tests cover those paths; the CLI and MCP metadata tools still require an explicit version ID, matching Go. Native ARM64 and Rosetta x86_64 each passed 398 active library and 42 CLI tests, plus formatting and Clippy. The signed universal macOS release built from `e5a09ed` passed architecture and signature checks, listed no Swift dynamic library, and returned identical public US Mac Keynote search results on both slices. SHA-256: `53d66c07037ca37a7c80f2d743806ecd7dbd6707fa514a9415b24b84fb741331`. Authenticated metadata remains unverified.
- The Mac package decryption path now preserves both diagnostics when `StoreAgent` decryption and decrypter close fail together, matching Go's joined-error behavior. Source `f5ec706` passed 398 active library and 42 CLI tests on native ARM64 and Rosetta x86_64, plus formatting and Clippy. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned identical public US Mac Keynote search results on both slices. SHA-256: `e858edde130955ee8ba3e703a48c35b44465cd47b5c4596d8186d97eecfa7548`. Real package decryption still needs controlled-account validation.
- Source `1064768` also closes the StoreAgent decrypter if opening the encrypted file, creating its output stage, or syncing decrypted data fails. Go closes the decrypter on these paths. Native ARM64 and Rosetta x86_64 each passed 398 active library and 42 CLI tests; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `d1e1de56acf32f7647d53d9dbc38bce8738100cd1ce5d0ecd897e07111f2241b`. Actual StoreAgent decrypt/close behavior still needs a controlled package test.
- Local HTTP integration checks now exercise interrupted package transfers across the complete download path. A short macOS response preserves an existing destination and removes both staging files without invoking decryption; a short IPA response retains its partial bytes, and the next request resumes from their exact offset to complete the package. Native ARM64 and Rosetta x86_64 each passed 400 active library and 42 CLI tests; formatting and Clippy passed. These checks cover transfer recovery, not cancellation of a blocked request or authenticated Store transport.
- Go routes a macOS Store offer delivered as an IPA through the mobile patcher but validates it against the requested macOS platform, which does not require `CFBundleSupportedPlatforms` to contain `iPhoneOS`. Rust previously validated it as an iPhone download and rejected an IPA declaring only `MacOSX`. Source `99916b8` now preserves the macOS platform for both ordinary download and the IPA capture path. The existing end-to-end Mac IPA fixture failed before the change and passed afterward with a `MacOSX` declaration. Native ARM64 and Rosetta x86_64 each passed 400 active library and 42 CLI tests; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `f1453b9f0d838554927493a9ad0f975248d662006a5116099893f1d7672d1320`. Authenticated universal-app download remains unverified.
- A follow-up synthetic `ent/download` transaction exercises the macOS IPA capture entrypoint end to end: the Store response carries a paired KBSync/keybag and mobile SINF, the IPA declares only `MacOSX`, and the downloaded output contains the patched SINF. Native ARM64 and Rosetta x86_64 each passed 401 active library and 42 CLI tests, plus formatting and Clippy. This validates the branch selection and capture plumbing without a real Apple account or private FairPlay material.
- Go's serialized product-page parser prefers a double-quoted `serialized-server-data` ID when both quote styles occur, while Rust previously chose the earliest marker. An earlier single-quoted marker inside unrelated script text caused Rust's Mac offer lookup to reject the page; source `e9b6f5a` matches Go's precedence. The synthetic regression failed before the change and passed afterward. Native ARM64 and Rosetta x86_64 each passed 402 active library and 42 CLI tests, plus formatting and Clippy. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote search result and external version ID `891941747` on both slices. SHA-256: `e78774713e78786e59cc902321a35f8da18908fe106df39cfd7f1bf5559bdbb3`. No account was used.
- Go extracts serialized product-page JSON from raw response bytes, so unrelated non-UTF-8 bytes elsewhere in the HTML do not prevent Mac offer lookup. Source `668a006` now does the same for macOS and visionOS product-version and search paths; malformed JSON still fails. Focused regressions, formatting, Clippy, and all 404 active library and 42 CLI tests passed on native ARM64 and Rosetta x86_64. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote external version ID `891941747` on both slices. SHA-256: `b5ff48ebb7cd186ef6fb4d24f6b27f69e3d99fc06def1da75b6022182d611ecd`. No account was used.
- Go's `encoding/json` replaces invalid UTF-8 inside a quoted JSON string with U+FFFD. Source `d1633dd` now allows that during macOS and visionOS product-page parsing, while valid UTF-8 remains borrowed without an additional copy. Regression fixtures place an invalid byte in an unrelated JSON string and still select the Mac or visionOS offer. Formatting, Clippy, and all 406 active library and 42 CLI tests passed on native ARM64 and Rosetta x86_64. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote external version ID `891941747` on both slices. SHA-256: `a7b83ea5e64e35413259ebbd211849ac48a024cdb4acfaf1888ff6fbcec0d55c`. No account was used.
- Go uses slash-path cleaning when it looks for the `Payload` next to a Mac XAR `PackageInfo`. Rust previously used the raw directory name, so `App.pkg/./PackageInfo` missed `App.pkg/Payload` and could not determine the build timestamp. Source `05eb76b` shares the existing lexical path cleaner with the Mac metadata reader. A synthetic XAR regression failed before the fix and passed afterward. Formatting, Clippy, and all 407 active library and 42 CLI tests passed on native ARM64 and Rosetta x86_64. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote external version ID `891941747` on both slices. SHA-256: `8c0b83fb8cb7aefea64c4ba9c3f669e4ce45272da03e17feaab706ffdb32b61f`. Real authenticated Mac package metadata remains unverified.
- On source `0c9f9c7`, five explicitly ignored tests using pinned Apple assets passed separately on both native ARM64 and Rosetta x86_64: StoreAgent global initialization, KBSync generation, Store guest authentication parameters, SAP signing after live public bag setup, and a public SAP certificate request through the Store guest. No account, Keychain item, private FairPlay state, or package decryption was used. These checks verify current guest fundamentals; authenticated Store operations and real decryption still need controlled input.
- A live public Mac Keynote search through the current Rust universal binary returned app ID `361285480` without an account. The equivalent Go CLI command with `--non-interactive` did not return: process sampling showed `SecItemCopyMatching` while `searchCmd` called `AccountInfo` before `Search`. The test process was terminated. This does not establish a live Go/Rust result differential; use Go library fixtures or a controlled Keychain session for that comparison. The Rust public search path avoided the Keychain request.
- A direct Go `AppStore.Search` and `AppStore.Lookup` run with an explicit `Account{StoreFront: "143441"}` bypassed the CLI's `AccountInfo` and completed without a Keychain request. Live US/macOS Keynote search (limit 1) and lookup (ID `361285480`) both returned `com.apple.Keynote`, version `15.4.2`, and platforms `iphone`, `ipad`, `watchos`, `macos`. The current Rust universal binary returned the same app identity, version, platforms, and search count on native ARM64 and Rosetta x86_64 after accounting for the two APIs' different JSON field names and omitted zero price. This establishes public Mac search/lookup result parity for that live app; it does not validate authenticated Store operations or all catalog responses.
- The Go library's Mac product-page version selector was also run directly with an explicit US storefront, avoiding `AccountInfo`. Its current external version IDs matched Rust for Keynote (`891941747`), GarageBand (`884659481`), TestFlight (`891553276`), and Swift Playground (`883036943`). Rust's universal binary returned the same IDs on native ARM64 for all four and under Rosetta x86_64 for Keynote, GarageBand, and TestFlight. The temporary Go bridge was removed after the run. These public-page checks cover both Mac-only and shared-platform offers, but not authenticated version history or package metadata.
- A synthetic StoreAgent KBSync differential used the same hardware ID `02:00:00:00:00:01` and DSID `1` with the Go and Rust guests. Three independent runs per implementation each returned 212 bytes; only the first four bytes were stable within each implementation, and those four matched across implementations. The remaining bytes varied even between runs of the same implementation, so whole-blob hashes cannot establish byte parity. The generated blobs, temporary probes, and reference-tree changes were removed. Service acceptance of a Rust KBSync still requires a controlled account test; this probe used no account or Keychain item.
- A follow-up deterministic KBSync differential temporarily made both guests' `_arc4random` return `0x12345678` and `_gettimeofday` return Unix second `1700000000` plus `123456` microseconds. With the same synthetic hardware ID and DSID, two Go runs and two Rust runs produced identical 212-byte blobs, SHA-256 `487f232ad6ec1e05a11c70b148294e28e1c85e5175eb74fad417a12e9d428847`. Original random and clock shims were restored byte for byte, and both source trees were checked clean apart from the pre-existing Rust `README.md` modification. This validates the current pinned StoreAgent KBSync output under fixed entropy and time; it does not show that Apple accepts an authenticated request with the blob.
- A direct account-free SAP signing comparison fetched the current public Apple bag, opened a signer with synthetic hardware ID `02:00:00:00:00:01`, and signed `test`. The Go reference and Rust on native ARM64 and Rosetta x86_64 all reported bag version `200` and a 501-byte signature. This verifies live setup and successful signing on both Mac architectures; signatures were not compared byte for byte because each session has fresh state. No account or Keychain item was used. Temporary probes were removed after the run.
- Source `6b87066` replaces Store guest's fixed-zero Swift TaskLocal lookup with the Go reference's per-task binding stack, including push, pop, explicit copy, and child-task inheritance. A pure stack test and the pinned guest's actual `swift_task_localValueGet` call passed on native ARM64 and Rosetta x86_64. The full active suites passed on both architectures (408 library and 42 CLI tests each); formatting and Clippy passed. The signed universal macOS release built from `6b87066` passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `8c72d134d1cbb6dfc2cfa36987c5b275206cca436a20203a6daf30c171d01ecc`. The pinned image imports TaskLocal lookup but not push, pop, or copy, so those new branches are verified through source parity and synthetic state tests; authenticated Store transactions still need controlled input.
- Source `8424d98` also makes the Swift `TaskLocal` wrapper getter prefer the current task's bound value over its default, matching the Go emulator. The pinned guest getter returned the default and then a synthetic bound value on both native ARM64 and Rosetta x86_64. All 408 active library and 42 CLI tests passed on each architecture; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `2e7bb81a5992d0cdd5ee234301bb26578ddad9917e2dc7b85c28655e3e225ae1`. This verifies guest binding lookup with synthetic values; it does not establish an authenticated Store transaction.
- Source `11e6c75` ports three additional calls imported by the pinned Store guest from the Go emulator: Swift singleton metadata, foreign type metadata, and Foundation URL bridging to Objective-C. The actual pinned guest call entries returned profile-mapped metadata, cleared the secondary result register, rejected an unknown foreign type, and returned the stored URL object on native ARM64 and Rosetta x86_64. All 408 active library and 42 CLI tests passed on both architectures; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `8078df100ffb5ac89bd325ab8e948c4be24eb521da725fb34d33455f3800f135`. These are guest bridge checks with synthetic values, not authenticated Store transactions.
- Source `39909c8` ports the pinned Store guest's `CC_SHA512`, `CFBundleGetInfoDictionary`, and `CFBundleCopyExecutableURL` calls from the Go emulator and shares the existing bundle-info construction with the Objective-C property path. The actual guest calls produced the known SHA-512 digest for `abc` with both allocated and caller-supplied output, the expected bundle keys, and `file:///ipatool` on native ARM64 and Rosetta x86_64. All 408 active library and 42 CLI tests passed on both architectures; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `d84d88c7bbe05f784ec213013add27ac45a422a1376fc4f90c8128e53c7e9c16`. These guest bridge tests use synthetic data; authenticated Store transactions remain unverified.
- Source `54142a8` ports the pinned Store guest's `strftime`, `strptime`, and `timegm` HTTP-date calls. A direct Go parser probe established that a mismatched but valid weekday is accepted while non-GMT zone text, a one-digit day, and trailing text are rejected. Rust mirrors that layout, writes the nine `tm` fields, normalizes out-of-range month/day values when converting, and handles an insufficient output buffer without writing it. The actual pinned guest call entries parsed, formatted, and converted `Tue, 27 Oct 2026 12:34:56 GMT` to Unix second `1793104496` on native ARM64 and Rosetta x86_64. All 409 active library and 42 CLI tests passed on both architectures; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `eb76b9f1ed76ae4ff35dc271f2e20be4f891f8b793561a20a350be4bf73567b0`. Authenticated Store transactions remain unverified.
- Source `6365498` ports the pinned Store guest's dispatch semaphore create, signal, and wait calls from the Go emulator. A wait now consumes an existing signal or runs the next eligible pending guest callback, HTTP completion, or Swift task before checking for a signal; pending selection skips suspended queues for semaphore waits, Swift continuations, and condition waits. The actual pinned guest calls verified immediate signal consumption, a callback that signals the semaphore, a suspended-only queue error, and selection of a runnable callback behind a suspended queue on native ARM64 and Rosetta x86_64. All 409 active library and 42 CLI tests passed on both architectures; formatting and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `9b5dbf7f5f0c9424c1c2181c2b5d623fcc6fb3573a98a64f979b9267cfea4a82`. Pending HTTP and child-task semaphore paths have implementation coverage but not direct guest tests or authenticated transaction evidence.
- Source `600f303` adds the pinned guest's previously unhandled `CFBundleGetIdentifier` and `CFBundleCopyBundleURL` imports using its virtual bundle properties; the Go emulator also leaves those imported symbols unhandled. The pinned guest returned `me.majd.ipatool` and `file:///ipatool` on native ARM64 and Rosetta x86_64. An existing account-free HTTP delegate fixture now also drives a pending HTTP request through `dispatch_semaphore_wait`: the request callback runs, and the wait reports the expected unsignaled error because this synthetic delegate never signals the semaphore. Both targeted tests passed on both architectures; all 409 active library and 42 CLI tests, formatting, and Clippy passed. The signed universal macOS release passed architecture and signature checks, lists no Swift dynamic library, and returned the same public US Mac Keynote result on both slices. SHA-256: `89e7b13a60b567693d35e3ec060706961a8e8dfe160ae4dbe41e096ba2bf87ef`. A successful HTTP-signaled semaphore and authenticated Store transaction remain unverified.
- Source `bd8c3db` handles the pinned guest's `clock_gettime_nsec_np` import with host clock readings and adds `scripts/build-macos.sh --arm64` for the current Apple Silicon priority. The direct guest clock test passed on native ARM64 and Rosetta x86_64 before x86_64 work was deferred; both complete suites also finished with 409 active library and 42 CLI tests passing. Formatting, Clippy, and shell syntax checks passed. The signed ARM64 macOS release is a Mach-O arm64 executable, lists no Swift dynamic library, and returned the public US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `bc8ac234ebda143a14318626976ffb703e632586392a75651dd5c1852a6f8303`. Authenticated Store transactions and private FairPlay paths remain unverified.
- Source `b73b0ac` implements the pinned guest's `dispatch_group_create`, `dispatch_group_enter`, `dispatch_group_leave`, and `dispatch_group_wait` imports. Group waits drain eligible pending guest callbacks, HTTP work, and Swift tasks until the group reaches zero; an immediate or expired deadline returns a timeout. A direct guest test verified two queued callbacks leaving a group, and the account-free HTTP fixture verified that group wait executes an HTTP callback before timing out on an unsignaled group. The Apple Silicon suite passed with 409 active library and 42 CLI tests; formatting and Clippy passed. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned the public US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `bc552843500c614a8ee33fa08df82416a6d4d1dad9c73e17082c274831b2bd66`. The separate Swift dispatch-group convenience wrapper still rejects non-null groups; authenticated Store transactions and private FairPlay decryption remain unverified.
- Source `b79e89b` removes that non-null-group rejection from the pinned Swift `DispatchQueue.async(group:...)` bridge. A queued block now increments its group before dispatch and leaves it after completion, including blocks that require a synchronous copy callback. The pinned guest test exercised both block forms, an invalid group, group-driven waits, and a semaphore-driven wait that runs a grouped block. The Apple Silicon suite passed with 409 active library and 42 CLI tests; formatting and Clippy passed. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned the public US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `daf3bc9259c3cc30495debc1940251b1d0f5dfab08ca384498265daeb12c7270`. Authenticated Store transactions and private FairPlay decryption remain unverified.
- On the same `b79e89b` build, four account-free opt-in prerequisites passed again on native Apple Silicon: the current Apple URL bag, live SAP setup/signing, the public SAP certificate through the Store guest, and StoreAgent KBSync with synthetic input. The signed ARM64 release also returned Keynote `361285480` / `15.4.2` from public `lookup`, external version ID `891941747` from `latest-version-id`, and initialized MCP protocol `2025-03-26`, listed all six tools, and returned one Keynote result from public `search_apps`. These checks used no Apple account, Keychain item, or private FairPlay state; authenticated login, purchase, metadata, and downloads still need a controlled account run.
- An account-free direct Go library probe with an explicit storefront, bypassing the Go CLI's Keychain access, matched the signed Rust ARM64 release for macOS search in JP (Keynote), DE (Numbers), and US (GarageBand and Swift Playgrounds), including result order, localized names, versions, and platform lists. Public lookup matched for JP Keynote and US GarageBand; both returned not found for a DE ID absent from the Mac catalog. The current Rust source again passed 409 active library tests and 42 CLI tests, plus formatting and Clippy. The probe used no account credentials or private FairPlay data. This comparison does not validate authenticated Store or decryption flows.
- Source `c19458d` handles the pinned Store guest's `appendString:`, `description` for strings, `currentLocale`, and `preferredLanguages` selectors with the Go emulator's values. Direct pinned guest tests passed for mutable Unicode append, string description, the locale identifier `en_US`, and the `en-US` preferred language array. A separate direct test also confirmed both pinned `getpid` imports already return Go's virtual PID `123`; no duplicate handler was retained. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The rebuilt signed ARM64 executable passed signature and architecture checks, lists no Swift dynamic library, and returned the public US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `50dbb09707a2a091fa72f6c94d70e3f9fc70946698296b56c87efff255ea13c4`. Authenticated Store and private FairPlay transactions remain unverified.
- Source `a4a1313` handles additional pinned Go Foundation selectors: `boolForKey:` on `NSUserDefaults`, absent or unwritable file queries on the virtual `NSFileManager`, `characterSetWithCharactersInString:`, and `bundleForClass:` with the AppleMediaServices identifier for AMS classes. Three direct pinned guest tests exercised the selectors, including a stored numeric preference and both AMS and ordinary bundle identities. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The rebuilt signed ARM64 executable is Mach-O arm64, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `b104fb59d3e18d314c319c9a9cf26fe53fb922c0ead833b4560e335631edc212`. Authenticated Store and private FairPlay transactions remain unverified.
- Source `c75b9d2` adds pinned guest collection construction (`dictionaryWithDictionary:`, `initWithArray:`, `initWithDictionary:`), NSString UTF-8 construction, append, UTF-8/UTF-16 data conversion and character-set trimming, plus the three imported `NSMapTable` factories. Direct guest tests checked independent collection containers, Unicode conversion and trimming, and empty map tables. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The rebuilt signed ARM64 executable passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `9b82fc02b4ba784037f5c2259cbd5c3326104a20f43723cc7e07432e74404883`. Authenticated Store and private FairPlay transactions remain unverified.
- Source `5111c9a` handles the ten remaining exact Go selector labels in the pinned Store profile: directory errors, string buffer and error initializers, date initialization/equality, bundle localization fallback, collection removal by value, and dictionary `copyItems:` including native `copyWithZone:` callbacks. Five direct pinned guest tests passed, including two consecutive AMS native copy callbacks; an earlier test exposed and fixed a pre-initialization `NSError` validation bug. A static exact-label inventory now reports zero pinned Go selectors without a Rust string label; this inventory does not prove all dynamic dispatch paths. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The rebuilt signed ARM64 executable passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `b0515211c2b64688efc3c35e4b3ce9240965c81df6dcc903c141cde2d8e3648e`. Authenticated Store and private FairPlay transactions remain unverified.
- A broader Go emulator audit found missing non-login Store interaction callbacks and several account, URL, and cookie helpers. Rust now installs the Go-style host delegate for non-authenticated Store operations and invokes completion blocks with `IPAToolStoreInteraction` errors for authentication or dialog requests. It also implements account property access, URL path and query helpers, cookie construction and response properties, and the Swift concurrency fault-log no-op. Two direct pinned guest tests passed. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned live public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `3cb613f1682ed6c4eef866cef0ca77050c2753d1d24082fe1fe1d4c25c7868ba`. These account-free checks do not establish authenticated Store or private FairPlay parity.
- The Go emulator suppresses `AMSLogConfig` host logging calls before native Objective-C dispatch. Rust now does the same. A direct pinned guest test confirmed `copyWithZone:` and `copy` return zero for that class; the dictionary `copyItems:` test still runs native copy callbacks on `AMSAccountIdentity`. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned live public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `295e858d7a08b25e87cbec9a249b05aee39cfcb97c613a51e388838288e0e693`. Authenticated Store and private FairPlay flows remain unverified.
- A further account and cookie comparison found that the Go guest accepts `ACAccountCredential initWithPassword:` and constructs a fresh cookie property dictionary with `Created`, `Discard`, optional security flags, and `Expires`. Rust now does the same; the pinned guest test checks synthetic credential storage and both session and expiring cookie properties. All 409 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned live public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `531d459f38d18441643433a9c005f60c48904bce4fb2f72151ce8d303ff20ed8`. Account authentication and real cookie persistence remain unverified.
- Go preserves every `Set-Cookie` header for Store guest parsing even when the Foundation response dictionary joins duplicate header values. Rust previously kept only one header value. The transport response now retains all raw `Set-Cookie` values while joining duplicate ordinary header values, and the Store guest parses every cookie from the raw list. A local HTTP test confirmed two response cookies reach the in-memory jar and remain separately available; a pinned Store guest response test confirmed both are parsed from the delivered response. All 410 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The signed ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned live public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `7205f7e64a747ff4d603d4fdf78e759ef41955fa9b5079ab422bc1aa88b2a419`. Account authentication and private FairPlay flows remain unverified.
- Go's `transfer` operation streams package bodies while its API response path keeps a 32 MiB limit. Rust uses `Transport::stream_get` for authenticated package downloads. A new local range-server test sent a 32 MiB plus one byte package through that path and checked the complete on-disk size and first/last bytes without buffering the package into a test vector. Existing tests cover session-cookie reuse and resume headers. All 411 active library and 42 CLI tests, formatting, and Clippy passed on native Apple Silicon. The release source did not change; the preceding signed ARM64 binary remains current. Real account download and CDN behavior remain unverified.
- Store guest HTTP responses now expose the wire `ContentLength` rather than the decoded body size. Go reports `-1` for a chunked response without a declared length; a local Go probe and Rust HTTP test confirmed that case, and a pinned Store guest test checked the signed value survives as `expectedContentLength`. A fixed-length response still reports its declared size. All 412 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned the public US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `b2309be6bca38f741390effced1049f94a0358188f0e3fc5f4283b943bab629b`. Authenticated Store and private FairPlay flows remain unverified.
- The Go Store emulator limits authentication redirects to the pinned `buy.itunes.apple.com` login path and rejects HTTP 303, non-443 explicit ports, and encoded paths. Rust now applies that rule only to authentication requests. Pure redirect-policy cases and two pinned Apple-code tests passed: an allowed relative redirect reached the final login response, while a redirect to another Apple CDN host was rejected. All 415 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned the live US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `163b55be3681b66cb0d572b28f0388b18dde2a67aa28fdf4cb9540ed64dd76c0`. Real account login and private FairPlay flows remain unverified.
- Go's Store guest cookie bridge removes surrounding quotes from parsed `Set-Cookie` values, remembers whether the value was quoted, rejects invalid cookie octets, and uses `http.Request.AddCookie` to quote or sanitize the outgoing header. Rust now matches those semantics. A standalone Go probe and a pinned guest test covered quoted values with spaces, quoted values without spaces, ordinary cookies, and an invalid quoted semicolon; a focused formatter test covered commas, empty quoted values, and invalid bytes. All 416 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `4684193d1adce04b454a5f2328f05ef208b591c87e60fc16149de2143c09d52c`. Real account cookies and private FairPlay flows remain unverified.
- Go's Store guest drops `X-Token`, `X-Dsid`, and `iCloud-DSID` when a redirect changes the hostname. Rust's direct authenticated transport previously forwarded those headers. Both regular Store requests and streamed transfers now remove them on cross-host redirects. A local three-hop HTTP test confirmed same-host preservation, cross-host removal, and preservation of an ordinary header. All 417 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `b4e77309c51ddce6d5c00ae2abe86b88e6cc922b91a0d41b31629f0d1c107476`. Real purchase-history redirects and private FairPlay flows remain unverified.
- The CLI's native volumeStore, redownload, and updateProduct requests now follow redirects like the Go Store guest. The guest disables redirects in its underlying HTTP request because it handles them internally; the native Rust path must allow its transport to follow them. Ent/download still disallows redirects. Authenticated Store API redirects are limited to Apple HTTPS hosts, matching the Go guest policy, and cross-host redirects still drop account headers. A local redirected volumeStore transaction reached the final plist response, a policy test rejected a non-Apple redirect, and the pinned guest request-shape test passed. All 419 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `0cda427b97dbb4b5a794a1d2c1f2e6d77de1369033071091db0573fb735dbedd`. Real account redirect behavior remains unverified.
- The CLI's native free-app purchase now permits the same Store redirects as the Go purchase request. The pinned Store guest keeps its underlying HTTP request redirect-free while handling redirects inside the guest; the direct Rust purchase request must allow its transport to follow them. Purchase request-shape tests assert both behaviors. All 419 active library and 42 CLI tests, formatting, and Clippy passed. The rebuilt, signed macOS ARM64 executable passed architecture and signature checks, lists no Swift dynamic library, and returned the live US Mac Keynote result `361285480` / `15.4.2`. SHA-256: `e3311474254c619af61fdcc76d938789305182cda6419d44fd44649edc03de8d`. Real purchases and redirect destinations still require controlled-account validation.
- The direct authenticated Store transport now follows at most four redirects for Store API requests, matching the Go Store guest's limit. Ordinary HTTP requests and streamed package transfers retain their separate ten-redirect limit. All 419 active library and 42 CLI tests, formatting, and Clippy passed. The signed macOS ARM64 release passed architecture and signature checks, lists no Swift dynamic library, and returned public US Mac Keynote `361285480` / `15.4.2`. SHA-256: `1592b0cd2134e5820ff301cd2699329631d676b251cfadd8eb49e5f18d762cf3`. Real account redirects remain unverified.
- At source `ec30ad2`, the four opt-in, account-free Apple Silicon login prerequisites passed again: live URL bag lookup, SAP setup and test-message signing with the pinned runtime, public SAP certificate retrieval through the Store guest, and StoreAgent KBSync generation with synthetic hardware ID and DSID. These tests did not use an Apple ID, an existing Keychain item, purchase history, a package download, or private FairPlay state.
- On 2026-10-27, a controlled account completed live macOS ARM64 `auth login`, `auth info`, purchase history (220 total records), `list-versions`, `get-version-metadata`, download of an already owned Mac app, `purchase` reporting `alreadyOwned: true`, and `auth revoke`. The isolated file-backed account and cookies were kept outside the repository. The downloaded 61,277,778-byte PKG was recognized as XAR, listed a Distribution and component Payload, and `pkgutil --payload-files` listed the app executable. The first purchase-history login returned HTTP 411; the native Rust request now sends an explicit zero-length POST body like Go, and the same live request succeeded after rebuilding. The final ARM64 executable passed `codesign --verify`, and `otool -L` listed no Swift dynamic library. Full tests passed 420 library and 43 CLI cases; Clippy and formatting passed. The login did not require 2FA, the purchase check used an already owned app, and this PKG does not exercise IPA SINF or private FairPlay decryption.
- Default macOS Keychain `auth info` remained unavailable from this unattended session: a UI-enabled read waited for authorization, while `--non-interactive` now returns immediately with OSStatus -25293 and an actionable diagnostic. macOS can instead select encrypted file storage with `--file-keychain`, which prompts for a separate passphrase. `IPATOOL_STATE_DIR` selects an absolute isolated directory without migrating the existing state. The unattended account flow above used both options; default Keychain approval still requires a local user session.
- A second isolated controlled-account run completed authenticated MCP `list_purchases` over stdio with a successful two-item result and 220 total owned apps. The free Mac app Zoho Books (`1476500403`) was confirmed at public catalog price `0.0` and obtained a new license: `purchase` returned `alreadyOwned: false`. This permanently added the free app to the test account. A previously owned free app returned `alreadyOwned: true`. An owned cross-platform app downloaded as a 50,412,780-byte Mac PKG; another owned cross-platform offer also resolved to PKG, so the macOS universal-IPA/SINF branch still lacks a real package check. The MCP process, isolated credential item, cookies, and downloaded PKG were removed after the run. No 2FA challenge occurred.
- The user-suggested ScriptWidget Mac offer (`1555600758`, `com.everettjf.scriptwidget`) was tested with the controlled account. The public catalog reported version `27.1.5` and zero price; `purchase` returned `alreadyOwned: true`. The first download request returned Apple HTTP 403, a later `--fairplay-capture-dir` request received a valid offer but identified it as PKG, and another no-capture request returned HTTP 403 after an ent/download HTTP 500 and fallback requests. A subsequent ordinary download succeeded. The 12,000,018-byte output was a valid XAR package; `pkgutil --expand-full` recovered `ScriptWidget.app`, its bundle ID and version matched the catalog, the main executable included arm64 and x86_64 slices, and `codesign --verify --deep --strict` passed for the app and its Widget extension. This validates Mac PKG download/decryption for ScriptWidget, not the universal IPA/SINF branch. The intermittent upstream 403 was observed but not attributed to a specific client defect. The isolated account item, cookies, PKG, and expanded app were removed after verification.

## Gates before claiming full parity

The current macOS and deferred gates are tracked in [TODO.md](TODO.md). Complete the relevant live checks, fix any differences found, and update the evidence here before claiming parity.

## Target-system checks

### macOS (current priority)

From the repository root, the following public checks need no account and
should not request Keychain access:

```sh
./target/release/ipatool-macos-arm64 --version
./target/release/ipatool-macos-arm64 --non-interactive search Keynote --platform macos --country US --limit 1
```

With a controlled Apple account, run the commands below interactively. Replace
`APP_ID` with a free macOS app available to that account and `VERSION_ID` with
a value returned by `list-versions`. Do not pass the password or 2FA code on
the command line. Account commands use the macOS Keychain and may require its
authorization dialog; `--non-interactive` is for the public checks above.

To avoid Keychain authorization dialogs, add `--file-keychain` to each account
command. It prompts for a separate passphrase. Set `IPATOOL_STATE_DIR` to an
absolute private directory to isolate cookies and encrypted account storage
from existing state. Keep that directory outside the repository.

```sh
./target/release/ipatool-macos-arm64 auth login
./target/release/ipatool-macos-arm64 auth info
./target/release/ipatool-macos-arm64 list-purchases --platform macos --max-results 2
./target/release/ipatool-macos-arm64 purchase --app-id APP_ID --platform macos
./target/release/ipatool-macos-arm64 list-versions --app-id APP_ID --platform macos
./target/release/ipatool-macos-arm64 get-version-metadata --app-id APP_ID --platform macos --external-version-id VERSION_ID
./target/release/ipatool-macos-arm64 download --app-id APP_ID --platform macos --output /tmp/ipatool-macos-test.download
file /tmp/ipatool-macos-test.download
```

Native macOS App Store apps are distributed as PKGs. An iPhone/iPad app made
available on Apple Silicon Mac is a different Store offer; if its response
contains mobile package metadata, the Rust downloader selects the IPA path.
ScriptWidget and PhonePad returned PKGs; TouchLink returned an IPA with SINF through the macOS request path.
Inspect an unfamiliar downloaded file before interpreting its format. Keep
credentials, cookies, downloaded packages, and private FairPlay material out
of the repository. A failing command and redacted error output are sufficient
to continue the parity work.

### Deferred iOS and other targets

The current `ipatool-ios-arm64` is an `ldid`-signed iOS 15+ CLI binary for a
jailbroken arm64 device. Rebuild with `scripts/build-ios.sh` after source code
changes. Copy it to the device, make it executable, and first run these
read-only commands:

Store and SAP commands need four checksum-pinned Apple framework files. A
validated cache from the Mac can be copied to the device and selected with
`IPATOOL_SAP_CACHE_DIR=/absolute/path/to/apple-assets-macos-27-26A434-arm64-v1`.
That directory must contain `AppleMediaServices`, `commerce`, `CoreFP`, and
`CoreFP.icxs`. The override validates all four files and fails immediately if
one is missing or changed, instead of fetching the macOS restore image on the
device. Without the override, the ordinary validated cache and download path
remain available.

```sh
./ipatool-ios-arm64 --version
./ipatool-ios-arm64 --format json search Apple --country US --platform iphone --limit 1
```

With a controlled Apple account, continue interactively so the password does
not enter shell history. Replace `APP_ID` with a free app that this account may
obtain and `VERSION_ID` with a value returned by `list-versions`:

```sh
./ipatool-ios-arm64 auth login
./ipatool-ios-arm64 auth info
./ipatool-ios-arm64 list-purchases --platform iphone --max-results 2
./ipatool-ios-arm64 purchase --app-id APP_ID --platform iphone
./ipatool-ios-arm64 list-versions --app-id APP_ID --platform iphone
./ipatool-ios-arm64 get-version-metadata --app-id APP_ID --platform iphone --external-version-id VERSION_ID
./ipatool-ios-arm64 download --app-id APP_ID --platform iphone --output /var/mobile/Downloads/test.ipa
./ipatool-ios-arm64 fairplay-doctor --ipa /var/mobile/Downloads/test.ipa
```

The same account workflow should be checked on Linux and Windows with their
respective release binaries. Linux uses Secret Service when available; pass
`--keychain-passphrase` to select encrypted file storage. Windows uses encrypted
file storage. File storage asks for a passphrase when an existing item must be
read or a new item written. Private FairPlay
26B118 capture and differential validation require a matching supported macOS
`fairplayd` host; run `fairplay-enroll collect --help` and
`fairplay-enroll validate-oracle-model --help` there. Keep passwords, cookies,
private capture files, and enrollment models outside the repository; a failing
command, platform/build, and redacted error output are sufficient for repair.

The executable no longer invokes Go, Python, or a separate Swift executable at runtime. The Store and SAP signing paths still load pinned Apple framework images as guest code; removing that dependency would require replacing those private Apple algorithms with independently validated Rust implementations.

## Version 0.2.0 portable release evidence

On 2026-10-27 (Pacific time), [PR #1](https://github.com/everettjf/ipatool-rs/pull/1) merged the Linux and Windows release work into `main` at `a1f76f8`. The [PR platform CI run](https://github.com/everettjf/ipatool-rs/actions/runs/40629545458) and [main platform CI run](https://github.com/everettjf/ipatool-rs/actions/runs/40631049222) passed all four native Linux x86_64/ARM64 and Windows x86_64/ARM64 jobs. These jobs ran the portable Rust suite, Clippy, release builds, version output, live public ScriptWidget catalog searches, package creation, and archive checksum verification. Clean runners explicitly skipped 20 tests that need locally cached pinned Apple framework images; the local Apple Silicon suite passed all 421 active library and 45 CLI tests before tagging. Earlier Debian 13 QEMU guests also passed version and public-search checks for both Linux architectures.

The [v0.2.0 release workflow](https://github.com/everettjf/ipatool-rs/actions/runs/40631088067) checked out the `v0.2.0` tag at `a1f76f8`, passed native tests, release builds, version and public catalog smoke checks on all four portable targets, uploaded their archives, checked all four SHA-256 files, verified the staged macOS archive on a macOS runner, and published the release. The public release contains five archives and five checksum files. The locally built macOS ARM64 archive passed strict code-signature and public-search checks; its executable matched the notarization ZIP payload byte for byte. Apple notarization accepted submission `67827331-5eb0-42bb-9140-13a1c273a606` with no issues. The updated Homebrew tap formula passed style and strict audit, upgraded an installed copy to 0.2.0, passed `brew test`, retained a valid signature, and returned a live public ScriptWidget result.

These Linux and Windows runs establish native execution of the account-free CLI and packaging paths. They do not validate real login, credential-store migration, authenticated Store requests, package downloads, or private FairPlay decryption on those systems. The existing macOS live-validation gates in [TODO.md](TODO.md) also remain open.

## Version 0.2.1 three-target release evidence

On 2026-10-27 (Pacific time), [PR #5](https://github.com/everettjf/ipatool-rs/pull/5) narrowed the official targets to macOS ARM64, Linux x86_64, and Windows x86_64. Its [two-target PR CI](https://github.com/everettjf/ipatool-rs/actions/runs/40634692295) and the final tagged source's [main CI](https://github.com/everettjf/ipatool-rs/actions/runs/40638352303) passed native tests, Clippy, release builds, public ScriptWidget searches, packaging, and checksums. The [v0.2.1 release CI](https://github.com/everettjf/ipatool-rs/actions/runs/40638453544) verified the signed macOS package, built and tested the two x86_64 portable packages, checked their SHA-256 files, and published exactly three archives and three companion checksums. All six public assets were downloaded and the three checksums passed independently.

The final macOS archive matched its notarization ZIP executable, passed strict code-signature and public-search checks, and Apple notarization accepted submission `ece034ff-f6b2-4777-a086-986974aded18` with no issues. The Homebrew tap upgraded to v0.2.1 and passed style, strict audit, `brew test`, signature verification, and public search. GitHub Pages points to v0.2.1. The tag names the final release source commit `b04acb9`. Real Linux and Windows account, credential-store, and package workflows remain untested. The FairPlay startup candidate writer remains only in [draft PR #6](https://github.com/everettjf/ipatool-rs/pull/6), and [issue #2](https://github.com/everettjf/ipatool-rs/issues/2) stays open.

## Guided desktop FairPlay preparation

On 2026-10-28, the desktop FairPlay form was reorganized into Check files,
Collect files, Create model, and Decrypt IPA. Each numbered step explains inputs,
prerequisites, output handling, and the next explicit review action. Advanced
protocol fields are collapsed; inspection results use plain-language checks and
keep raw diagnostics under task details. An empty inspection no longer starts a
host-only diagnostic from the desktop; the CLI retains that capability.

Native synthetic captures at normal and 900×650 sizes show the preparation guides
and fixed footer. A synthetic missing-authorization IPA exercised the readable result
and explicit follow-up without private collection. Restarted history requests a
new check because detailed diagnostics are transient. Local validation passed 454 library tests, 45 CLI tests, and 39
GUI-test binary tests (70 library checks ignored), formatting, strict default,
GUI, and GUI-test Clippy, and ad hoc signed debug/release GUI bundles. These are
UI and fixture checks, not successful private model creation or IPA decryption.

The preceding account-region revision's CI run 40819067700 passed four jobs but
failed its Windows GUI test because that fixture inherited Windows file-store
selection without supplying its synthetic unlock phrase. The account-region test
now explicitly selects its synthetic backend on every platform; production
credential defaults are unchanged. Source `0758f8b` subsequently passed
[all five native CI jobs](https://github.com/everettjf/ipatool-rs/actions/runs/40822892531),
including the corrected Windows GUI fixture and all 39 desktop tests on each GUI
host. That run predates the direct downloaded-IPA shortcut.

## Direct desktop handoff from downloaded IPA

Completed IPA package artifacts now provide Decrypt IPA... without requiring the
inspection/collection/model-creation pages first. This opens a review form rather
than starting private processing. It clears a previously selected model and old
output/report paths; a matching model is still required. PKGs and already decrypted
artifacts are excluded, and missing inputs produce an actionable notice. The CLI
and decryption engine behavior are unchanged. A rendered 900×650 synthetic test
verified the shortcut and subsequent explicit request, including preservation of
the original bytes. Full local checks passed 454 library, 45 CLI, and 40 GUI-test
cases (70 ignored library checks), formatting, three strict Clippy configurations,
and ad hoc signed debug/release GUI bundles. Private FairPlay gates remain open.

## One-time desktop setup and reusable model matching

On 2026-10-28, the GUI adopted UnfairPlay's prepare-once/reuse journey. The shared
Rust application layer now combines collection, conservative recovery and sample
processing checks into one reviewed setup operation. An advanced existing-model
import validates a matching sample without local collection. Only selector-bound
models that pass processing, mutation, ARM64 structure and CodeDirectory page
checks enter the private managed cache. Passing these checks does not authenticate
plaintext or Apple's signature. Reuse is enrollment-based and not per application
or inferred from an Apple ID display name.

Unix storage uses private staging and atomic model/receipt directory publication,
0700 directories and 0600 files. Inventory validates bounded receipts, envelope,
selector, hashes, permissions and non-symlink files. Missing, conflicting,
unverified or tampered models stop automatic selection. Temporary captures and
sample plaintext are removed on normal exit/failure/cooperative cancellation;
crash leftovers remain hidden and are never selected or replayed. Windows managed
storage/reuse rejects before writing private models until private ACL support is
implemented; original explicit CLI/model workflows are unchanged.

New IPA downloads snapshot a persisted automatic-decryption preference when
enqueued and queue an independent child task with a parent link on completion. A missing/mismatched model
preserves the successful download and offers setup. PKGs, already decrypted
artifacts, cancellations, quitting and restored history do not auto-start work.
Original IPAs and existing output/report files are preserved.

Local verification passed 459 library + 45 CLI + 44 desktop tests (548 active;
70 opt-in library cases ignored), formatting, default/GUI/GUI-test strict Clippy,
Apple Silicon CLI rebuilding and signed debug/release GUI bundles. Four new core
synthetic tests exercised real import/decryption/reuse across application keys,
selector mismatch, conflicting model, cache tampering, permissions/symlinks,
cancellation cleanup, collision and report gates. Desktop tests verified the
wizard, independent child tasks, persistence and restart behavior. Native narrow
fixture screenshots show all setup stages and a successful synthetic download
followed by a missing-model task. The harness does not collect private materials.
Real setup, authorization compatibility and private decryption gates remain open.

A Windows GNU GUI-test/all-targets cross-Clippy check found and fixed a Unix-only
mutable directory-builder binding; the same cross-check then passed with warnings
denied. Complete native macOS regression and strict Clippy passed again after
that portable compilation fix. Native platform CI for the updated head remains
separate evidence; the prior direct-IPA source `ca1f433` passed all five jobs in
[run 40824972940](https://github.com/everettjf/ipatool-rs/actions/runs/40824972940).

## Sidebar account privacy

On 2026-11-01, the navigation account control changed from the account's display
name to `Signed in / <region>`. Expanded navigation and the tooltip shared by
expanded/collapsed layouts use the same status-only text. Signed-out navigation
still offers Sign in. This is a presentation change; account and CLI workflows
are unchanged. Verification uses the existing sidebar-controller regression and
an isolated native synthetic-account preview, without reading real credentials
or FairPlay material. Real private-processing gates remain open.

The existing focused sidebar-controller test passed, as did 459 library, 45 CLI
and 44 desktop tests (548 active, 70 library opt-in cases ignored), formatting,
strict default/GUI/GUI-test all-targets Clippy, and signed debug/release GUI bundle
builds. The native fixture screenshot shows `Signed in / US` with no account name.
The preceding reusable-model source `91355b9` passed all five native jobs in
[run 40830013742](https://github.com/everettjf/ipatool-rs/actions/runs/40830013742);
that result predates this sidebar-only change.

## iOS as the desktop launch target

On 2026-11-01, Explore and Library were changed to start with iOS (iPhone) on
every launch, including when older preferences saved macOS or another target.
Users can still select any supported target during the session. Other saved
preferences and the explicit platform in restored download requests are retained;
startup does not rewrite preferences or replay jobs. The settings copy now
explains the launch behavior. A focused desktop regression seeds saved macOS
preferences and a Mac download, checks iOS startup and preserved country/output/
automatic-decryption settings, verifies the saved request remains macOS and
inactive, and checks that manual switching remains available.

The focused startup test and full local suites passed: 459 library, 45 CLI and
45 desktop tests (549 active; 70 opt-in library cases ignored). Formatting,
strict default/GUI/GUI-test Clippy and signed macOS debug/release GUI bundles
passed. No account or private FairPlay operation was run for this UI change.

## Current UnfairPlay validation and constructor increment

On 2026-11-01, the newer FairPlay workstream was pinned to upstream UnfairPlay
`b3a7a432da2047a0d4f1ed5a3152c538a5497183`. This is an intentional improvement
beyond the sibling Go baseline. It is not a claim that current upstream recovery
has already been integrated or that a private enrollment has passed.

Rust now checks every available CodeDirectory pre-encryption hash slot that
intersects an encrypted range, after restoring cryptid to zero. Malformed present
tables and any mismatch reject publication. Absent tables remain explicitly
unavailable; instruction plausibility no longer decides decryption success.
Encrypted-source integrity and Apple CMS trust remain separate from plaintext
hash coverage. The decryption report is `ipatool-fairplay-decryption-v2`, and
both CLI and desktop summaries expose aggregate plaintext coverage. Schema-2
model receipts record verified coverage or unavailable validation; old schema-1
receipts remain readable without upgrading their structural-check assurance.

Comparison with upstream also identified a page-key error: Rust previously used
the first encrypted page's absolute offset for every page. It now advances the
offset for each page, including the ordered-page-key report digest. A two-page
fixture with distinct records and non-instruction plaintext passes complete
validation. Wrong whole-image or final-page keys fail. Additional controls cover
larger/unpaged hash pages overlapping the Mach-O header, all four supported hash
types, missing/truncated tables, existing output/report preservation on failure,
and consistent managed-report aggregates and receipt migration.

The native current-format tag constructor is ported as direct byte mixing and
AES-CBC. Its 44 tag words match Go for 32 explicitly synthetic hardware inputs;
the account-free vector provenance is in `tests/fixtures/README.md`. The pinned
Go page-key and pre-encryption audit tests also pass. This constructor is a
building block; production recovery still uses the prior exact-build pipeline
until canonical normalization and semantic SIDB/route recovery are connected.

Local verification passed 468 library, 45 CLI and 45 desktop tests (558 active;
70 library opt-ins ignored), formatting, strict default/GUI/GUI-test all-targets
Clippy, the Apple Silicon CLI rebuild/version check, and signed debug/release
GUI builds. The first broad sandboxed native-guest test process terminated with
SIGILL; the complete account-free suite passed outside the sandbox. These runs
used no Apple account, private authorization state, enrollment model or downloaded
account package. Required real collection, model creation, a different matching
IPA, interruption and restart gates remain open. No new GUI was launched against
the user's state, and the existing running bundle was preserved.

## Native current-format recovery kernel

The next increment ports the pinned UnfairPlay current recovery kernel to native
Rust, without executing an Apple image, constructor profile, Go executable or
external recovery script. Source derivation follows the content-selected codec
exit and bounded current layout. The container footer is authenticated before
decoding its one selected state slot and registry. Hardware-dependent tags,
complete tree geometry and schema versions bind lookup to one user/key/value
route; another record is never retried after authentication failure. Typed
account-class workspace arithmetic constructs a selector-bound FPSENR2 model,
then validates the installed SINF through that model. This kernel does not yet
replace the production CLI/GUI capture adapter: canonical normalization and
signed-keyfile checks must be connected before changing the default path.

The scalar/ANF arithmetic is regenerated from the fixed upstream commit by a
development-only Go AST generator. It rejects another commit and edited selected
source files. Cargo builds only the checked-in Rust source. Regeneration followed
by rustfmt reproduced that source exactly. Test-only Go exporters are included
under `scripts/reference-current-vectors` so complete synthetic controls can be
reproduced in a temporary pinned upstream checkout; no real state is read.

Thirty-two complete outer iterations and a content-selected source/layout agree
with Go. Thirty-two synthetic account-class keys agree as well. Two authenticated
SIDB/SINF controls, including a state slot above the former 14-slot limit and
extended rights, recover the exact same model hashes, state hashes and selected
route fields as Go. Traps that authenticate a different metadata record are
rejected rather than changing routes. Additional checks reject changed container
headers/body/footer, hardware, unknown tags and cancellation. A separate OpenSSL
known-answer control checks the container footer. Bounded extended SINF rights
geometry now matches the current reference. AES key schedules enable zeroization,
and footer comparison uses `subtle`'s constant-time equality.

Local verification passed 474 library, 45 CLI and 45 desktop tests (564 active;
70 library opt-ins ignored), formatting, strict default/GUI/GUI-test all-targets
Clippy, the Apple Silicon CLI rebuild/version check, and ad hoc signed debug and
release GUI builds. The preceding validation/tag commit `2dd235f` passed all five
native jobs in [CI run 41391282029](https://github.com/everettjf/ipatool-rs/actions/runs/41391282029);
that CI result predates this kernel. The normalizer, signed-keyfile validation,
shared adapter, scoped macOS permission flow and real setup/reuse checks remain
open. No real account package, private state, capture or enrollment model was
read by this increment, and no production desktop was relaunched.

## Current recovery capture adapter and signed keyfiles

Current-format recovery now runs through the shared CLI/GUI service. The CLI
`fairplay-enroll recover` defaults to `--engine current`; `--engine legacy`
explicitly retains the original build-specific checkpoint path. GUI setup and
the manual recovery tools share the same selection, with Legacy controls under
Advanced options. Legacy-only overrides are rejected by Current recovery,
including restored requests, rather than triggering an implicit fallback.

The adapter opens private capture files relative to open directory descriptors
with no-follow semantics on Unix. It bounds manifests, role snapshots, file
counts and total input, checks SHA-256/size against unique role descriptors,
requires consistent installed/target selectors and six-byte hardware data, and
rejects distinct SIDB databases. Byte-identical copies are accepted. Captured
SUPF/SUPP envelopes are checked against the pinned FairPlay CA using DER/X.509
parsing and ring's protocol-compatible RSA verification: variants 1/3 use SHA-1
and 4/5 SHA-256. Issuer/subject, non-CA leaf, RSA geometry and complete envelope
extents are checked. Certificate expiry is not a TLS policy for this protocol,
and these checks do not establish CMS trust for the executable. At least one
signed keyfile must belong to the installed executable.

A verified snapshot of the matching sample IPA is processed in private staging.
The model is published last, only after SINF authentication and sample processing
with available pre-encryption hashes. The v2 recovery report includes typed
algorithm identity, signed-keyfile count, authenticated state/layout/route and
plaintext coverage. The historical `fairplayd_sha256` model field holds the typed
algorithm identity for this provider; it is not a claim of an OS-image match.
Temporary sample plaintext/candidates are cleaned on normal failure/cancellation.
Existing output paths and capture/package bytes are preserved.

The public signature corpus contains four envelope variants and signed malformed
subject/issuer/CA controls generated by the pinned Go verifier. Its temporary
RSA keys are generated in memory and never exported; committed fixture values
are only public moduli/certificates, signatures and invented keyfile records.
The test authority is compiled only into library tests, with no runtime override.
Regeneration via `scripts/reference-current-vectors/scinfo_vectors_test.go` in
the pinned checkout produces a new PKI corpus with the same verdicts, rather
than identical random certificate bytes. Production rejects all synthetic leaves
under its pinned authority. Truncation at every envelope byte, altered records,
signatures, file classes and invalid extents are rejected.

Synthetic integration checks recover a complete extended-slot model, process a
two-page pre-encryption-hash sample, reject a different-record SINF trap,
ambiguous state, changed descriptors/keyfiles, symlinks/public permissions and a
wrong-key sample, and clean up on cancellation. Import into the managed store,
reopen and path-free matching of a different synthetic archive also pass. These
are public synthetic controls, not evidence of real account/enrollment parity.
Real macOS authorization, full IPA license association/variant handling and real
setup followed by another matching app remain open.

Local verification for this adapter passes 482 library, 45 CLI and 45 desktop
tests (572 active; 70 opt-in library tests ignored), formatting and strict
default/GUI/GUI-test all-targets Clippy. The ARM64 CLI rebuild/version check and
ad hoc signed release/debug GUI bundles pass. A native computer-use walkthrough
with an isolated, signed-out state confirms Current as the advanced default,
explicit Legacy selection, hidden legacy overrides and the two-file preparation
journey. It did not read private captures/models/packages or exercise a real
authorization grant. The isolated review app was closed afterward. Its local ad
hoc signature is not distribution notarization or helper approval evidence.
The preceding kernel revision `7c3d049` passed all five native jobs in
[CI run 41395832853](https://github.com/everettjf/ipatool-rs/actions/runs/41395832853).
That result predates this adapter and does not substitute for its pending CI.

## Per-image IPA license relationships

The shared decryption service no longer requires exactly one SINF in an IPA.
Before staging output it inventories encrypted images, resolves each adjacent
license or explicit `SC_Info/Manifest.plist` association, and authenticates every
required SINF against a checked private model-registry snapshot. XML and binary
manifests are supported. Declared sources are sorted deterministically. A target
that is itself a declared source retains its identity; an existing replica must
match a declared source byte-for-byte. A missing replica is safe only when all
declared sources are byte-identical. Duplicate sources/targets, overlapping
manifest mappings, missing sources and conflicting/ambiguous replicas fail.
No unrelated SINF is retried after failure, and unreferenced resources do not
choose models. Managed setup/import/reuse now use only the active image license
inventory rather than requiring every SINF resource's selector.

Additive fields in the v2 processing report list active licenses and their
per-license model/oracle evidence. Each image identifies `sinf_member` and its
logical-key digest. A single-license report preserves the original aggregate
oracle shape; a multi-license report retains only common request evidence there,
with complete per-license evidence in `licenses`. Managed sample validation
rejects missing, duplicate, mismatched or unused reported bindings. Plaintext
coverage, CMS limitations and receipt assurance policies are unchanged.

The implementation bounds license/manifest reads, declaration counts, retained
source bytes and total key-table storage, and loads each private model once per
operation. Checked model bytes cannot mix generations if a registry file changes
midway. As an intentional Rust safety constraint, encrypted member paths must be
canonical: traversal, slash aliases, absolute names, backslashes and NULs are
rejected rather than normalizing them onto another image's license. The lexical
SUPF path helper's existing Go-compatible behavior remains independently tested.

Twenty-nine public XML/binary manifest controls reproduce the pinned Go verdicts
and exact mappings, including multiple distinct sources, missing replicas,
nested manifests, duplicate declarations, noncanonical roots, uppercase source
suffixes and typed/malformed plists. A checked-in Go test exporter regenerates
these invented inputs; no private material is involved. Synthetic complete IPA
tests decrypt a main executable and an extension with different selectors, keys
and model files, checking all four plaintext hash pages and per-image evidence.
Other controls cover a declared missing replica, a conflicting existing replica,
unused invalid SINF resources, missing model preservation of existing outputs,
one-registry-snapshot behavior, and reopened managed matching of both licenses.
The original IPA remains unchanged, and altered report bindings are rejected.

Full SUPF/SUPP class selection, paired-variant consistency, legacy code-signature
binding and real multi-image coverage remain open F3 work. This increment does
not grant macOS authorization or close the real model/reuse gates.

Local verification passes 488 library, 45 CLI and 45 desktop tests (578 active;
70 opt-in library tests ignored), the expanded 29-case Go corpus, formatting,
strict default/GUI/GUI-test all-targets Clippy, and ad hoc signed Apple Silicon
CLI/debug/release desktop builds. The new bundles were not launched against
private user state. No real account, downloaded user package or private model
was read. These results establish the synthetic licensing increment only.

The preceding adapter revision `cabfb15` passed macOS and both Linux jobs but
failed the two Windows jobs on strict `large_enum_variant` Clippy: adding the
engine field made inline setup requests enlarge `JobRequest` to 440 bytes there.
Setup request storage is now boxed, preserving its Serde/journal representation
while reducing the outer enum. Windows GNU all-targets cross-Clippy passes;
native Windows MSVC confirmation belongs to the next CI run. A regression reads
the prior saved setup shape and verifies restart interrupts it without replaying
private work. No lint suppression or journal schema change was used.

The exact `6ab5b11` revision subsequently passed all five platform jobs in
[CI run 41409487116](https://github.com/everettjf/ipatool-rs/actions/runs/41409487116),
including native Windows MSVC GUI build/fixtures. This confirms the boxing fix;
it predates the scoped authorization implementation below.

## Scoped macOS authorization implementation

The separate `ipatool-authorization` Rust workspace package adds supported
SMAppService registration/status/removal and code-bound XPC without adding Store,
network, guest, model or IPA code to the privileged helper. Its only operation
returns bounded snapshots of two fixed SIDB files to the current console user.
It accepts no paths or output locations. Root collection rejects symlinked path
components, hard-linked/non-regular/world-writable final files, untrusted owners,
changed metadata and unsupported headers. Both peers require the fixed opposing
identifier, Developer ID chain and compiled signing team; accepted peers receive
the same per-message requirement. Buffers are zeroizing and client requests have
cooperative cancellation and a timeout. Recovery and private model publication
remain in the ordinary user process.

Current first-time preparation preflights the matching installed app and IPA
before requesting a snapshot. It collects only required SIDB state and ordinary
sample files, omitting ADI, unrelated private state and native recovery images.
Explicit advanced overrides remain unprivileged. Manual advanced/CLI collection
retains its existing legacy behavior. The GUI checks status on opening without
registration, offers explicit approval/settings/removal actions and does not
start preparation after approval. Ad hoc bundles disable protected access. A
native signed-window check exposed an initial NotFound state with no registration
entry; that state now also offers the explicit registration action.

Local controls pass 490 library, 45 CLI, 46 desktop and seven helper tests (588
active; 70 opt-in library tests ignored). The new controls include installed-app
version mismatch, omission of ADI/images/unrelated files, protocol bounds and
nonce matching, fixed-file metadata checks, OS parsing of both signing policies,
rejection of the test process by those policies, and GUI approval/removal/denial
without implicit collection. Formatting, strict default/GUI/GUI-test Clippy and
Windows GNU all-targets workspace cross-Clippy pass. The rebuilt ARM64 CLI and
Developer ID signed GUI/helper verify; the helper links system frameworks only.
Both debug and release artifacts satisfy the exact production peer requirements;
each rejects the opposing peer's identifier in native code-signature checks.

The signed isolated GUI opened natively and displayed local-access status.
Unprivileged local checks confirm the system SIDB requires permission and the
shared SIDB is absent. No helper was registered and no new access was granted.
No real SIDB, model or plaintext was collected. Signature/Gatekeeper checks are
not notarization, administrator approval or recovery evidence. Final signed live
registration, code-bound exchange, denial/cancellation/removal and real model/
independent reuse remain open. See [the boundary design](FAIRPLAY_AUTHORIZATION.md).

The first authorization CI run exposed a workspace integration error in the
separate Linux xattr compatibility step: Cargo treated the vendored package as
an undeclared workspace member. All three vendored packages are now explicitly
excluded; the root and authorization helper remain the intended members. The
exact standalone xattr command runs successfully on macOS outside the filesystem
sandbox (four integration tests and one documentation test). Native Linux CI
still supplies the platform-specific confirmation; the failed run is not a pass.

The exact workspace-fix revision `ce30394` then passed all five native jobs in
[CI run 41418650115](https://github.com/everettjf/ipatool-rs/actions/runs/41418650115),
including the independent Linux xattr step and both Windows jobs.

## SUPF/SUPP selection and legacy signature binding

IPA inventory now follows the pinned current UnfairPlay class rules: the f-class
has priority, `.supf` contains variant 3 and `.v5.supf` variant 5, while the p-class
uses signed variants 1/4 in `.supp`/`.v4.supp`. Both present versions must have
identical architecture/page records. A malformed selected class never retries
another version or class. An empty legacy f placeholder requires a valid v5
companion. Capture normalization permits that placeholder only with a signed,
correctly named v5 companion and verifies suffix/variant consistency.

SUPP envelopes require the pinned FairPlay authority at runtime. File-origin
records are mapped to thin or universal encrypted ranges using absolute file
pages. Legacy hashes bind each complete LC_CODE_SIGNATURE payload; a universal
SUPP hashes concatenated signatures in fat-header order, including unencrypted
slices. Bindings are checked before mutation, with the universal binding also
checked before model resolution/staging. Standalone SUPF envelope trust remains
unverified as in the pinned upstream. New per-image v2 report fields identify
the table variant, signed-envelope verification and signature-binding kind;
`supf_member` retains its name for compatibility when it refers to a SUPP.
These checks are separate from plaintext hash coverage and Apple CMS trust.

Thirty-nine public Go controls reproduce selected members, variants, exact
record hashes, thin/universal mapping and signature-binding verdicts. They cover
conflicting pairs, wrong suffixes, empty placeholders, class precedence,
unauthenticated SUPP, incorrect page coverage and changed signatures. The
test-only exporter is `scripts/reference-current-vectors/key_table_vectors_test.go`:
copy it into the pinned reference's `internal/fairplay`, set an absolute empty
`IPATOOL_PUBLIC_VECTOR_DIR`, and run
`go test ./internal/fairplay -run '^TestRustKeyTablePublicVectors$' -count=1`.
It generates signing keys only in memory and exports public data; regenerated
PKI bytes differ. Production exposes no synthetic-authority override.

A complete synthetic SUPP-backed IPA processes two encrypted pages with full
pre-encryption coverage. Its signed file-origin header record is excluded from
decryption. Tampered signatures preserve the original input and existing output/
report; the production authority rejects the synthetic signer. Existing v3
image controls now carry and check their real synthetic signature binding.
Repeated empty directory markers collapse to one marker; duplicate payload files
and nonempty duplicate directories still fail raw inventory. ZIP64 directory
sizes require explicit unambiguous metadata. Directory-marker metadata follows
the ZIP reader's retained entry, a documented Rust normalization rather than
byte-identical upstream metadata selection.

The native signed isolated GUI read the already authorized sample metadata and
licenses. App identity, executable and both version fields matched, but its Store
authorization differed from the installed app. This exposed a misleading version
error. Preflight now reports enrollment mismatch separately and checks the main
executable's active license, preventing an extension's matching selector from
masking the main application's mismatch. The regression covers both directions
and redacted task errors. Current collection carries the resolved main license
through capture, including a manifest-declared source with a missing adjacent
replica, and reads only that selected SINF rather than unrelated resources.
Legacy explicit collection retains its original selection behavior. No protected SIDB, model or plaintext was read or saved
in that walkthrough, and no helper was registered. This is a negative sample
check, not successful real model recovery.

Final local validation passes 494 library, 45 CLI, 46 desktop and seven helper
tests (592 active; 70 opt-in library tests ignored), formatting, strict default/
GUI/GUI-test all-targets Clippy and Windows GNU all-targets workspace cross-Clippy.
The ARM64 CLI and Developer ID signed debug/release GUI/helper are rebuilt.
Real signed lifecycle, matching-sample recovery and independent reuse remain
required; public fixtures do not close those gates.

## Notarized FairPlay preview acceptance

The release GUI/helper built from `02cb19f` received Apple's accepted notarization
submission `6289cd98-a7f9-4fb4-9993-e7d4cef96821` with zero issues. The service log
lists both executables in the ticket contents. Stapling, ticket validation,
strict deep code-signature verification and Gatekeeper assessment pass;
Gatekeeper identifies the source as `Notarized Developer ID`. An isolated preview
was copied to Applications without replacing an existing app, and its executables
and Info.plist match the accepted source bundle. The copied ticket/signature and
Gatekeeper assessment also pass. Its state stays in the isolated test directory,
not the existing controlled account store.

The installed preview opened natively and rechecked the existing sample. It now
displays `App Store authorization does not match`, with the precise file/account
guidance, instead of suggesting that matching identity/version fields differ.
The failure occurred before requesting the protected snapshot. At that stage the
app remained at First-time preparation with local access unregistered. No system permission
was granted, no protected SIDB was read and no real model/plaintext was saved.

The operator subsequently confirmed the fixed read-only access scope. Clicking
`Allow local access...` submitted registration and the GUI reported that macOS
requires administrator approval. `Open System Settings` opened Login Items with
the preview's own background entry disabled. Enabling that entry produced the
native Touch ID/administrator authentication sheet. The operator completed that
authentication: Login Items now shows the preview's background entry enabled,
and an explicit GUI refresh reports `Local access is approved`. No administrator
credential was entered by the agent. This establishes registration and approval,
not a protected snapshot or successful code-bound exchange. Exchange and removal
remain open.

The same installed preview loaded an existing account from system Keychain
without entering credentials and completed a fresh iOS download to a separate
private output directory. Its independent automatic decryption task correctly
reported no saved model while preserving the completed IPA download. Read-only
comparison found matching app identity, executable/version/build metadata but
different main-license user/key selectors from the installed app. Downloaded
account metadata matches the earlier download; it cannot establish which account
owns the installed app. No account identifiers, selector values or private bytes
were printed. Account alignment is being checked rather than weakening the
preflight or repacking the installed app as substitute acceptance evidence.
No protected snapshot or real model/plaintext has been collected. Real model
generation and independent decryption/reuse remain open. The exact `02cb19f`
platform CI run
[41424032318](https://github.com/everettjf/ipatool-rs/actions/runs/41424032318)
passed all five native jobs: Linux and Windows CLI, Linux and Windows GPUI,
and the macOS GPUI preview. This includes native Windows MSVC desktop fixtures,
strict warnings checks and executable builds. These account-free CI checks are
separate from notarization and do not close the real model or decryption gates.

## Real FairPlay acceptance (2026-11-03)

The operator aligned the Mac App Store installation with the controlled account's
sample IPA. Read-only preflight then confirmed matching app identity, executable,
version/build and main-license authorization. Earlier mismatch observations above
are historical; matching metadata alone was never substituted for authorization.
Testing stayed in an isolated local state directory and no private identifiers,
selectors, package hashes, model bytes or captures were published.

Three real-run compatibility defects were corrected without bypassing validation:

- Native SIDB sources can have writable permissions. The fixed-input helper now
  treats source bytes as untrusted while retaining code/console-user binding,
  trusted ownership, regular-file/no-follow/hard-link checks, 2 MiB bounds and
  before/after stability. It never changes system source permissions. Its private
  output requirements still apply to copied captures.
- Recursive capture creation previously secured only the leaf directory, leaving
  intermediate directories incompatible with the recovery reader. Every new
  component now starts at 0700, with files at 0600. The regression failed before
  the fix and passed afterward.
- Real IPAs contain independent local/central ZIP extras, including Info-ZIP Unix
  fields with 12-byte local and 8-byte central payloads, plus local-only fields.
  The writer no longer requires a prefix relationship. Representable pairs are
  preserved; otherwise it uses validated central metadata for both headers,
  matching Go's archive/zip rewrite behavior. Regression covers encrypted images,
  directories, ordinary resources and tiny files; original inputs are preserved.

Fixed phase/check diagnostics retain no raw error chain in GUI history. The real
first model candidate matched UnfairPlay
`b3a7a432da2047a0d4f1ed5a3152c538a5497183` byte for byte. The reference executable
was used only for offline comparison of the same bounded capture; Rust's GUI and
CLI require no Go, Python or Swift executable for production recovery/decryption.

| Real check | Result |
| --- | --- |
| Native first-time GUI preparation | Approved code-bound snapshot, current recovery, sample processing and private model publication completed. The receipt records verified sample plaintext; model and directory modes are 0600/0700. Temporary capture and sample plaintext were removed. |
| Setup sample | 19 encrypted images / 53,692 pages; complete available pre-encryption hash coverage for every image. All 11,239 output members, in order, matched UnfairPlay byte for byte. |
| Restart and independent reuse | Removed collection access and verified the helper stopped, relaunched, loaded the saved controlled account, and downloaded a different IPA. Automatic model matching/decryption completed without selecting a model or re-enabling collection. |
| Independent IPA | 18 encrypted images / 125,348 pages; complete available plaintext coverage. All 5,307 output members, in order, matched the pinned reference. |
| Independent hash controls | A separate local hash audit checked 107,384 and 250,696 CodeDirectory slots across all 37 images, matching the Rust coverage results. Mutating the final plaintext page was detected for each IPA. |
| Tampered input | Final ciphertext-page mutation failed source page hashes without publishing output/report. Repairing those source hashes still failed the signed SUPF binding. This is distinct from the separate final-plaintext hash audit. |
| Native rejection/preservation | Missing/removed access reported the authorization requirement; mismatched installed app/IPA was rejected before a protected read; cancellation during sample decryption cleaned temporary state without publishing a model. Reusing an existing decrypted output reported a collision and preserved all three original download/output/report digests. Original setup IPAs were unchanged. |
| Regression and build | 497 library, 45 CLI, 8 helper and 46 GUI tests passed (596 active total; 70 opt-in library tests ignored). Default and GUI-test all-target suites, formatting, strict default/GUI/GUI-test Clippy and ARM64 release CLI build passed. |

The core fixes were exercised in the notarized `1e4dc94` preview. Final source
`d6f836f` also corrects the review text to describe actual plaintext coverage;
its Developer ID GUI/helper build passed notarization, stapling, strict deep
signature and Gatekeeper checks. No GUI release was published or PR merged.
The application retains its private saved model and original user artifacts;
comparison-only captures, duplicate models and derived corruption controls are
cleaned after the comparison.

This closes the controlled macOS current-format model/decryption/reuse acceptance,
not arbitrary enrollment or operating-system support. Apple CMS signature trust,
legacy private 26B118 parity, portable live account/private flows, Windows private
ACL support, accessibility, account 2FA/session gates and public GUI distribution
remain separate items in TODO.md.
