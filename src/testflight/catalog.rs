use std::collections::{BTreeMap, BTreeSet};

use anyhow::{Result, bail, ensure};
use serde::Serialize;
use serde_json::{Value, json};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use super::positive_id;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BetaApp {
    pub id: u64,
    pub bundle_identifier: String,
    pub name: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct BetaBuild {
    pub id: u64,
    pub version: Option<String>,
    pub build_number: Option<String>,
    pub expires_at: Option<String>,
}

pub(super) fn list(
    mut send: impl FnMut(u8, &str, Option<Value>) -> Result<Value>,
) -> Result<Vec<BetaApp>> {
    let catalog = send(4, "apps?allDetailsCount=10000", None)?;
    ensure!(
        catalog.is_array() || catalog.is_object(),
        "invalid TestFlight catalog"
    );
    let mut apps = BTreeMap::new();
    let mut outlines = BTreeMap::new();
    visit(&catalog, &mut |item| {
        if let Some(app) = app(item) {
            apps.insert(app.id, app);
        } else if let Some(id) = positive_id(&text(&item["appId"])) {
            outlines.insert(id, item["appId"].clone());
        }
    })?;
    outlines.retain(|id, _| !apps.contains_key(id));
    let outlines: Vec<_> = outlines
        .into_values()
        .map(|id| json!({"appId": id}))
        .collect();
    for batch in outlines.chunks(25) {
        let details = send(4, "appDetails", Some(json!({"apps": batch})))?;
        visit(&details, &mut |item| {
            if let Some(app) = app(item) {
                apps.insert(app.id, app);
            }
        })?;
    }
    Ok(apps.into_values().collect())
}

fn app(item: &Value) -> Option<BetaApp> {
    let bundle_identifier = field(item, &["bundleId", "bundleIdentifier"])?;
    if bundle_identifier.len() > 255
        || !bundle_identifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
    {
        return None;
    }
    let id = ["appAdamId", "adamId", "appId"]
        .iter()
        .find_map(|key| positive_id(&text(&item[*key])))?;
    Some(BetaApp {
        id,
        bundle_identifier,
        name: field(item, &["name", "appName", "displayName"]),
    })
}

pub(super) fn builds(data: &Value, now: OffsetDateTime) -> Result<Vec<BetaBuild>> {
    ensure!(
        data.is_object() || data.is_array(),
        "invalid TestFlight build details"
    );
    let mut expired = BTreeSet::new();
    let mut builds = BTreeMap::new();
    visit(data, &mut |item| {
        let Some(build) = build(item) else {
            return;
        };
        if ["expired", "isExpired", "launchProhibited"]
            .iter()
            .any(|key| item[*key].as_bool() == Some(true))
            || field(item, &["manuallyExpiredDate"]).is_some()
            || build.expires_at.as_deref().is_some_and(|value| {
                OffsetDateTime::parse(value, &Rfc3339).is_ok_and(|date| date <= now)
            })
        {
            expired.insert(build.id);
        } else {
            builds.entry(build.id).or_insert(build);
        }
    })?;
    builds.retain(|id, _| !expired.contains(id));
    Ok(builds.into_values().rev().collect())
}

fn build(item: &Value) -> Option<BetaBuild> {
    let platform = text(&item["platform"]);
    if !matches!(
        platform.to_ascii_lowercase().as_str(),
        "" | "ios" | "iphoneos" | "1"
    ) {
        return None;
    }
    let version = field(item, &["cfBundleShortVersion", "version"]);
    let build_number = field(item, &["cfBundleVersion", "buildVersion"]);
    let id = field(item, &["buildId", "buildID"])
        .or_else(|| {
            (item.get("cfBundleShortVersion").is_some() || build_number.is_some())
                .then(|| text(&item["id"]))
        })
        .and_then(|id| positive_id(&id))?;
    Some(BetaBuild {
        id,
        version,
        build_number,
        expires_at: field(item, &["expiration", "expirationDate"]),
    })
}

fn visit(value: &Value, callback: &mut impl FnMut(&Value)) -> Result<()> {
    fn visit_at(value: &Value, depth: u8, callback: &mut impl FnMut(&Value)) -> Result<()> {
        if depth == 64 {
            bail!("TestFlight response is too deeply nested");
        }
        match value {
            Value::Object(values) => {
                callback(value);
                for child in values.values() {
                    visit_at(child, depth + 1, callback)?;
                }
            }
            Value::Array(values) => {
                for child in values {
                    visit_at(child, depth + 1, callback)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    visit_at(value, 0, callback)
}

fn field(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        let text = text(&value[*key]);
        (!text.is_empty() && text.len() <= 1024 && !text.chars().any(char::is_control))
            .then_some(text)
    })
}

pub(super) fn text(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(value) if value.is_i64() || value.is_u64() => value.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_batches_outlines_and_uses_only_public_fields() {
        let outlines: Vec<_> = (1..=27).map(|id| json!({"appId": id})).collect();
        let mut batches = Vec::new();
        let apps = list(|version, resource, body| {
            assert_eq!(version, 4);
            match resource {
                "apps?allDetailsCount=10000" => Ok(json!({
                    "apps": outlines,
                    "full": {"appAdamId":"27","bundleId":"com.example.full","sessionId":"private"}
                })),
                "appDetails" => {
                    let body = body.unwrap();
                    let batch = body["apps"].as_array().unwrap();
                    batches.push(batch.len());
                    Ok(Value::Array(batch.iter().map(|item| {
                        let id = item["appId"].as_u64().unwrap();
                        json!({"appId":id,"bundleIdentifier":format!("com.example.beta{id}")})
                    }).collect()))
                }
                _ => panic!("unexpected resource"),
            }
        })
        .unwrap();
        assert_eq!(batches, [25, 1]);
        assert_eq!(apps.len(), 27);
        assert_eq!(apps[26].bundle_identifier, "com.example.full");
        assert!(!serde_json::to_string(&apps).unwrap().contains("private"));
    }

    #[test]
    fn builds_select_only_available_ios_builds_in_descending_id_order() {
        let now = OffsetDateTime::parse("2026-12-02T08:00:00Z", &Rfc3339).unwrap();
        let data = json!({
            "id": 9999,
            "builds": [
                {"id":"10","cfBundleVersion":"1","platform":"iPhoneOS"},
                {"buildId":11,"buildVersion":"2","platform":1},
                {"buildID":"12","expired":true},
                {"buildID":"13","expiration":"2026-12-02T08:00:00Z"},
                {"buildID":"14","platform":"macOS"},
                {"buildID":"15","launchProhibited":true},
                {"buildID":"16","manuallyExpiredDate":"2026-11-01"},
                {"buildID":"17","expiration":"2026-12-02T08:00:00.5Z"}
            ]
        });
        let builds = builds(&data, now).unwrap();
        assert_eq!(
            builds.iter().map(|build| build.id).collect::<Vec<_>>(),
            [17, 11, 10]
        );
        assert_eq!(builds[1].build_number.as_deref(), Some("2"));
    }
}
