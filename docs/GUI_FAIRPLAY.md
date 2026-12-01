# Desktop FairPlay workflows and CLI disposition

The desktop exposes primary workflows through the shared Rust application
layer. It does not invoke the CLI or parse terminal output. This is experimental
research software; prerequisite checks do not authenticate plaintext.
For practical use, prefer the original ipatool and UnfairPlay projects.

## Primary journeys

**Decrypt IPA** in the sidebar opens the offline workflow. The primary action
changes from **Export authorization** to **Choose IPA** to **Decrypt IPA** as
each step completes. Progress, errors, cancellation, and the result appear
on that page. A downloaded IPA carried in from Downloads stays selected while
authorization is being prepared. Downloads keeps the task history.

### Export or import authorization

On an Apple Silicon Mac, sign in to the Mac App Store with the account that
obtained the IPAs. Choose **Decrypt IPA → Export authorization** to
save the Mac's existing current-format FairPlay authorization. Export takes no
app or IPA paths. For protected databases, register **Allow local access** in the
Developer ID signed app, approve it in macOS System Settings, then return and
retry export. The app refreshes the approval status when it regains focus.
Viewing the page does not register the helper or start an export.

If you already have an ipatool-rs authorization export, open **Advanced options**
on the Decrypt IPA page, choose the file, and select **Import
authorization**. Exports are stored in the application's state
directory at `fairplay/authorization.fpauth`. The result can reveal the file in
Finder. Keep it private. The immediate directory and file must be owned by
the current user and use private Unix permissions (0700 / 0600). To update the
saved authorization, move the previous file before exporting or importing again.
Removing access to the helper does not affect offline use of a saved export.

### Advanced sample-based model preparation

