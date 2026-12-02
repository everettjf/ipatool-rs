use std::{
    fs::{self, File},
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

use aes::{
    Aes128,
    cipher::{BlockEncrypt, KeyInit},
};
use sha2::Sha256;
use zip::ZipArchive;

use super::*;
use crate::file_keychain::FileKeychain;

const UDID: &str = "000102030405060708090a0b0c0d0e0f10111213";
const BUNDLE: &str = "com.example.beta";
const URL: &str = "https://fixture.mzstatic.com/beta.ipa?proof=synthetic";
const BUILD_ID: u64 = 70;

#[test]
fn imported_testflight_session_lists_and_publishes_the_selected_build() {
    let directory = tempfile::tempdir().unwrap();
    let credentials =
        FileKeychain::new(directory.path().into(), "fixture-passphrase".into()).unwrap();
    let source = directory.path().join("mac-store.json");
    let context = json!({
        "dsid": 42,
        "udid": UDID,
        "storeCookies": {"root-cookie":"synthetic-store-cookie"},
        "headers":{
            "User-Agent":"TestFlight fixture",
            "X-Apple-AMD-M":"machine-fixture",
            "X-Apple-Store-Front":"143441-1,29",
            "X-Apple-Device-Model":"MacBookPro18,3",
            "X-Apple-TA-Device":"MacBookPro18,3",
            "X-Apple-TestFlight-iOS":"0",
            "X-Apple-Rosetta-Available":"0"
        }
    });
    fs::write(&source, serde_json::to_vec(&context).unwrap()).unwrap();
    Client::import_with(&credentials, &source, None, |request| {
        assert_eq!(request.url.path(), "/v1/session/authenticate");
        assert_eq!(request.method, Method::POST);
        assert!(request.no_redirects);
        let body: Value = serde_json::from_slice(&request.body.unwrap()).unwrap();
        assert_eq!(body["storeCookies"], context["storeCookies"]);
        Ok(response(
            json!({"accountId":"fixture","sessionId":"synthetic-testflight-session"}),
        ))
    })
    .unwrap();
    let encrypted = fs::read(directory.path().join(SESSION_KEY)).unwrap();
    assert!(!String::from_utf8_lossy(&encrypted).contains("synthetic-testflight-session"));
    let session = credentials.get(SESSION_KEY).unwrap().unwrap();
    assert!(!String::from_utf8_lossy(&session).contains("synthetic-store-cookie"));

    let install_requests = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&install_requests);
    let client = Client::load_with(&credentials, || {
        Ok(Box::new(move |request| fixture_service(request, &counter)))
    })
    .unwrap();
    let listed = client.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].bundle_identifier, BUNDLE);
    let builds = client.builds(BUNDLE).unwrap();
    assert_eq!(
        builds.iter().map(|entry| entry.id).collect::<Vec<_>>(),
        [80, BUILD_ID]
    );

    let payload: Vec<u8> = (0..1150u32)
        .flat_map(|value| Sha256::digest(value.to_be_bytes()))
        .collect();
    let (mut apple_zip, _) = archive::tests::fixture(&payload);
    let mut bytes = Vec::new();
    apple_zip.read_to_end(&mut bytes).unwrap();
    assert!(bytes.len() > 32 * 1024);
    wrap_fixture(&mut bytes);

    let destination = directory.path().join("selected.ipa");
    let download = client
        .download_with(
            BUNDLE,
            Some(BUILD_ID),
            &destination,
            fixture_kbsync,
            |url, path| {
                assert_eq!(url.as_str(), URL);
                fs::write(path, &bytes)?;
                Ok(bytes.len() as u64)
            },
        )
        .unwrap();
    assert_eq!(download.output, destination);
    assert_eq!(download.build.id, BUILD_ID);
    assert_eq!(download.build.build_number.as_deref(), Some("5"));

    let mut ipa = ZipArchive::new(File::open(&destination).unwrap()).unwrap();
    ipa.validate_header_consistency().unwrap();
    let mut executable = ipa.by_name("Payload/Beta.app/Beta").unwrap();
    assert_eq!(executable.unix_mode().unwrap() & 0o777, 0o755);
    let mut content = Vec::new();
    executable.read_to_end(&mut content).unwrap();
    assert_eq!(content, payload);
    drop(executable);
    let mut sinf = Vec::new();
    ipa.by_name("Payload/Beta.app/SC_Info/Beta.sinf")
        .unwrap()
        .read_to_end(&mut sinf)
        .unwrap();
    assert_eq!(sinf, b"test-sinf");
    assert_eq!(install_requests.load(Ordering::Relaxed), 1);
    drop(ipa);

    let corrupt_destination = directory.path().join("corrupt.ipa");
    let error = client
        .download_with(
            BUNDLE,
            Some(BUILD_ID),
            &corrupt_destination,
            fixture_kbsync,
            |_, path| {
                fs::write(path, [0u8; 512])?;
                Ok(512)
            },
        )
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("transport did not contain an IPA"));
    assert!(!corrupt_destination.exists());

    let race_destination = directory.path().join("race.ipa");
    let error = client
        .download_with(
            BUNDLE,
            Some(BUILD_ID),
            &race_destination,
            fixture_kbsync,
            |_, path| {
                fs::write(path, &bytes)?;
                fs::write(&race_destination, b"published elsewhere")?;
                Ok(bytes.len() as u64)
            },
        )
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("publish TestFlight IPA"));
    assert_eq!(fs::read(&race_destination).unwrap(), b"published elsewhere");
    assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 4);

    assert!(Client::revoke(&credentials).unwrap());
    assert!(
        Client::load_with(&credentials, || panic!(
            "an absent session must fail before opening a connection"
        ))
        .err()
        .unwrap()
        .to_string()
        .contains("no saved TestFlight session")
    );
}

