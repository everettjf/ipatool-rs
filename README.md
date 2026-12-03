# ipatool-rs

A native dark desktop and CLI for App Store search, account access, IPA / PKG downloads, and guided FairPlay workflows in Rust.

[![Release](https://img.shields.io/badge/releases-download-178c82?style=flat-square)](https://github.com/everettjf/ipatool-rs/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-487bc4?style=flat-square)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-macOS%20arm64%20%7C%20Linux%20x86__64%20%7C%20Windows%20x86__64-7356a8?style=flat-square)](#platforms)

Built on the work of [ipatool](https://github.com/majd/ipatool), [UnfairPlay](https://github.com/DrWhax/unfairplay), and their contributors. The combined Go project `ipatool-fairplay` is the direct reference for this port. Thank you to the original authors and maintainers.

> **Experimental Rust rewrite.** This project was created to use otherwise-unused Codex quota and explore whether Codex could carry a substantial port through implementation, testing, and release. For practical use, prefer the original projects. Full parity remains under validation; see [known limitations](#known-limitations).

[Install](#install) · [Quick start](#quick-start) · [Commands](#commands) · [Desktop app](#desktop-app-gpui) · [Architecture](#architecture) · [MCP](#mcp) · [Development](#development) · [Documentation](#documentation)

## Features

| Area | Capabilities |
| --- | --- |
| Public catalog | Search applications, look up details, and find the latest external version ID without signing in. |
| Desktop app | Native dark GPUI desktop for public browsing, account interaction, Library, download tasks, and primary FairPlay workflows. Controlled Apple Silicon download, FairPlay setup and automatic reuse passed; other live gates remain. |
| Account and Store | Sign in, inspect or revoke saved credentials, obtain free-app licenses, and query purchases and version metadata. |
| TestFlight (experimental) | Import a tester session, list enrolled betas and available iOS builds, and download an encrypted IPA in the desktop app or CLI. Live account acceptance is pending. |
| Packages | Download entitled IPA or Mac PKG packages, with package metadata and SINF handling. |
| MCP | Expose six App Store tools to compatible clients over standard input and output. |
| FairPlay | Current-format authorization export, offline IPA decryption, diagnostics, and advanced model recovery. A signed Apple Silicon test build exported real authorization and decrypted two existing multi-image IPAs with verified plaintext hashes. |

## Platforms

The following release targets are available:

| Operating system | Architecture | Distribution | Current scope |
| --- | --- | --- | --- |
| macOS | Apple Silicon / arm64 | Homebrew formula (CLI), cask (GUI), `.tar.gz` / `.zip` | Developer ID signed and notarized CLI and desktop; controlled account, download and FairPlay setup/reuse checked. |
| Linux | x86_64 | `.tar.gz` | Experimental; native CI and public catalog checks pass. Real account and package flows remain unverified. |
| Windows | x86_64 | `.zip` | Experimental; native CI and public catalog checks pass. Real account and package flows remain unverified. |

macOS x86_64, Linux ARM64, Windows ARM64, and iOS runtime releases are deferred. The platforms accepted by `--platform` select an App Store offer; they do not expand the host operating systems supported by this release.

## Install

### Desktop on Apple Silicon macOS

```sh
brew tap everettjf/tap
brew install --cask everettjf/tap/ipatool-rs-gui
```

Open **IPATOOL-RS** from Applications. Requires macOS 12 or later; protected
FairPlay export requires macOS 13 or later and explicit administrator approval
when the authorization databases are protected. Open **Decrypt IPA**, export
authorization from the Mac App Store session once, then choose an IPA on the
same page. Later matching IPA downloads can reuse it. Remove collection access
in the app before uninstalling it.

For upgrades, use `brew upgrade --cask everettjf/tap/ipatool-rs-gui`. The CLI and
desktop are installed separately; you can use either or both.

### CLI on Apple Silicon macOS

```sh
brew tap everettjf/tap
brew install everettjf/tap/ipatool-rs
ipatool-rs --version
```

For an existing installation, use `brew upgrade everettjf/tap/ipatool-rs`.

### Release archives

Download the matching archive and its companion `.sha256` file from [GitHub Releases](https://github.com/everettjf/ipatool-rs/releases/latest):

| Platform | Archive |
| --- | --- |
| macOS arm64 desktop | [Latest release](https://github.com/everettjf/ipatool-rs/releases/latest) — choose `*-gui-macos-arm64.zip`, then move `IPATOOL-RS.app` to Applications |
| macOS arm64 CLI | [Latest release](https://github.com/everettjf/ipatool-rs/releases/latest) — choose `*-macos-arm64.tar.gz` |
| Linux x86_64 | [Latest release](https://github.com/everettjf/ipatool-rs/releases/latest) — choose `*-linux-x86_64.tar.gz` |
| Windows x86_64 | [Latest release](https://github.com/everettjf/ipatool-rs/releases/latest) — choose `*-windows-x86_64.zip` |

For CLI archives, verify the checksum, extract the archive, and put the directory containing `ipatool-rs` on your `PATH`. On Windows, the executable is `ipatool-rs.exe`. The installed command is **`ipatool-rs`** and can coexist with the original `ipatool`.

<details>
<summary>Checksum verification</summary>

Run the check from the directory containing both the archive and its checksum file. Keep only the release you want to verify in that directory; the wildcards below match its downloaded filenames.

macOS:

```sh
shasum -a 256 -c ipatool-rs-*-macos-arm64.tar.gz.sha256
```

For the macOS desktop ZIP:

```sh
shasum -a 256 -c ipatool-rs-*-gui-macos-arm64.zip.sha256
```

Linux:

```sh
sha256sum -c ipatool-rs-*-linux-x86_64.tar.gz.sha256
```

Windows PowerShell: compare the resulting hash with the companion `.sha256` file.

```powershell
Get-FileHash .\ipatool-rs-*-windows-x86_64.zip -Algorithm SHA256
```

</details>

## Quick start

All usage examples assume that the installed `ipatool-rs` command is on your `PATH`.

### Search without an account

```sh
ipatool-rs search ScriptWidget --platform macos --country US --limit 5
ipatool-rs lookup --app-id 1555600758 --platform macos --country US
ipatool-rs latest-version-id --app-id 1555600758 --platform macos --country US
```

Public queries default to the US storefront. Use `--country` to select another storefront and `--format json` for machine-readable output. Catalog requests support iPhone, iPad, Apple TV, Apple Watch, macOS, and visionOS offers.

### Sign in and download an owned application

```sh
ipatool-rs auth login
ipatool-rs auth info
ipatool-rs list-purchases --platform macos --max-results 2
ipatool-rs download --app-id 1555600758 --platform macos --output ./ScriptWidget.pkg
```

Enter the Apple ID password and any verification code at the interactive prompts. `purchase` obtains a license for a free application; `download` requires the appropriate account entitlement.

Native Mac applications such as ScriptWidget download as PKGs. A compatible iPhone or iPad application offered on Apple Silicon Mac can return an IPA instead. Use `--platform iphone` to request an iPhone offer when the account is entitled to it. Package format follows the selected Store offer.

### Download an enrolled TestFlight beta (experimental)

Accept the beta invitation in Apple's TestFlight app first. Start with a
private JSON export of your own TestFlight session or Mac Store context, in the
[apple-auth v0.1.3 format](https://github.com/apple-auth/apple-auth/blob/v0.1.3/docs/testflight.md#session-and-commands).
The import saves the TestFlight session in the configured credential store.
Use `--file-keychain` with an isolated `IPATOOL_STATE_DIR` when testing.

The regular App Store sign-in uses a separate session and cannot export a
TestFlight context. If you already have a macOS Accounts Store session and
matching device profile, the desktop accepts the pair directly. To make a
standalone TestFlight JSON file, use the upstream
[session export workflow](https://github.com/apple-auth/apple-auth/blob/v0.1.3/docs/full-docs.md#testflight-profile).
It requires the matching device profile as an input. First-time TestFlight
sign-in from this desktop remains unverified.

```sh
ipatool-rs --file-keychain testflight auth import --context /private/path/tf-session.json
ipatool-rs --file-keychain testflight list
ipatool-rs --file-keychain testflight builds --bundle-identifier com.example.beta
ipatool-rs --file-keychain testflight download --bundle-identifier com.example.beta --output ./beta.ipa
ipatool-rs --file-keychain testflight auth revoke
```

If you have the upstream Mac Store session plist and its matching macOS TestFlight
device profile, pass both directly to the importer.

```sh
ipatool-rs --file-keychain testflight auth import --context /private/path/mac-store.plist \
  --device-profile /private/path/mac-tf-profile.json
```

The download selects the latest available iOS build by default. Pass
`--build-id` to select one listed by `testflight builds`. The resulting
IPA retains its FairPlay content encryption. The current CLI starts with an
existing account context. Keep context files and downloaded packages private.

Open **TestFlight** in the desktop sidebar to load a saved tester session.
For first-time setup, click **Import session** and choose your export. A Mac
Store plist also needs its matching device profile. Selecting the last required
file starts the import and loads the beta list. The desktop opens the build
list automatically when there is one beta. With several betas, select one to
see its builds. Choose **Download IPA**, save to a new file, and follow progress
in **Downloads**.
If the session is saved in the encrypted file store, choose **Use encrypted
file store** and unlock it first. **Remove saved session** clears the local
TestFlight credential. The desktop starts with an existing session export.

### Export FairPlay authorization and decrypt offline

Sign in to the Mac App Store on Apple Silicon with the account that obtained
the IPAs. In **Decrypt IPA**, choose **Export
authorization**. Export needs existing current-format authorization on that Mac.
You can prepare before choosing or downloading an IPA. Protected databases use
the signed desktop app's existing read-only helper and macOS administrator
approval. The GUI stays unprivileged. When export finishes, choose an IPA and
decrypt it on the same page. Progress and results appear there.

From the CLI, use the following commands when the databases are already readable.
If macOS protects them, export in the signed desktop app and use **Show
authorization file** under Advanced options to locate the export.

```sh
ipatool-rs fairplay-export-auth
ipatool-rs fairplay-decrypt --input App.ipa
```

To use a copied export, give its path to `fairplay-decrypt --auth FILE`, or open
**Decrypt IPA → Advanced options** in the desktop app and choose
**Import authorization** after selecting the file. `download
--fairplay-decrypt` uses the same saved authorization by default and accepts
`--fairplay-auth FILE`. The export is private account data in the ipatool-rs
format. Keep it in a directory with mode 0700 and a file with mode 0600.

Decryption checks the active license for every encrypted executable, extension
and framework. The desktop can queue it after a download, or you can choose an
existing IPA. The original IPA is preserved. Reports mark plaintext verified
only when all encrypted images pass complete pre-encryption page-hash checks.
Present, malformed or mismatching tables reject output. Embedded hashes alone
cannot establish Apple CMS signature trust. The new authorization flow has
synthetic verification. Live export and real IPA decryption with the new file
remain to be tested. Offline processing uses macOS or Linux private-file
permissions. See the [FairPlay guide](docs/GUI_FAIRPLAY.md).

## Commands

| Task | Commands |
| --- | --- |
| Search and inspect public catalog entries | `search`, `lookup`, `latest-version-id` |
| Manage saved account credentials | `auth login`, `auth info`, `auth revoke` |
| Obtain a free-app license | `purchase` |
| Query purchases and versions | `list-purchases`, `list-versions`, `get-version-metadata` |
| Download an application package | `download` |
| List and download enrolled iOS TestFlight betas | `testflight auth import/revoke`, `testflight list`, `testflight builds`, `testflight download` |
| Start the MCP server | `mcp` |
| Inspect and process FairPlay data | `fairplay-export-auth`, `fairplay-decrypt`, `fairplay-doctor`, `fairplay-enroll` |
| Generate shell completions | `completion` |

Use `ipatool-rs --help` or a command's `--help` for its available options.

## Architecture

![ipatool-rs architecture: desktop, CLI and MCP share Rust workflows backed by platform services, Apple endpoints and selected guest execution.](docs/images/architecture.png)

The CLI, MCP server, and optional GPUI desktop share Rust application modules. Public catalog queries use the catalog client directly and do not need a saved account or Apple guest execution.

Selected Store and SAP signing paths load pinned Apple framework images and execute ARM64 guest code through Unicorn. Rust supplies the image loaders, execution control, and host-call models. The program does not launch a separate Go, Python, or Swift executable; it still depends on the corresponding Apple guest code and the Unicorn runtime for these paths.

Offline FairPlay decryption uses native current-format SIDB recovery ported from
pinned UnfairPlay. It authenticates the exported databases, then derives and
checks a key for each active IPA license in memory. SUPF variants 3/5 and signed
SUPP variants 1/4 use deterministic class selection, consistent paired tables
and available legacy code-signature bindings. The sample-based model workflow
remains in Advanced options. The explicit `fairplay-enroll recover --engine
legacy` research path uses exact-build `fairplayd` startup profiles.

The editable diagram is available as [SVG](docs/images/architecture.svg). Implementation and parity evidence are recorded in [PORTING.md](docs/PORTING.md).

## Desktop app (GPUI)

![Native dark desktop: public iOS search, region selection and application details.](docs/screenshots/release-desktop.png)

Actual public-catalog capture; no account credentials or private packages are shown.

Install the signed and notarized Apple Silicon app with the [Homebrew cask](#desktop-on-apple-silicon-macos), or build the optional desktop from source:

```sh
cargo run --locked --features gui --bin ipatool-gui
```

The desktop is titled **🦀IPATOOL-RS 🦀** and uses a macOS-inspired graphite dark
palette: neutral gray surfaces, a brighter sidebar and dialogs, gray selections,
and blue primary actions and focus rings. It has a full-height workspace.
Account, settings and sidebar controls sit at the bottom
of the aligned navigation. The account control shows only signed-in status and
the account region, including its tooltip. Narrow or collapsed windows use a
compact icon rail. It supports public search,
lookup by App ID or bundle identifier, six download targets, and a region dropdown
searchable by English name or two-letter code. Every launch starts App Store and
Library with **iOS (iPhone)**, including when an older preference saved another
platform. Other targets remain selectable during the session. Submit the search field
with Enter or Search. Subsequent platform or region changes refresh results
automatically and clear the previous selection while loading. Select a result to
inspect metadata or copy identifiers, JSON, and CLI commands. Queries run in the
background and report loading, empty, and error states.

[Version 0.3.5](https://github.com/everettjf/ipatool-rs/releases/tag/v0.3.5)
adds experimental TestFlight browsing and downloads to the CLI and desktop.
Open TestFlight to load a saved tester session on demand. First-time setup
requires an existing session export. The **Account** dialog shows the
signed-in account's name, Apple Account, and storefront.

[Version 0.3.4](https://github.com/everettjf/ipatool-rs/releases/tag/v0.3.4)
prepares Apple sign-in resources when the desktop sign-in form opens. The form
reports verified resource counts during preparation and shows separate Apple
authentication and verification states. The signed-in account control and
verification dialog keep names and email addresses out of status displays.

[Version 0.3.3](https://github.com/everettjf/ipatool-rs/releases/tag/v0.3.3)
brings one-page offline IPA decryption to the Apple Silicon desktop. Export
existing FairPlay authorization, select an IPA, and decrypt on the same page.
The workflow passed a controlled test with real authorization and existing IPAs.

Version 0.3.1 refreshes public support links, the contact email and project copyright to AtomSprout. Platform and live-validation limitations below remain applicable.

Version 0.3.0 adds a signed, notarized Apple Silicon desktop ZIP and Homebrew
cask alongside the existing CLI distributions. This is an experimental release,
with real controlled macOS account, download and FairPlay setup/reuse acceptance.
The Windows GNU x86_64 GUI
cross-build links successfully on macOS. Native CI also passes GUI builds,
controller fixtures and Clippy on Linux x86_64 and Windows MSVC x86_64.
Interactive Linux/Windows desktop and account checks remain open; CLI release
status is unchanged.
GPUI requires a graphical desktop and graphics support; macOS builds need Xcode
with the Metal compiler tools. See the pinned [GPUI crate](https://docs.rs/crate/gpui/0.2.2)
for platform dependencies.

The desktop also exposes login/verification and file-store unlock,
purchase history, version selection, background downloads, and FairPlay
inspection/collection/recovery/model decryption through shared Rust application
workflows. Browsing does not open credential storage. Account access starts only
through an explicit account/download action; downloads check the account's
storefront and entitlement. The download dialog allows changing the target
platform and explains when the browsing region differs from the account region.
Signing in or loading a saved account defaults browsing to that account's region,
including when its identity or storefront changes. You can still select another
region; the catalog and download sheet then warn that some applications may be
unavailable to download. The catalog offers a return-to-account-region action.
Same-account reauthentication preserves a manual browsing override.
Browsing another region does not change the Apple account's storefront. A catalog
miss during download preflight reports the account region before any package
transfer starts. Task history contains request metadata and artifact
paths, without credentials or signed download URLs. Interrupted tasks require
explicit review and retry. See [current evidence and remaining gates](docs/PORTING.md#shared-cli--gpui-implementation-in-progress-2026-10-28).

For a locally signed Apple Silicon application bundle, use
`scripts/build-gui-macos.sh` (or `--debug`). The generated `.app` is ad hoc signed,
not notarized or published by default. An explicitly Developer ID signed preview
has passed notarization and controlled macOS account/FairPlay acceptance. Public
desktop packages use Developer ID signing and stapled notarization tickets; the
remaining account/platform gates stay open.
Building without `--features gui` keeps the CLI-only build;
plain `cargo run` still selects `ipatool`.

[Native screenshots](docs/screenshots/README.md) include public browsing and
separately labeled synthetic account/task walkthroughs. The optional
[fixture preview](docs/GUI_FIXTURE_PREVIEW.md) supports repeatable interaction
testing without an Apple account; its simulated results are not live validation.

## Credentials and local state

| Host | Default credential store |
| --- | --- |
| macOS | Apple Keychain; interactive commands may request authorization. |
| Linux | Secret Service when available, with encrypted file storage as a fallback. |
| Windows | Encrypted file storage. |

Use `--file-keychain` to select encrypted file storage explicitly:

```sh
ipatool-rs --file-keychain auth login
```

The file store prompts for a separate passphrase. `IPATOOL_STATE_DIR` can select an absolute private directory for isolated account state and cookies. Keep credentials, cookies, downloaded packages, and private captures outside the repository.

`--non-interactive` disables terminal prompts and Keychain authorization dialogs. A command that needs approval or missing credentials returns an error so an unattended client can handle it.

## MCP

Start the stdio server with:

```sh
ipatool-rs mcp --non-interactive
```

A typical client configuration is:

```json
{
  "mcpServers": {
    "ipatool-rs": {
      "command": "ipatool-rs",
      "args": ["mcp", "--non-interactive"]
    }
  }
}
```

Use an absolute executable path if the client does not inherit your shell's `PATH`.

Available tools: `search_apps`, `list_purchases`, `list_app_versions`, `get_version_metadata`, `purchase_app`, and `download_app`. Public search does not require an account; authenticated tools use saved account state.

<details>
<summary>Encrypted file storage with MCP</summary>

MCP uses standard input for its protocol, so it cannot prompt for the file-store passphrase. Supply `--keychain-passphrase-file /absolute/private/path` with the MCP command. On macOS and Linux, restrict the file to its owner with mode `0600`. Remove the file after use and keep both Apple ID passwords and file-store passphrases out of process arguments and client configuration files.

</details>

## Known limitations

- Linux and Windows real-account login, credential-store migration, and package workflows have not been validated end to end.
- macOS still needs a real 2FA challenge, successful expired-token recovery, and complete interactive default-Keychain login and revoke checks. Some authenticated MCP paths also remain unverified.
- On the controlled Apple Silicon host, the signed desktop exported authorization without an installed app or sample IPA. The same export decrypted two existing IPAs after helper access was removed. Broader enrollment formats, portable private flows, and legacy private-data parity remain open.
- Automatic generation of a new FairPlay startup profile during collection is not implemented in the release.

See [TODO.md](docs/TODO.md) for actionable remaining work and [PORTING.md](docs/PORTING.md) for the evidence behind each status. The release version does not imply full parity with the reference projects.

## Development

Use the stable Rust toolchain with `rustfmt` and `clippy`. Run the repository checks before submitting Rust changes:

```sh
cargo fmt --check
cargo test --all-targets --quiet
cargo clippy --all-targets -- -D warnings
```

Some checks require cached Apple framework images or explicitly supplied private data. See the [porting record](docs/PORTING.md) for their prerequisites.

### Build for Apple Silicon macOS

```sh
scripts/build-macos.sh --arm64
```

The script writes an ad hoc signed `target/release/ipatool-macos-arm64`. To install a local development build under the usual command name:

```sh
mkdir -p "$HOME/.local/bin"
install -m 755 target/release/ipatool-macos-arm64 "$HOME/.local/bin/ipatool-rs"
export PATH="$HOME/.local/bin:$PATH"
ipatool-rs --version
```

Add the `PATH` setting to your shell configuration if needed. This development signature is ad hoc; signed and notarized release packaging follows [RELEASING.md](docs/RELEASING.md).

### Native Linux and Windows builds

```sh
cargo build --release --locked
```

Cargo's internal binary name is `ipatool` (`ipatool.exe` on Windows). Release packaging installs it as `ipatool-rs` (`ipatool-rs.exe`). Use the installed name for the usage examples above.

## Documentation

| Document | Contents |
| --- | --- |
| [PORTING.md](docs/PORTING.md) | Reference parity, implementation notes, and verification evidence. |
| [TODO.md](docs/TODO.md) | Remaining validation and implementation work. |
| [RELEASING.md](docs/RELEASING.md) | Packaging, signing, notarization, CI releases, and Homebrew updates. |
| [STARTUP_PROFILE_EXPORT.md](docs/STARTUP_PROFILE_EXPORT.md) | Design for the unfinished startup-profile export feature. |

[Project website](https://asp.run/ipatool-rs/) · [Releases](https://github.com/everettjf/ipatool-rs/releases) · [Issues](https://github.com/everettjf/ipatool-rs/issues)

## License and attribution

The project is distributed under the [MIT License](LICENSE), matching [ipatool](https://github.com/majd/ipatool) and [UnfairPlay](https://github.com/DrWhax/unfairplay). The adapted DarkPhoenix recovery component retains its Apache-2.0 license and attribution; see [NOTICE](NOTICE) and [LICENSE-DARKPHOENIX.txt](licenses/LICENSE-DARKPHOENIX.txt).
