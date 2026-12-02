//! Read an authorized macOS Store session and its matching TestFlight profile.

use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

use anyhow::{Context, Result, anyhow, ensure};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use zeroize::Zeroizing;

use super::{MAX_CONTEXT, hardware_id, positive_id, storefront_id};

#[derive(Deserialize)]
struct SavedStore {
    kind: String,
    version: u32,
    protocol: String,
    machine_id: String,
    storefront: String,
    account: StoreAccount,
    cookies: Vec<StoreCookie>,
}

#[derive(Deserialize)]
struct StoreAccount {
    #[serde(rename = "dsPersonId")]
    dsid: StoreDsid,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum StoreDsid {
    Text(String),
    Integer(u64),
}

#[derive(Deserialize)]
struct StoreCookie {
    name: String,
    value: String,
    domain: String,
    path: String,
    host_only: bool,
    expires: i64,
}

#[derive(Deserialize)]
struct DeviceProfile {
    udid: String,
    headers: Map<String, Value>,
}

pub(super) fn read_context(path: &Path) -> Result<Zeroizing<Vec<u8>>> {
    let metadata = path
        .metadata()
        .context("inspect the private TestFlight input")?;
    ensure!(
        metadata.is_file(),
        "TestFlight input must be a regular file"
    );
    ensure!(
        metadata.len() <= MAX_CONTEXT as u64,
        "TestFlight input exceeds the size limit"
    );
    let file = File::open(path).context("open the private TestFlight input")?;
    ensure!(
        file.metadata()?.is_file(),
        "TestFlight input must be a regular file"
    );
    let mut encoded = Zeroizing::new(Vec::new());
    file.take(MAX_CONTEXT as u64 + 1)
        .read_to_end(&mut encoded)?;
    ensure!(
        encoded.len() <= MAX_CONTEXT,
        "TestFlight input exceeds the size limit"
    );
    Ok(encoded)
}

/// Use only the unexpired domain cookies and identity fields carried by the Mac
/// Store session. The device profile supplies the matching hardware and public
/// client headers.
pub(super) fn from_store_plist(encoded: &[u8], profile: &[u8], now: i64) -> Result<Value> {
    let saved: SavedStore =
        plist::from_bytes(encoded).map_err(|_| anyhow!("invalid Mac Store session plist"))?;
    ensure!(
        saved.kind == "apple-auth-store"
            && saved.version == 1
            && saved.protocol == "macos-accounts",
        "a version 1 macOS Accounts Store session is required"
    );
    let mut profile: DeviceProfile = serde_json::from_slice(profile)
        .map_err(|_| anyhow!("invalid macOS TestFlight device profile"))?;
    hardware_id(&profile.udid)?;
    storefront_id(&saved.storefront)?;
    let dsid = match saved.account.dsid {
        StoreDsid::Text(text) => text,
        StoreDsid::Integer(value) => value.to_string(),
    };
    ensure!(positive_id(&dsid).is_some(), "invalid Mac Store account ID");
    let mut cookies = BTreeMap::new();
    for cookie in saved.cookies {
        if cookie.domain == "apple.com"
            && cookie.path == "/"
            && !cookie.host_only
            && (cookie.expires == 0 || cookie.expires > now)
        {
            ensure!(
                !cookie.name.is_empty()
                    && !cookie.name.chars().any(char::is_control)
                    && !cookie.value.chars().any(char::is_control),
                "invalid Mac Store cookie"
            );
            cookies.insert(cookie.name, cookie.value);
        }
    }
    ensure!(
        !cookies.is_empty(),
        "Mac Store session has no unexpired root Apple cookies"
    );
    profile
        .headers
        .insert("X-Apple-AMD-M".into(), Value::String(saved.machine_id));
    profile.headers.insert(
        "X-Apple-Store-Front".into(),
        Value::String(saved.storefront),
    );
    Ok(json!({
        "dsid": dsid,
        "udid": profile.udid,
        "storeCookies": cookies,
        "headers": profile.headers,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile() -> Vec<u8> {
        serde_json::to_vec(&json!({
            "udid": "000102030405060708090a0b0c0d0e0f10111213",
            "headers": {
                "User-Agent": "Fixture",
                "X-Apple-TestFlight-iOS": "0",
                "X-Apple-AMD-M": "superseded"
            }
        }))
        .unwrap()
    }

    fn cookie(name: &str, domain: &str, path: &str, host_only: bool, expires: i64) -> Value {
        json!({
            "name": name,
            "value": "synthetic",
            "domain": domain,
            "path": path,
            "host_only": host_only,
            "expires": expires,
        })
    }

    fn saved(protocol: &str, cookies: Vec<Value>) -> Value {
        json!({
            "kind": "apple-auth-store",
            "version": 1,
            "protocol": protocol,
            "machine_id": "mac-store-machine",
            "storefront": "143441-1,29",
            "account": {"dsPersonId": 42, "passwordToken": "local-only"},
            "cookies": cookies
        })
    }

    #[test]
    fn combines_store_session_and_matching_profile_in_both_plist_formats() {
        let input = saved(
            "macos-accounts",
            vec![
                cookie("session", "apple.com", "/", false, 0),
                cookie("current", "apple.com", "/", false, 101),
                cookie("expired", "apple.com", "/", false, 100),
                cookie("foreign", "example.com", "/", false, 0),
                cookie("sibling", "itunes.apple.com", "/", false, 0),
                cookie("host", "apple.com", "/", true, 0),
                cookie("path", "apple.com", "/store", false, 0),
            ],
        );
        let mut binary = Vec::new();
        plist::to_writer_binary(&mut binary, &input).unwrap();
        let mut xml = Vec::new();
        plist::to_writer_xml(&mut xml, &input).unwrap();
        for encoded in [binary, xml] {
            let context = from_store_plist(&encoded, &profile(), 100).unwrap();
            assert_eq!(context["dsid"], "42");
            assert_eq!(
                context["storeCookies"],
                json!({"session":"synthetic", "current":"synthetic"})
            );
            assert_eq!(context["headers"]["X-Apple-AMD-M"], "mac-store-machine");
            assert_eq!(context["headers"]["X-Apple-Store-Front"], "143441-1,29");
            assert!(!context.to_string().contains("local-only"));
        }
    }

    #[test]
    fn rejects_other_protocols_and_sessions_with_no_current_root_cookies() {
        for (protocol, expires, expected) in [
            ("configurator", 0, "macOS Accounts"),
            ("macos-accounts", 99, "unexpired root Apple cookies"),
        ] {
            let input = saved(
                protocol,
                vec![cookie("session", "apple.com", "/", false, expires)],
            );
            let mut encoded = Vec::new();
            plist::to_writer_binary(&mut encoded, &input).unwrap();
            assert!(
                from_store_plist(&encoded, &profile(), 100)
                    .unwrap_err()
                    .to_string()
                    .contains(expected)
            );
        }
    }
}
