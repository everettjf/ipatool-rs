// SPDX-License-Identifier: MIT
// A host app depends on this small, account-free CLI handshake before using Store commands.
use std::process::Command;

#[test]
fn desktop_integration_handshake_is_machine_readable() {
    let result = Command::new(env!("CARGO_BIN_EXE_ipatool"))
        .arg("integration-info")
        .output()
        .expect("run ipatool integration-info");
    assert!(result.status.success());
    assert!(result.stderr.is_empty());
    let body: serde_json::Value = serde_json::from_slice(&result.stdout).expect("JSON response");
    assert_eq!(body["protocol"], 1);
    assert_eq!(body["version"], env!("CARGO_PKG_VERSION"));
    let capabilities = body["capabilities"].as_array().expect("capability list");
    for required in [
        "artwork-search",
        "account-info",
        "free-license",
        "download",
        "fairplay-decrypt",
        "progress-events",
    ] {
        assert!(
            capabilities.contains(&serde_json::json!(required)),
            "missing {required}"
        );
    }
}
