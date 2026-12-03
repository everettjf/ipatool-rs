//! TestFlight tester sessions and downloads for enrolled iOS betas.

mod archive;
mod bootstrap;
mod catalog;
mod delivery;

#[cfg(test)]
mod workflow_tests;

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    Method,
    header::{ACCEPT, ACCEPT_LANGUAGE, CONTENT_TYPE, HeaderMap, HeaderValue, USER_AGENT},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use sha2::Sha256;
use url::Url;
use zeroize::{ZeroizeOnDrop, Zeroizing};

use crate::{
    credentials::CredentialStore,
    sap_assets::SapAssetBundle,
    store_agent,
    transport::{DEFAULT_AUTHENTICATION_TIMEOUT, Request, Response, Transport},
};

pub use catalog::{BetaApp, BetaBuild};

const BASE_URL: &str = "https://testflight.apple.com/";
const SESSION_KEY: &str = "testflight-session-v1";
const IOS_MODEL: &str = "iPhone12,1";
// Compatibility parameters for the Apple TestFlight client protocol.
const IOS_AGENT: &str = "Oasis/4.3.0 OasisBuild/659.1 iOS/17.6.1 model/iPhone12,1 hwp/t8030 build/21G101 (6; dt:189) AMS/1 TSE/0";
const DIGEST_SALT: &str = "LWzxL71nAUJTbK9X54DDQU5KC6oTcBFuibEJXIZglPRkhCSmh68PREebiNDZXctOKXpIcOfbnndI2FjMveKfRYOLPfYFRTgua1vg";
const MAX_CONTEXT: usize = 1024 * 1024;
const MAX_RESPONSE: usize = 24 * 1024 * 1024;

#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
#[serde(rename_all = "camelCase")]
struct Session {
    account_id: String,
    session_id: String,
    dsid: String,
    udid: String,
    #[serde(default = "default_device_name")]
    device_name: String,
    #[serde(default = "default_device_model")]
    device_model: String,
    headers: SessionHeaders,
}

#[derive(Deserialize, Serialize, ZeroizeOnDrop)]
struct SessionHeaders {
    #[serde(rename = "X-Apple-AMD-M")]
    machine_id: String,
    #[serde(rename = "X-Apple-Store-Front")]
    storefront: String,
}

#[derive(Serialize)]
pub struct Download {
    pub output: PathBuf,
    pub bundle_identifier: String,
    pub build: BetaBuild,
}

type RequestSender = Box<dyn Fn(Request) -> Result<Response> + Send + Sync>;

pub struct Client {
    send_request: RequestSender,
    session: Session,
}

impl Client {
    pub fn load(store: &dyn CredentialStore) -> Result<Self> {
        Self::load_optional(store)?
            .context("no saved TestFlight session; run testflight auth import")
    }

    pub fn load_optional(store: &dyn CredentialStore) -> Result<Option<Self>> {
        Self::load_with(store, || {
            let transport = Transport::new()?;
            Ok(Box::new(move |request| {
                transport.send_bounded(request, MAX_RESPONSE)
            }))
        })
    }

    fn load_with(
        store: &dyn CredentialStore,
        open_sender: impl FnOnce() -> Result<RequestSender>,
    ) -> Result<Option<Self>> {
        let Some(encoded) = store.get(SESSION_KEY)?.map(Zeroizing::new) else {
            return Ok(None);
        };
        let session = parse_session(&encoded)?;
        Ok(Some(Self {
            send_request: open_sender()?,
            session,
        }))
    }

    /// Stable account identity used to bind desktop jobs without saving tokens.
    pub fn tester_identity(&self) -> String {
        let mut hash = Sha256::new();
        for part in [&self.session.account_id, &self.session.dsid] {
            hash.update((part.len() as u64).to_be_bytes());
            hash.update(part.as_bytes());
        }
        format!("{:x}", hash.finalize())
    }

    /// Accept a saved TestFlight session or exchange an authorized Mac Store session.
    pub fn import(
        store: &dyn CredentialStore,
        context_path: &Path,
        device_profile: Option<&Path>,
    ) -> Result<()> {
        Self::import_with(store, context_path, device_profile, |request| {
            Transport::new()?.send_bounded(request, MAX_RESPONSE)
        })
    }

