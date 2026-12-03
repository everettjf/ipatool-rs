use std::{
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};

use aes::{
    Aes128,
    cipher::{Block, BlockDecrypt, BlockEncrypt, KeyInit},
};
use anyhow::{Context, Result, anyhow, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::Value;
use sha1::{Digest, Sha1};
use url::Url;
use zeroize::Zeroizing;

use super::{BetaApp, BetaBuild, archive};

// Fixed transport profile for the macOS TestFlight delivery format. Adapted
// from apple-auth v0.1.3 (MIT).
const PROFILE_KEY: [u8; 16] = [
    0x42, 0xb3, 0x16, 0x0c, 0x77, 0xa8, 0xaf, 0x81, 0x90, 0x55, 0x96, 0xde, 0x35, 0x3e, 0x0f, 0x07,
];
const CHUNK_SIZE: usize = 32 * 1024;
const STRIPE_SIZE: usize = 512;
const ENCRYPTED_PREFIX: usize = 112;

pub(super) fn download(
    metadata: &Value,
    device: &[u8; 20],
    app: &BetaApp,
    build: &BetaBuild,
    destination: &Path,
    fetch: impl FnOnce(&Url, &Path) -> Result<u64>,
) -> Result<()> {
    use crate::application::operation::{self, Stage};

    let url = metadata["url"]
        .as_str()
        .context("TestFlight did not return a package URL")?;
    let url = Url::parse(url).map_err(|_| anyhow!("invalid TestFlight package URL"))?;
    let dp_info = metadata["dpInfo"]
        .as_str()
        .context("TestFlight did not return dpInfo")?;
    let dp_info: [u8; 88] = STANDARD
        .decode(dp_info)
        .ok()
        .and_then(|data| data.try_into().ok())
        .context("TestFlight returned invalid dpInfo")?;
    let sinfs = sinf_records(&metadata["sinf"])?;
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = tempfile::Builder::new();
    temporary.prefix(".testflight-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        temporary.permissions(fs::Permissions::from_mode(0o700));
    }
    let work = temporary
        .tempdir_in(parent)
        .context("create private TestFlight download directory")?;
    let transport_path = work.path().join("transport.bin");
    operation::stage(Stage::Downloading)?;
    fetch(&url, &transport_path).context("download TestFlight package")?;
    operation::stage(Stage::Processing)?;
    let unwrapped_path = work.path().join("applezip.ipa");
    unwrap(
        BufReader::new(File::open(&transport_path)?),
        BufWriter::new(File::create(&unwrapped_path)?),
        device,
        &dp_info,
    )
    .context("unwrap TestFlight transport")?;
    fs::remove_file(transport_path)?;
    let mut output = tempfile::NamedTempFile::new_in(parent)?;
    archive::normalize(
        File::open(unwrapped_path)?,
        output.as_file_mut(),
        app,
        build,
        &sinfs,
    )?;
    output.as_file().sync_all().context("sync TestFlight IPA")?;
    operation::publish(|| {
        output
            .persist_noclobber(destination)
            .map_err(|error| error.error)
            .context("publish TestFlight IPA")?;
        Ok(())
    })
}

fn unwrap(
    mut input: impl Read,
    mut output: impl Write,
    device: &[u8; 20],
    dp_info: &[u8; 88],
) -> Result<()> {
    let (key, iv) = parameters(device, dp_info);
    let cipher = Aes128::new_from_slice(&*key)?;
    let mut chunk = [0; CHUNK_SIZE];
    let mut first = true;
    loop {
        crate::application::operation::check()?;
        let mut size = 0;
        while size < CHUNK_SIZE {
            match input.read(&mut chunk[size..]) {
                Ok(0) => break,
                Ok(read) => size += read,
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => return Err(error.into()),
            }
        }
        if size == 0 {
            break;
        }
        let data = &mut chunk[..size];
        decrypt_chunk(&cipher, &iv, data);
        if first {
            ensure!(
                data.starts_with(b"PK\x03\x04"),
                "transport did not contain an IPA"
            );
            first = false;
        }
        output.write_all(data)?;
    }
    ensure!(!first, "empty TestFlight package");
    output.flush()?;
    Ok(())
}

fn parameters(device: &[u8; 20], dp_info: &[u8; 88]) -> (Zeroizing<[u8; 16]>, Zeroizing<[u8; 16]>) {
    let cipher = Aes128::new(&PROFILE_KEY.into());
    let mut header = Block::<Aes128>::default();
    header[..8].copy_from_slice(&device[..8]);
    header[8..12].copy_from_slice(&dp_info[4..8]);
    header[12..].copy_from_slice(&dp_info[24..28]);
    cipher.encrypt_block(&mut header);
    let mut record = Zeroizing::new([0; 32]);
    record[..20].copy_from_slice(&Sha1::digest(header));
    record[20..30].copy_from_slice(&dp_info[28..38]);
    record[30] = 0xff;

    let mut chain = Block::<Aes128>::clone_from_slice(&dp_info[40..56]);
    for block in record.as_chunks::<16>().0 {
        xor(&mut chain, block);
        cipher.encrypt_block(&mut chain);
    }
    let wrapping_cipher = Aes128::new(&chain);
    let mut key = Zeroizing::new(*dp_info[56..72].as_array::<16>().unwrap());
    let mut iv = Zeroizing::new(*dp_info[72..88].as_array::<16>().unwrap());
    wrapping_cipher.decrypt_block((&mut *key).into());
    wrapping_cipher.decrypt_block((&mut *iv).into());
    xor(&mut *key, &dp_info[40..56]);
    xor(&mut *iv, &dp_info[56..72]);
    (key, iv)
}

fn decrypt_chunk(cipher: &Aes128, iv: &[u8; 16], data: &mut [u8]) {
    let mut packed = Zeroizing::new([0; CHUNK_SIZE / STRIPE_SIZE * ENCRYPTED_PREFIX]);
    let mut size = 0;
    for stripe in data.chunks(STRIPE_SIZE) {
        let count = stripe.len().min(ENCRYPTED_PREFIX);
        packed[size..size + count].copy_from_slice(&stripe[..count]);
        size += count;
    }
    let mut previous = *iv;
    for block in packed[..size].as_chunks_mut::<16>().0 {
        let ciphertext = *block;
        cipher.decrypt_block(block.into());
        xor(block, &previous);
        previous = ciphertext;
    }
    let mut offset = 0;
    for stripe in data.chunks_mut(STRIPE_SIZE) {
        let count = stripe.len().min(ENCRYPTED_PREFIX);
        stripe[..count].copy_from_slice(&packed[offset..offset + count]);
        offset += count;
    }
}

fn xor(left: &mut [u8], right: &[u8]) {
    for (left, right) in left.iter_mut().zip(right) {
        *left ^= right;
    }
}

fn sinf_records(value: &Value) -> Result<Vec<Vec<u8>>> {
    let Some(encoded) = value.as_str() else {
        ensure!(value.is_null(), "invalid TestFlight SINF metadata");
        return Ok(Vec::new());
    };
    let encoded = encoded.trim();
    ensure!(
        encoded.len() <= 24 * 1024 * 1024,
        "TestFlight SINF metadata is too large"
    );
    let plist = if encoded.starts_with('<') {
        plist::from_bytes(encoded.as_bytes())
    } else {
        let data = STANDARD
            .decode(encoded)
            .context("invalid TestFlight SINF encoding")?;
        plist::from_bytes(&data)
    }
    .map_err(|_| anyhow!("invalid TestFlight SINF plist"))?;
    let records = match &plist {
        plist::Value::Dictionary(fields) => fields.get("sinfs").and_then(plist::Value::as_array),
        plist::Value::Array(records) => Some(records),
        _ => None,
    }
    .context("TestFlight SINF metadata lacks records")?;
    ensure!(records.len() <= 256, "too many TestFlight SINF records");
    let mut total = 0;
    records
        .iter()
        .map(|record| {
            let value = record
                .as_dictionary()
                .and_then(|fields| fields.get("sinf"))
                .and_then(plist::Value::as_data)
                .context("invalid TestFlight SINF record")?;
            total += value.len();
            ensure!(
                !value.is_empty() && total <= 16 * 1024 * 1024,
                "invalid TestFlight SINF record size"
            );
            Ok(value.to_vec())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwraps_independent_synthetic_transport_vector() {
        // AES-CBC vector generated with OpenSSL for these synthetic inputs.
        let device = std::array::from_fn(|index| index as u8);
        let dp_info = std::array::from_fn(|index| index as u8);
        let (key, iv) = parameters(&device, &dp_info);
        assert_eq!(&*key, &hex("6db7210075f788e54f1741698e1d12f0")[..]);
        assert_eq!(&*iv, &hex("ce49590629e7679df709510edec42566")[..]);
        let prefix = hex(concat!(
            "96e91f76a8970a95fb0a56c8f6694e4180b38213ac5152c6454e46e6a324e5b3b",
            "cd829dbbd9f4e595d0a0cb33e8dbd399ddc080cc609422993be0369dd534f206c5",
            "82cda26b6531a4396a00ddb608a4e6c52f22244d3322967774dd3f62a69cec3e9",
            "f977a91bd916df71a5879a07667f"
        ));
        let mut plaintext: Vec<_> = (0..512).map(|index| index as u8).collect();
        plaintext[..4].copy_from_slice(b"PK\x03\x04");
        plaintext.extend_from_slice(b"abcd");
        let mut ciphertext = plaintext.clone();
        ciphertext[..prefix.len()].copy_from_slice(&prefix);
        let mut result = Vec::new();
        unwrap(&ciphertext[..], &mut result, &device, &dp_info).unwrap();
        assert_eq!(result, plaintext);

        let mut invalid = Vec::new();
        let wrong_device = [0xff; 20];
        assert!(unwrap(&ciphertext[..], &mut invalid, &wrong_device, &dp_info).is_err());
        assert!(invalid.is_empty());
    }

    fn hex(encoded: &str) -> Vec<u8> {
        encoded
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
            .collect()
    }

    #[test]
    fn accepts_xml_or_base64_plist_sinf_and_rejects_malformed_records() {
        let fields: plist::Dictionary = [("sinf", plist::Value::Data(vec![1, 2, 3]))]
            .into_iter()
            .collect();
        let records = plist::Value::Array(vec![plist::Value::Dictionary(fields)]);
        let mut xml = Vec::new();
        plist::to_writer_xml(&mut xml, &records).unwrap();
        let mut binary = Vec::new();
        plist::to_writer_binary(&mut binary, &records).unwrap();
        for data in [String::from_utf8(xml).unwrap(), STANDARD.encode(binary)] {
            assert_eq!(sinf_records(&Value::String(data)).unwrap(), [vec![1, 2, 3]]);
        }
        assert!(sinf_records(&Value::Null).unwrap().is_empty());
        assert!(sinf_records(&Value::String("bad!".into())).is_err());
    }
}