fn fixture_service(request: Request, installs: &AtomicUsize) -> Result<Response> {
    assert_eq!(request.url.host_str(), Some("testflight.apple.com"));
    assert!(request.no_redirects);
    assert_eq!(
        request.headers["x-session-id"],
        "synthetic-testflight-session"
    );
    assert!(!request.headers.contains_key("cookie"));
    let body = match request.url.path() {
        "/v4/accounts/fixture/apps" => {
            assert_eq!(request.method, Method::GET);
            assert_eq!(request.url.query(), Some("allDetailsCount=10000"));
            json!({"apps":[{"appId":42}]})
        }
        "/v4/accounts/fixture/appDetails" => {
            assert_eq!(request.method, Method::POST);
            assert_eq!(
                serde_json::from_slice::<Value>(&request.body.unwrap()).unwrap(),
                json!({"apps":[{"appId":42}]})
            );
            json!({"apps":[{"appId":42,"appAdamId":42,"bundleId":BUNDLE}]})
        }
        "/v3/accounts/fixture/apps/42" => {
            assert_eq!(request.method, Method::GET);
            json!({"builds":[
                {"buildId":80,"buildVersion":"6","platform":"iOS"},
                {"buildId":BUILD_ID,"buildVersion":"5","platform":"iOS"},
                {"buildId":90,"buildVersion":"7","platform":"iOS","isExpired":true},
                {"buildId":95,"buildVersion":"8","platform":"macOS"}
            ]})
        }
        "/v2/accounts/fixture/apps/42/builds/70/install" => {
            assert_eq!(request.method, Method::POST);
            let body = serde_json::from_slice::<Value>(&request.body.unwrap()).unwrap();
            assert_eq!(body["udid"], UDID);
            assert_eq!(body["storefrontId"], "143441-1");
            assert_eq!(
                STANDARD.decode(body["kbSync"].as_str().unwrap()).unwrap(),
                [25; 212]
            );
            installs.fetch_add(1, Ordering::Relaxed);

            let record: plist::Dictionary = [("sinf", plist::Value::Data(b"test-sinf".to_vec()))]
                .into_iter()
                .collect();
            let mut sinf = Vec::new();
            plist::to_writer_binary(&mut sinf, &vec![record])?;
            let dp_info: [u8; 88] = std::array::from_fn(|index| index as u8);
            json!({"url":URL,"dpInfo":STANDARD.encode(dp_info),"sinf":STANDARD.encode(sinf)})
        }
        path => panic!("unexpected TestFlight fixture route {path}"),
    };
    Ok(response(body))
}

fn fixture_kbsync(device: &[u8; 20], dsid: u64) -> Result<Vec<u8>> {
    assert_eq!(*device, std::array::from_fn(|index| index as u8));
    assert_eq!(dsid, 42);
    Ok(vec![25; 212])
}

fn response(body: Value) -> Response {
    Response {
        status: 200,
        body: serde_json::to_vec(&json!({"data":body})).unwrap(),
        headers: Default::default(),
        set_cookie_headers: Vec::new(),
        content_length: -1,
    }
}

fn wrap_fixture(bytes: &mut [u8]) {
    // Key and IV from the independent synthetic OpenSSL test vector in delivery.rs.
    let cipher = Aes128::new(
        &[
            0x6d, 0xb7, 0x21, 0x00, 0x75, 0xf7, 0x88, 0xe5, 0x4f, 0x17, 0x41, 0x69, 0x8e, 0x1d,
            0x12, 0xf0,
        ]
        .into(),
    );
    let iv = [
        0xce, 0x49, 0x59, 0x06, 0x29, 0xe7, 0x67, 0x9d, 0xf7, 0x09, 0x51, 0x0e, 0xde, 0xc4, 0x25,
        0x66,
    ];
    for chunk in bytes.chunks_mut(32 * 1024) {
        let mut previous = iv;
        for stripe in chunk.chunks_mut(512) {
            let prefix = stripe.len().min(112);
            for block in stripe[..prefix].as_chunks_mut::<16>().0 {
                for (byte, last) in block.iter_mut().zip(previous) {
                    *byte ^= last;
                }
                cipher.encrypt_block(block.into());
                previous = *block;
            }
        }
    }
}