    fn import_with(
        store: &dyn CredentialStore,
        context_path: &Path,
        device_profile: Option<&Path>,
        send: impl FnOnce(Request) -> Result<Response>,
    ) -> Result<()> {
        let encoded = bootstrap::read_context(context_path)?;
        let context: Value = match device_profile {
            Some(profile) => bootstrap::from_store_plist(
                &encoded,
                &bootstrap::read_context(profile)?,
                time::OffsetDateTime::now_utc().unix_timestamp(),
            )?,
            None => serde_json::from_slice(&encoded).map_err(|_| {
                anyhow!(
                    "invalid TestFlight context JSON; use --device-profile with a Mac Store plist"
                )
            })?,
        };
        let session = if context.get("storeCookies").is_some() {
            exchange(&context, send)?
        } else {
            parse_session(&encoded)?
        };
        let serialized = Zeroizing::new(serde_json::to_vec(&session)?);
        store.set(SESSION_KEY, &serialized)
    }

    pub fn revoke(store: &dyn CredentialStore) -> Result<bool> {
        store.remove(SESSION_KEY)
    }

    pub fn list(&self) -> Result<Vec<BetaApp>> {
        catalog::list(|version, resource, body| self.send(version, resource, body))
    }

    pub fn builds(&self, bundle: &str) -> Result<Vec<BetaBuild>> {
        let app = self.app(bundle)?;
        self.builds_for(&app)
    }

    pub fn download(
        &self,
        bundle: &str,
        build_id: Option<u64>,
        destination: &Path,
    ) -> Result<Download> {
        self.download_with(
            bundle,
            build_id,
            destination,
            |device, dsid| {
                let assets =
                    SapAssetBundle::load_or_download().context("load StoreAgent assets")?;
                store_agent::create_kbsync(&assets, device, dsid)
                    .context("generate TestFlight KBSync")
            },
            crate::download_file::download_apple_asset,
        )
    }

    fn download_with(
        &self,
        bundle: &str,
        build_id: Option<u64>,
        destination: &Path,
        make_kbsync: impl FnOnce(&[u8; 20], u64) -> Result<Vec<u8>>,
        fetch: impl FnOnce(&Url, &Path) -> Result<u64>,
    ) -> Result<Download> {
        use crate::application::operation::{self, Stage};

        ensure!(
            destination.file_name().is_some(),
            "an IPA output file is required"
        );
        match destination.symlink_metadata() {
            Ok(_) => bail!("IPA output already exists"),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context("inspect IPA output path"),
        }
        operation::stage(Stage::Metadata)?;
        let app = self.app(bundle)?;
        let build = self
            .builds_for(&app)?
            .into_iter()
            .find(|build| build_id.is_none_or(|id| id == build.id))
            .context("no matching available iOS TestFlight build")?;
        operation::check()?;
        let device = hardware_id(&self.session.udid)?;
        let dsid = positive_id(&self.session.dsid).context("invalid TestFlight DSID")?;
        let kbsync = make_kbsync(&device, dsid)?;
        ensure!(kbsync.len() == 212, "unexpected TestFlight KBSync size");
        operation::check()?;
        let metadata = self.send(
            2,
            &format!("apps/{}/builds/{}/install", app.id, build.id),
            Some(json!({
                "kbSync": STANDARD.encode(kbsync),
                "udid": self.session.udid,
                "deviceName": self.session.device_name,
                "storefrontId": storefront_id(&self.session.headers.storefront)?,
                "isFromAutoUpdate": false
            })),
        )?;
        delivery::download(&metadata, &device, &app, &build, destination, fetch)?;
        Ok(Download {
            output: destination.to_path_buf(),
            bundle_identifier: app.bundle_identifier,
            build,
        })
    }

    fn app(&self, bundle: &str) -> Result<BetaApp> {
        ensure!(
            !bundle.is_empty() && bundle.len() <= 255,
            "invalid bundle identifier"
        );
        self.list()?
            .into_iter()
            .find(|app| app.bundle_identifier == bundle)
            .context("application is absent from the TestFlight catalog")
    }

    fn builds_for(&self, app: &BetaApp) -> Result<Vec<BetaBuild>> {
        let details = self.send(3, &format!("apps/{}", app.id), None)?;
        catalog::builds(&details, time::OffsetDateTime::now_utc())
    }

    fn send(&self, version: u8, resource: &str, body: Option<Value>) -> Result<Value> {
        crate::application::operation::check()?;
        let request = self.session.request(version, resource, body)?;
        let response =
            (self.send_request)(request).map_err(|_| anyhow!("TestFlight request failed"))?;
        response_data(response)
    }
}

