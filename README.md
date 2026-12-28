# ipatool-rs

Search the App Store, browse your purchases, and download IPA or PKG files on **Apple Silicon Macs**. Choose a native desktop app, a CLI, or both. The CLI also serves six App Store tools over MCP.

[![Release](https://img.shields.io/github/v/release/everettjf/ipatool-rs?style=flat-square)](https://github.com/everettjf/ipatool-rs/releases/latest)
[![macOS](https://img.shields.io/badge/macOS-Apple%20Silicon-7356a8?style=flat-square)](#install)
[![License](https://img.shields.io/badge/license-MIT-487bc4?style=flat-square)](LICENSE)

[Install](#install) · [Quick start](#quick-start) · [FairPlay](#fairplay) · [Commands](#commands) · [MCP](#mcp) · [Development](#development)

> **Experimental Rust rewrite.** This project started as a way to use otherwise-unused Codex quota and test whether Codex could carry a substantial port of the Go project `ipatool-fairplay` through release. For practical use, we recommend the original [ipatool](https://github.com/majd/ipatool) and [UnfairPlay](https://github.com/DrWhax/unfairplay). See [known limitations](#known-limitations) for what remains unverified.

![The desktop app showing public US App Store results for ScriptWidget and the selected app’s details](docs/screenshots/release-desktop.png)

## Install

Releases support **macOS on Apple Silicon only**. The desktop app requires macOS 12 or later. Exporting protected FairPlay authorization requires macOS 13 or later and administrator approval.

### Desktop app

```sh
brew tap everettjf/tap
brew install --cask everettjf/tap/ipatool-rs-gui
```

Open **IPATOOL-RS** from Applications. In **Explore**, search for `ScriptWidget` and select a result to see its details or copy a CLI command. You can browse without signing in.

### CLI

```sh
brew tap everettjf/tap
brew install everettjf/tap/ipatool-rs
ipatool-rs --version
```

The installed command is `ipatool-rs`, so you can keep the original `ipatool` installed.

<details>
<summary>Upgrade with Homebrew</summary>

Run the command for each component you installed.

```sh
brew upgrade --cask everettjf/tap/ipatool-rs-gui
brew upgrade everettjf/tap/ipatool-rs
```

</details>

<details>
<summary>Install from GitHub Releases without Homebrew</summary>

Download the signed, notarized archive and its matching `.sha256` file from the [latest release](https://github.com/everettjf/ipatool-rs/releases/latest). Run the matching check in the download directory before extracting.

| Component | Verify the download | After extraction |
| --- | --- | --- |
| Desktop ZIP | `shasum -a 256 -c ipatool-rs-*-gui-macos-arm64.zip.sha256` | Move `IPATOOL-RS.app` to Applications. |
| CLI tarball | `shasum -a 256 -c ipatool-rs-*-macos-arm64.tar.gz.sha256` | Put `ipatool-rs` in a directory on your `PATH`. |

</details>

## Quick start

### Search without signing in

```sh
ipatool-rs search ScriptWidget --platform macos --country US --limit 5
ipatool-rs lookup --app-id 1555600758 --platform macos --country US
ipatool-rs latest-version-id --app-id 1555600758 --platform macos --country US
```

The first command returns matching apps. Use the numeric ID from a result to look up that app or get its latest external version ID. Add `--format json` for scripts.

- **Storefront** — Public CLI queries default to the US. Changing `--country` lets you browse another region. Downloads still use your account’s storefront.
- **Platform** — `--platform` selects the App Store offer. Use `macos` for the Mac version or `iphone` for the iPhone version. The desktop starts with iPhone selected in both **Explore** and **Library**.

### Download an app you own

In the desktop app, sign in and open **Library** to choose a purchase and version. Check the target platform in the download dialog before starting the transfer.

For the CLI, enter your Apple ID password and any verification code at the prompts.

```sh
ipatool-rs auth login
ipatool-rs auth info
ipatool-rs list-purchases --platform macos --max-results 2
```

If your account owns ScriptWidget for Mac, download it with the same app ID used above.

```sh
ipatool-rs download --app-id 1555600758 --platform macos --output ./ScriptWidget.pkg
```

**Why did I get a PKG?** Native Mac apps such as ScriptWidget download as PKGs. Compatible iPhone and iPad apps offered on Apple Silicon can download as IPAs. The Store offer determines the package format. Your account needs a license for that offer. Use `purchase` to obtain a free app license.

## FairPlay

To decrypt an IPA offline, you need matching FairPlay authorization. Sign in to the **Mac App Store** with the account that obtained the IPA. The Mac must already have current-format authorization for that account.

1. Open **Decrypt IPA → Export authorization** in the signed desktop app. You can export before choosing an IPA.
2. If macOS protects the databases, approve the read-only helper when prompted. The desktop app itself runs without elevated privileges.
3. Choose an IPA on the same page and select **Decrypt IPA**. The app preserves the original file. You can reuse the saved authorization for other matching IPAs.

When the databases are already readable, you can export from the CLI. If you exported in the desktop app, skip the first command.

```sh
ipatool-rs fairplay-export-auth
ipatool-rs fairplay-decrypt --input App.ipa
```

**Keep `.fpauth` files private.** They contain account data. Use mode `0700` for the containing directory and `0600` for the file. Remove collection access in the app before uninstalling it.

<details>
<summary>Use an existing export or decrypt after downloading</summary>

In **Decrypt IPA → Advanced options**, choose **Show authorization file** to locate an export or **Import authorization** to use a copy. The CLI accepts an explicit path.

```sh
ipatool-rs fairplay-decrypt --input App.ipa --auth /path/to/authorization.fpauth
```

Add `--fairplay-decrypt` to a `download` command to use the saved authorization automatically. Use `--fairplay-auth FILE` to select another export.

The report marks plaintext as verified only when all encrypted images pass complete pre-encryption page-hash checks. These checks alone cannot establish Apple CMS signature trust. See the [FairPlay guide](docs/GUI_FAIRPLAY.md) for diagnostics and advanced recovery.

</details>

### Carryseed integration

Carryseed's optional Mac-side App Store window uses the CLI without sharing account credentials.
`ipatool-rs integration-info` returns a JSON protocol version and capabilities. The window uses
`integration-search` for public results with artwork URLs and `--format json` for account status
and downloads. `--format json auth info` includes the account storefront's two-letter `country`
when it can be resolved. Browsing another catalog does not change that account region; clients
should allow cross-region search but restrict downloads to the account region. Add `--events-json` to `download` to
receive newline-delimited progress events on stderr; the final download result remains a single
JSON object on stdout. Each event has `event`, `stage`, `completed`, and optional `total` fields.
Applications should treat other stderr lines as diagnostics, not as protocol events.

When macOS protects the authorization databases, use the signed IPATOOL-RS desktop app for the
one-time approval and export. The CLI subsequently uses that saved private authorization without
requiring the user to select an export file in Carryseed. Carryseed installs an IPA only when the
decryption report says `plaintext_verified: true`.

## Commands

| Task | Commands |
| --- | --- |
| Browse the public catalog | `search`, `lookup`, `latest-version-id` |
| Manage saved credentials | `auth login`, `auth info`, `auth revoke` |
| Obtain a free app license | `purchase` |
| Browse purchases and versions | `list-purchases`, `list-versions`, `get-version-metadata` |
| Download a package | `download` |
| Export authorization, decrypt or diagnose an IPA | `fairplay-export-auth`, `fairplay-decrypt`, `fairplay-doctor`, `fairplay-enroll` |
| Start the MCP server or generate shell completions | `mcp`, `completion` |

Run `ipatool-rs --help` for the full list or `ipatool-rs download --help` for options specific to a command.

## Credentials and local state

The CLI uses macOS Keychain by default. To use encrypted file storage, run `ipatool-rs --file-keychain auth login` and enter a separate passphrase when prompted. Use the same storage option for subsequent account commands.

Set `IPATOOL_STATE_DIR` to an absolute private directory to isolate account state and cookies. Keep credentials, cookies, downloaded packages and private captures outside the repository.

## MCP

To start the server over standard input and output, run `ipatool-rs mcp --non-interactive`. To let an MCP client launch it, add this configuration.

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

Use the absolute executable path if the client cannot find `ipatool-rs` on its `PATH`.

- **Public** — `search_apps`
- **Saved account required** — `list_purchases`, `list_app_versions`, `get_version_metadata`, `purchase_app`, `download_app`

Non-interactive mode disables terminal prompts and Keychain approval dialogs. Sign in before using account tools. For encrypted file storage, pass `--keychain-passphrase-file /absolute/private/path` in the server arguments. Restrict the file to mode `0600` and remove it after use. Keep passwords and passphrases out of arguments and client configuration.

## Known limitations

A controlled Apple Silicon test covered account access, downloads and a real authorization export. After helper access was removed, the desktop and CLI used the same export to decrypt two existing IPAs. Both outputs passed the available plaintext page-hash and ZIP integrity checks.

Real two-factor challenges, expired-session recovery, the full interactive Keychain login and revoke flow, and some authenticated MCP operations still need verification. FairPlay coverage depends on the authorization format and macOS build. See the [test evidence](docs/PORTING.md) and [remaining work](docs/TODO.md).

## Development

Use stable Rust with `rustfmt` and `clippy`. Desktop builds also require Xcode and the Metal compiler tools.

```sh
scripts/build-macos.sh --arm64
target/release/ipatool-macos-arm64 --version
```

For the desktop, run `cargo run --locked --features gui --bin ipatool-gui` or build a local app bundle with `scripts/build-gui-macos.sh`. Local builds use ad hoc signing by default. See [release packaging](docs/RELEASING.md) for signing and notarization.

```sh
cargo fmt --check
cargo test --all-targets --quiet
cargo clippy --all-targets -- -D warnings
```

Some tests require cached Apple framework images or private fixtures. The [desktop fixture preview](docs/GUI_FIXTURE_PREVIEW.md) lets you exercise the interface without an Apple account.

### Architecture

The CLI, MCP server and GPUI desktop share Rust workflows. Public searches use the catalog client directly. Selected Store and SAP operations execute pinned Apple framework code through Unicorn. Rust manages the guest runtime without a separate Swift executable.

![Shared Rust workflows, Apple services and guest execution](docs/images/architecture.png)

[Editable diagram](docs/images/architecture.svg) · [Desktop screenshots](docs/screenshots/README.md) · [Implementation notes](docs/PORTING.md)

## License and attribution

Released under the [MIT License](LICENSE). Thanks to the authors and contributors of [ipatool](https://github.com/majd/ipatool), [UnfairPlay](https://github.com/DrWhax/unfairplay) and the combined Go reference project `ipatool-fairplay`. The adapted DarkPhoenix recovery component retains its [Apache 2.0 license](licenses/LICENSE-DARKPHOENIX.txt) and [attribution](NOTICE).

[Website](https://asp.run/ipatool-rs/) · [Releases](https://github.com/everettjf/ipatool-rs/releases) · [Issues](https://github.com/everettjf/ipatool-rs/issues)