**Advanced options → Prepare a model with a sample** follows the setup/reuse pattern in
[UnfairPlay](https://github.com/DrWhax/unfairplay#usage). A model is reusable
FairPlay authorization data, not an AI model or a separate model for each app.
Reuse follows an App Store enrollment; the same Apple ID alone does not prove
that an IPA and model belong together.

1. **Prepare this Mac:** sign in to the Mac App Store with the account that owns
   the IPA, install an offered iPhone/iPad app, and open it once. Download the same
   app/version's personalized IPA. Signing in only inside IPATOOL-RS does not
   prepare the Mac's authorization. Current recovery checks authorization formats,
   the deterministic selected route and the matching sample; account age is not
   a blanket prerequisite or a guarantee of success. Unsupported or ambiguous
   state fails without trying another record. Readable private authorization data
   is required. The local-access card checks the helper status without requesting
   access. A Developer ID signed, notarized bundle on macOS 13 or later offers
   **Allow local access**; approve IPATOOL-RS in System Settings and refresh the
   status. This is a separate read-only helper; the GUI stays unprivileged. Ad hoc
   builds explain that a signed bundle is required.
2. **Choose sample files:** select the installed `.app` and matching IPA. The app
   creates a private disposable working directory automatically. Under Advanced
   options, an existing selector-bound model can instead be imported with a
   matching IPA; import skips collection and does not require an installed app.
   State overrides, interface and build/version remain advanced. **Recovery:
   Current** is the default. Select **Legacy system profile** explicitly to expose
   source/compatibility images, startup profiles, IOKit data and native tracing
   timeout options. A Current failure never triggers Legacy recovery.
   Fresh Current setup checks installed-app bundle identity, executable and both
   version fields against the IPA before requesting a private snapshot. It copies
   only the required fixed SIDB inputs, with existing permissions when possible
   and an already approved helper after a permission failure. It does not copy
   ADI data or require a native recovery image. Manual advanced collection retains
   the legacy collector; it does not automatically register a helper.
   Matching names and versions do not prove matching Store authorization. The
   main executable's active license must match the installed app; an unrelated
   extension cannot stand in for it. A different authorization gets its own
   message before collection. If the App Store account changed, install a test
   app with the account used for the sample, or choose another matching pair.
3. **Review and prepare:** review the selected filenames and explicitly start.
   Fresh setup collects, recovers with the selected engine, validates the
   sample's processing report, and saves the model. Import runs the same sample
   processing/page-hash gate before saving. Merely changing steps never starts
   private work. A model without a binding selector is not eligible for managed
   reuse; the manual expert workflow remains available.

Current recovery normalizes bounded private capture snapshots, rejects duplicate
descriptors and symlinked paths, verifies file hashes and signed SUPF/SUPP
envelopes against the pinned FairPlay authority, and requires one unambiguous
current SIDB database (identical captured copies are allowed). The native current
kernel authenticates its selected license before building a selector-bound model.
It does not execute a native Apple recovery image. The algorithm identity in a
typed model is distinct from a legacy model's source-image hash. The capture
adapter works in private staging, verifies a snapshot of the matching sample IPA,
and publishes the model last. Per-image license association,
SUPF 3/5 and signed SUPP 1/4 selection are connected. Both versions of a class
must agree on page records; a malformed selected class never falls back to the
other class. Legacy signature hashes bind complete slice-relative signatures or,
for a universal SUPP, signatures concatenated in fat-header order. Real
multi-image processing has passed through this sample-based model workflow on the
controlled Apple Silicon host.
The [authorization design](FAIRPLAY_AUTHORIZATION.md) describes the privileged
boundary, packaging requirements, removal and remaining acceptance checks.

The sample gate requires processed encrypted images/pages, zero final cryptids,
exact mutation scope, matching encrypted-source CodeDirectory audits, and all
available pre-encryption page hashes. The latter cover every intersecting hash
slot, including final pages and pages overlapping the restored Mach-O header.
A malformed or mismatching present table rejects publication. Instruction scoring
is no longer a decryption gate. Every encrypted image needs pre-encryption hash
coverage for the aggregate `plaintext_verified` result to be true; older images
without a table remain explicitly unverified. Embedded hash consistency does
**not** establish Apple CMS signature trust. Unsupported samples still fail.
Per-image reports identify the selected key-table variant, signed-envelope check
and legacy signature-binding kind separately from plaintext coverage. The legacy
`supf_member` field also holds a selected SUPP member. SUPF envelopes are not
authenticated by standalone IPA decryption, matching the pinned upstream;
capture preparation authenticates its keyfiles separately. Signed SUPP envelopes
always require the pinned authority. Repeated empty ZIP directory markers are
collapsed to one marker; ordinary duplicate files and nonempty duplicate
directories are rejected. Directory-marker metadata follows the ZIP reader's
retained entry rather than promising byte-identical upstream ZIP metadata.
Original inputs are preserved. Temporary captures and sample plaintext are
removed after normal completion, failure, or cooperative cancellation. A hard
process crash may leave hidden private staging directories; they are ignored,
never activated as models, and never replayed on restart.

### Download and reuse

Each new download captures the Automatic decryption preference when enqueued.
The switch is under **Decrypt IPA → Advanced options** and is on by default.
A successful IPA download queues an independent offline decryption task with
a parent link. Both automatic and manual decryption require the current
`.fpauth` export. Duplicate completion delivery does not create another task.
PKGs and already decrypted results do not trigger it. Cancellation or quitting
suppresses the follow-up. Full task history explains how to retry manually.
Restart restores history for review without inventing or replaying operations.

The downloaded IPA remains a successful, separate artifact even if decryption
cannot run. Missing or mismatched authorization offers **Prepare authorization**
with the target IPA retained for retry. Export still requires the explicit
**Export authorization** action. A completed IPA download offers **Decrypt
IPA...**, which carries the original file to the offline workflow. If automatic
decryption has already produced a file, **View decryption result** opens that
result on the same page.

Matching uses the authorization selectors required by inventoried encrypted
images, not the account display name or application title. Each image uses its
adjacent SINF or an explicit `SC_Info/Manifest.plist` mapping. A missing replica
can use a declared source only when that source is unambiguous; an existing
conflicting replica is rejected. There is no archive-wide first-license fallback.
Unreferenced SINF resources are preserved without selecting models for them.
Every required SINF must authenticate with the saved export. If two databases
authenticate a license with different keys, decryption fails. The app resolves
all active licenses against one authorization snapshot before writing output.
Default outputs are separate `.decrypted.ipa` and `.decrypted.json`
files beside the original. Existing files cause a stop, never replacement.
Custom paths stay under Advanced options. The manual workflow can reveal the
decrypted IPA in Finder. Downloads lists completed tasks and their reports.

### Private saved models

Managed models live in `IPATOOL_STATE_DIR/fairplay-models/<model-sha256>/`.
Directories are mode 0700 and files 0600 on Unix. A model and bounded receipt are
published together from private staging. Reuse rechecks the envelope, SHA-256,
selector, receipt schema and permissions, and rejects symlinked/tampered entries
or conflicting models. Schema-2 receipts distinguish pre-encryption hash coverage
from unavailable plaintext validation. Schema-1 receipts retain their original
structural-check policy and are never upgraded by inventory or reuse. Reports
use `ipatool-fairplay-decryption-v2`, with per-image validation status and
pre-encryption audits; instruction-audit fields were removed. Reports additionally
list each active license, its selected model and logical-key digest, and bind
each image to that license. A multi-license report does not copy one license's
oracle evidence into the aggregate; it retains per-license evidence instead.
The managed sample gate checks these bindings as well as page audits. Receipts are not
cryptographic attestations of Apple signature trust. Model bytes, captures,
sample plaintext, and raw private errors are excluded from preferences/history;
reviewable request paths remain there.

Managed storage/reuse is disabled on Windows until equivalent private ACL support
is implemented. Unix storage is not evidence that collection/recovery works on
arbitrary Linux hosts or macOS builds. Controlled Apple Silicon acceptance is
recorded below; portable private-data parity remains open.

### Expert tools

**Advanced options** retains manual Check files, Collect files, Create model and
Choose model workflows plus access to the private model folder. Inspection explains
prerequisites and never decrypts an IPA. Raw diagnostic details are collapsed and
transient. Explicit output paths, file/directory pickers, artifact handoff and
editable retry remain available. Legacy manual recovery may retain private
intermediates in its explicitly selected output directory after cancellation;
use a new output or inspect it with the CLI checkpoint tools before continuation.

## Command disposition

This inventory was checked against Clap and the locally built CLI's help.
CLI-only entries remain available; their presence does not establish private
data or arbitrary-build parity.

| CLI entry | Desktop disposition |
| --- | --- |
| `fairplay-doctor` | Check files and optional private report. |
| `fairplay-export-auth` | Export on Decrypt IPA. Import a saved export under Advanced options. Use the signed desktop app for protected databases. |
| `fairplay-decrypt` | Saved authorization by default. The CLI accepts an explicit `--auth` export. Choose model under Advanced options retains explicit model decryption. |
| `fairplay-enroll collect` | One-time preparation internally; explicit collection under Advanced options. |
| `fairplay-enroll recover` / `recover-capture` | One-time preparation internally; explicit model creation under Advanced options. |
| `recover-from-account`, `recover-from-sinf-copy` | CLI-only expert checkpoint entry points. |
| `seed-request-checkpoint`, `continue-checkpoint` | CLI-only checkpoint preparation and execution. |
| `export-oracle-model`, `learn-index-domains`, `validate-oracle-model` | CLI-only oracle research and differential analysis; guided recovery retains its required internal checks. |
| `evaluate-state`, `evaluate-frame`, `evaluate-whitebox`, `raw-source` | CLI-only state/frame/kernel evaluation. |
| `recover-state`, `recover-state-checkpoints`, `recover-oracle`, `recover-whitebox` | CLI-only recovery primitives. |
| `build-model`, `build-model-v2-checkpoints`, `build-model-v3`, `build-model-v3-checkpoints` | CLI-only model construction/conversion primitives. |
| Download `--fairplay-capture-dir` and combined download/decrypt flags | CLI-only advanced download options; the ordinary GUI keeps download and subsequent FairPlay processing as separate tasks. Saved advanced request fields are retained during retry. |
| Force, native 26B118 research, skipped differential checks | CLI-only expert policy; the primary GUI retains conservative build/output checks. |
| Startup-candidate exporter in draft PR #6 | Separate unimplemented project gate, not a dependency of this delivery. |

Authorized macOS Apple Silicon setup, real multi-image decryption and automatic
reuse after restart passed on 2026-11-03. The collection helper was removed before
the independent download/reuse check. Both outputs matched pinned UnfairPlay and
passed complete available plaintext page hashes. See the
[real acceptance record](PORTING.md#real-fairplay-acceptance-2026-11-03). Broader
account challenges and Linux/Windows private workflows remain open; synthetic
fixtures and screenshots do not establish those gates. See
[GUI_TEST_MATRIX.md](GUI_TEST_MATRIX.md), [PORTING.md](PORTING.md), and
[TODO.md](TODO.md).


## Moving an existing model to the desktop release

The Homebrew desktop uses normal private application state; local preview bundles
may have selected a different `IPATOOL_STATE_DIR`. Keep the original private state
until migration is verified. In **Prepare a model with a sample**, continue to sample
selection, choose the matching IPA, and expand **Advanced options** to select the
existing model. An installed app and collection permission are not required for
this import. Review the import summary, then choose **Prepare and save model**.
The app validates the sample before saving a private copy and retains the source
model and original IPA. The model result opens the explicit model decryption
tool. New downloads use the current authorization export.

This import path passed with the signed v0.3.0 production bundle and the controlled
real sample on 2026-11-03. Complete available plaintext page hashes passed for
every image; private permissions, original-model equality and temporary cleanup
were checked. The collection helper remained disabled. The managed model is user
state and is never part of the downloadable app or Homebrew package.