impl Session {
    fn validate(&self) -> Result<()> {
        ensure!(
            !self.account_id.is_empty()
                && self.account_id.len() <= 256
                && self.account_id != "."
                && self.account_id != ".."
                && !self.account_id.chars().any(char::is_control)
                && !self.session_id.is_empty()
                && self.session_id.len() <= 4096
                && !self.device_name.is_empty()
                && self.device_name.len() <= 256
                && !self.device_name.chars().any(char::is_control),
            "invalid TestFlight session fields"
        );
        HeaderValue::from_str(&self.session_id).context("invalid TestFlight session ID")?;
        positive_id(&self.dsid).context("invalid TestFlight DSID")?;
        hardware_id(&self.udid)?;
        self.headers.apply(&mut common_headers())?;
        valid_device_model(&self.device_model)?;
        Ok(())
    }

    fn request(&self, version: u8, resource: &str, body: Option<Value>) -> Result<Request> {
        let (resource, query) = resource.split_once('?').unwrap_or((resource, ""));
        let mut url = Url::parse(BASE_URL)?;
        url.path_segments_mut()
            .map_err(|_| anyhow!("invalid TestFlight base URL"))?
            .clear()
            .push(&format!("v{version}"))
            .push("accounts")
            .push(&self.account_id)
            .extend(resource.split('/'));
        if !query.is_empty() {
            url.set_query(Some(query));
        }
        let mut headers = common_headers();
        self.headers.apply(&mut headers)?;
        headers.insert(USER_AGENT, HeaderValue::from_static(IOS_AGENT));
        for name in ["x-apple-device-model", "x-apple-ta-device"] {
            set_header(&mut headers, name, &self.device_model)?;
        }
        set_header(&mut headers, "x-session-id", &self.session_id)?;
        let request_id = random_uuid()?;
        set_header(&mut headers, "x-request-id", &request_id)?;
        set_header(
            &mut headers,
            "x-session-digest",
            &session_digest(&self.session_id, &request_id, &self.dsid),
        )?;
        request(url, headers, body)
    }
}

impl SessionHeaders {
    fn apply(&self, headers: &mut HeaderMap) -> Result<()> {
        storefront_id(&self.storefront)?;
        set_header(headers, "x-apple-amd-m", &self.machine_id)?;
        set_header(headers, "x-apple-store-front", &self.storefront)?;
        Ok(())
    }
}

fn parse_session(bytes: &[u8]) -> Result<Session> {
    ensure!(
        bytes.len() <= MAX_CONTEXT,
        "TestFlight session exceeds the size limit"
    );
    let session: Session =
        serde_json::from_slice(bytes).map_err(|_| anyhow!("invalid saved TestFlight session"))?;
    session.validate()?;
    Ok(session)
}

fn exchange(context: &Value, send: impl FnOnce(Request) -> Result<Response>) -> Result<Session> {
    let dsid = catalog::text(&context["dsid"]);
    let numeric_dsid = positive_id(&dsid).context("Mac Store context requires a valid DSID")?;
    let udid = catalog::text(&context["udid"]);
    hardware_id(&udid)?;
    let cookies = &context["storeCookies"];
    ensure!(
        cookies
            .as_object()
            .is_some_and(|cookies| !cookies.is_empty()),
        "Mac Store context requires Store cookies"
    );
    let input = &context["headers"];
    ensure!(
        input["X-Apple-TestFlight-iOS"].as_str() == Some("0"),
        "a macOS TestFlight context is required"
    );
    let session_headers: SessionHeaders = serde_json::from_value(input.clone())
        .map_err(|_| anyhow!("Mac Store context requires its machine ID and storefront"))?;
    let mut headers = common_headers();
    session_headers.apply(&mut headers)?;
    for (name, key) in [
        ("user-agent", "User-Agent"),
        ("x-apple-device-model", "X-Apple-Device-Model"),
        ("x-apple-ta-device", "X-Apple-TA-Device"),
        ("x-apple-testflight-ios", "X-Apple-TestFlight-iOS"),
        ("x-apple-rosetta-available", "X-Apple-Rosetta-Available"),
    ] {
        set_header(&mut headers, name, input[key].as_str().unwrap_or_default())?;
    }
    let device_name = context["deviceName"].as_str().unwrap_or("TestFlight");
    let device_model = context["deviceModel"].as_str().unwrap_or(IOS_MODEL);
    valid_device_model(device_model)?;
    ensure!(
        !device_name.is_empty()
            && device_name.len() <= 256
            && !device_name.chars().any(char::is_control),
        "invalid TestFlight device name"
    );
    let body = json!({
        "deviceModel": input["X-Apple-Device-Model"],
        "deviceName": device_name,
        "dsId": numeric_dsid,
        "deviceVendorId": random_uuid()?,
        "storeFrontIdentifier": storefront_id(&session_headers.storefront)?,
        "storeCookies": cookies,
    });
    let url = Url::parse(BASE_URL)?.join("v1/session/authenticate")?;
    let response = send(request(url, headers, Some(body))?)
        .map_err(|_| anyhow!("TestFlight session request failed"))?;
    let data = response_data(response)?;
    let session = Session {
        account_id: catalog::text(&data["accountId"]),
        session_id: catalog::text(&data["sessionId"]),
        dsid,
        udid,
        device_name: device_name.to_owned(),
        device_model: device_model.to_owned(),
        headers: session_headers,
    };
    session.validate()?;
    Ok(session)
}

fn response_data(response: Response) -> Result<Value> {
    match response.status {
        200..=299 => {}
        401 | 403 => bail!(
            "TestFlight rejected the session (HTTP {}); check or replace the imported context",
            response.status
        ),
        status => bail!("TestFlight request failed (HTTP {status})"),
    }
    let mut response: Value = serde_json::from_slice(&response.body)
        .map_err(|_| anyhow!("invalid TestFlight response JSON"))?;
    ensure!(
        matches!(
            response.get("error"),
            None | Some(Value::Null | Value::Bool(false))
        ) && !response["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|message| {
                ["messageType", "type"].iter().any(|key| {
                    message[*key]
                        .as_str()
                        .is_some_and(|kind| kind.eq_ignore_ascii_case("error"))
                })
            }),
        "TestFlight reported an API error"
    );
    Ok(match response.get_mut("data") {
        Some(data) => data.take(),
        None => response,
    })
}

fn common_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    headers.insert(ACCEPT_LANGUAGE, HeaderValue::from_static("en-US"));
    headers
}

fn set_header(headers: &mut HeaderMap, name: &'static str, value: &str) -> Result<()> {
    ensure!(
        !value.is_empty() && value.len() <= 4096,
        "missing or oversized TestFlight header {name}"
    );
    let mut value = HeaderValue::from_str(value)
        .with_context(|| format!("invalid TestFlight header {name}"))?;
    value.set_sensitive(name.starts_with("x-session-") || name == "x-apple-amd-m");
    headers.insert(name, value);
    Ok(())
}

fn request(url: Url, headers: HeaderMap, body: Option<Value>) -> Result<Request> {
    let mut request = Request::get(url);
    request.headers = headers;
    request.no_redirects = true;
    request.timeout = Some(DEFAULT_AUTHENTICATION_TIMEOUT);
    if let Some(body) = body {
        request.method = Method::POST;
        request.body = Some(serde_json::to_vec(&body)?);
    }
    Ok(request)
}

fn hardware_id(udid: &str) -> Result<[u8; 20]> {
    ensure!(
        udid.len() == 40 && udid.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "TestFlight device ID must contain 40 hex digits"
    );
    let mut bytes = [0; 20];
    for (dest, pair) in bytes
        .iter_mut()
        .zip(udid.as_bytes().as_chunks::<2>().0.iter())
    {
        *dest = u8::from_str_radix(std::str::from_utf8(pair)?, 16)?;
    }
    Ok(bytes)
}

fn positive_id(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|id| *id != 0)
}

fn storefront_id(value: &str) -> Result<&str> {
    let (id, _) = value.split_once(',').unwrap_or((value, ""));
    let (country, revision) = id.split_once('-').map_or((id, None), |(a, b)| (a, Some(b)));
    ensure!(
        positive_id(country).is_some() && revision.is_none_or(|value| positive_id(value).is_some()),
        "invalid TestFlight storefront"
    );
    Ok(id)
}

fn default_device_name() -> String {
    "TestFlight".to_owned()
}

fn default_device_model() -> String {
    IOS_MODEL.to_owned()
}

fn valid_device_model(value: &str) -> Result<()> {
    ensure!(
        !value.is_empty() && value.len() <= 128 && !value.chars().any(char::is_control),
        "invalid TestFlight device model"
    );
    Ok(())
}

fn session_digest(session: &str, request: &str, dsid: &str) -> String {
    let mut hash = Sha1::new();
    for part in [session, request, dsid, DIGEST_SALT] {
        hash.update(part);
    }
    format!("{:x}", hash.finalize())
}

fn random_uuid() -> Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).context("generate TestFlight request ID")?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|byte| format!("{byte:02X}")).collect();
    Ok(format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_store_exchange_and_testflight_request_use_separate_credentials() {
        let context = json!({
            "dsid": 42,
            "udid": "000102030405060708090a0b0c0d0e0f10111213",
            "storeCookies": {"test-cookie": "synthetic"},
            "headers": {
                "User-Agent": "TestFlight fixture",
                "X-Apple-AMD-M": "machine-fixture",
                "X-Apple-Store-Front": "143441-1,29",
                "X-Apple-Device-Model": "MacBookPro18,3",
                "X-Apple-TA-Device": "MacBookPro18,3",
                "X-Apple-TestFlight-iOS": "0",
                "X-Apple-Rosetta-Available": "0",
                "Authorization": "must-not-be-forwarded"
            }
        });
        let session = exchange(&context, |request| {
            assert_eq!(request.method, Method::POST);
            assert_eq!(
                request.url.as_str(),
                "https://testflight.apple.com/v1/session/authenticate"
            );
            assert!(request.no_redirects);
            assert!(!request.headers.contains_key("authorization"));
            assert!(!request.headers.contains_key("cookie"));
            let body: Value = serde_json::from_slice(&request.body.unwrap()).unwrap();
            assert_eq!(body["dsId"], 42);
            assert_eq!(body["storeFrontIdentifier"], "143441-1");
            assert_eq!(body["storeCookies"], context["storeCookies"]);
            assert_eq!(body["deviceVendorId"].as_str().unwrap().len(), 36);
            Ok(response(
                200,
                json!({"data": {"accountId": "account/42", "sessionId": "test-session"}}),
            ))
        })
        .unwrap();
        let saved = serde_json::to_vec(&session).unwrap();
        assert!(!String::from_utf8_lossy(&saved).contains("test-cookie"));
        let session = parse_session(&saved).unwrap();
        let request = session
            .request(4, "apps?allDetailsCount=10000", None)
            .unwrap();
        assert_eq!(request.method, Method::GET);
        assert_eq!(
            request.url.as_str(),
            "https://testflight.apple.com/v4/accounts/account%2F42/apps?allDetailsCount=10000"
        );
        assert!(request.no_redirects);
        assert_eq!(request.headers["x-session-id"], "test-session");
        assert!(request.headers["x-session-id"].is_sensitive());
        assert_eq!(
            request.headers["x-session-digest"],
            session_digest(
                "test-session",
                request.headers["x-request-id"].to_str().unwrap(),
                "42"
            )
        );
        assert!(!request.headers.contains_key("cookie"));
        assert!(!request.headers.contains_key("x-apple-testflight-ios"));
    }

    #[test]
    fn session_errors_do_not_return_apple_response_data() {
        for (status, data) in [
            (403, json!({"message":"private-value"})),
            (200, json!({"error":{"detail":"private-value"}})),
            (
                200,
                json!({"messages":[{"messageType":"ERROR","detail":"private-value"}]}),
            ),
        ] {
            let error = response_data(response(status, data)).unwrap_err();
            assert!(!error.to_string().contains("private-value"));
        }
    }

    #[test]
    #[ignore = "requires cached pinned Apple images and Unicorn runtime"]
    fn pinned_store_agent_generates_testflight_kbsync() {
        let assets = SapAssetBundle::load_cached().unwrap();
        let hardware = hardware_id("000102030405060708090a0b0c0d0e0f10111213").unwrap();
        let packet = store_agent::create_kbsync(&assets, &hardware, 42).unwrap();
        assert_eq!(packet.len(), 212);
    }

    fn response(status: u16, body: Value) -> Response {
        Response {
            status,
            body: serde_json::to_vec(&body).unwrap(),
            headers: Default::default(),
            set_cookie_headers: Vec::new(),
            content_length: -1,
        }
    }
}
