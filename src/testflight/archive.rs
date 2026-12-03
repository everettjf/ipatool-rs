use std::{
    collections::{BTreeMap, HashSet},
    fs::File,
    io::{self, Read, Write},
};

use anyhow::{Context, Result, ensure};
use flate2::Crc;
use lzfse_rust::LzfseRingDecoder;
use plist::Value;
use zip::{CompressionMethod, System, ZipArchive, ZipWriter, write::SimpleFileOptions};

use super::{BetaApp, BetaBuild};

const MAX_PLIST: u64 = 4 * 1024 * 1024;
const APPLE_LZFSE: CompressionMethod = CompressionMethod::AES;

/// Normalize an Apple ZIP and add the supplied SINF records while preserving the
/// FairPlay-encrypted executable contents.
pub(super) fn normalize(
    source: File,
    output: &mut File,
    app: &BetaApp,
    build: &BetaBuild,
    sinfs: &[Vec<u8>],
) -> Result<()> {
    let mut archive = ZipArchive::new(source).context("open TestFlight ZIP")?;
    ensure!(
        !archive.is_empty() && archive.len() <= 1_000_000 && !archive.has_duplicate_names(),
        "invalid TestFlight ZIP member list"
    );
    archive
        .validate_header_consistency()
        .context("validate TestFlight ZIP headers")?;
    let mut names = HashSet::with_capacity(archive.len());
    let mut main = None;
    for index in 0..archive.len() {
        let entry = archive.by_index_data(index)?;
        let name = entry.name()?;
        validate_name(&name)?;
        if name
            .strip_prefix("Payload/")
            .and_then(|name| name.strip_suffix(".app/Info.plist"))
            .is_some_and(|name| !name.is_empty() && !name.contains('/'))
        {
            ensure!(
                main.replace(index).is_none(),
                "TestFlight IPA has multiple main apps"
            );
        }
        ensure!(
            names.insert(name.into_owned()),
            "duplicate TestFlight ZIP path"
        );
    }

    let main = main.context("TestFlight IPA has no main app")?;
    let info_name = archive.by_index_data(main)?.name()?.into_owned();
    let root = info_name.strip_suffix("Info.plist").unwrap();
    let info = read_plist(&mut archive, main)?;
    ensure!(
        info.get("CFBundleIdentifier").and_then(Value::as_string)
            == Some(app.bundle_identifier.as_str()),
        "TestFlight IPA bundle identifier differs from the selected app"
    );
    let build_number = info
        .get("CFBundleVersion")
        .and_then(Value::as_string)
        .filter(|version| !version.is_empty())
        .context("TestFlight IPA has no build number")?;
    if let Some(expected) = &build.build_number {
        ensure!(
            build_number == expected,
            "TestFlight IPA build number differs from the selected build"
        );
    }
    let executable = info
        .get("CFBundleExecutable")
        .and_then(Value::as_string)
        .filter(|name| !name.is_empty() && !name.contains('/'))
        .context("TestFlight IPA has no valid executable name")?;
    validate_name(executable)?;
    let executable_path = format!("{root}{executable}");
    let executable_index = archive
        .index_for_name(&executable_path)
        .context("TestFlight IPA has no main executable")?;
    let executable_entry = archive.by_index_data(executable_index)?;
    ensure!(
        !executable_entry.is_dir() && !executable_entry.is_symlink() && executable_entry.size() > 0,
        "invalid TestFlight IPA executable"
    );

    let mut replacements = BTreeMap::new();
    if !sinfs.is_empty() {
        let manifest = format!("{root}SC_Info/Manifest.plist");
        let paths = if let Some(index) = archive.index_for_name(&manifest) {
            let manifest = read_plist(&mut archive, index)?;
            manifest
                .get("SinfPaths")
                .and_then(Value::as_array)
                .context("IPA manifest has no SINF paths")?
                .iter()
                .map(|path| {
                    path.as_string()
                        .map(str::to_owned)
                        .context("invalid IPA SINF path")
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            vec![format!("SC_Info/{executable}.sinf")]
        };
        ensure!(
            paths.len() == sinfs.len(),
            "IPA manifest count differs from TestFlight SINF count"
        );
        for (path, data) in paths.into_iter().zip(sinfs) {
            validate_name(&path)?;
            ensure!(
                path.ends_with(".sinf") && path.split('/').any(|part| part == "SC_Info"),
                "TestFlight SINF path must be inside SC_Info"
            );
            let name = format!("{root}{path}");
            ensure!(
                !names.contains(&format!("{name}/")),
                "SINF conflicts with an IPA directory"
            );
            ensure!(
                replacements.insert(name, data).is_none(),
                "duplicate TestFlight SINF path"
            );
        }
    }

    let mut writer = ZipWriter::new(output);
    for index in 0..archive.len() {
        crate::application::operation::check()?;
        let entry = archive.by_index_data(index)?;
        let name = entry.name()?.into_owned();
        let mut options = SimpleFileOptions::default()
            .system(System::Unix)
            .compression_method(CompressionMethod::Deflated)
            .large_file(entry.size() >= u64::from(u32::MAX) - (1 << 20));
        if let Some(modified) = entry.last_modified() {
            options = options.last_modified_time(modified);
        }
        if let Some(permissions) = entry.unix_mode() {
            options = options.unix_permissions(permissions);
        }
        if let Some(data) = replacements.remove(&name) {
            ensure!(
                !entry.is_dir() && !entry.is_symlink(),
                "invalid SINF replacement target"
            );
            copy_member(&mut archive, index, io::sink())?;
            writer.start_file(name, options)?;
            writer.write_all(data)?;
        } else if entry.is_dir() {
            ensure!(
                entry.size() == 0 && !entry.encrypted(),
                "invalid TestFlight ZIP directory"
            );
            writer.add_directory(name, options)?;
        } else if entry.is_symlink() {
            let data = read_small(&mut archive, index, 4096)?;
            let target = std::str::from_utf8(&data).context("invalid IPA symlink target")?;
            validate_symlink(&name, target)?;
            writer.add_symlink(name, target, options)?;
        } else {
            writer.start_file(name, options)?;
            copy_member(&mut archive, index, &mut writer)?;
        }
    }
    for (name, data) in replacements {
        writer.start_file(
            name,
            SimpleFileOptions::default()
                .system(System::Unix)
                .unix_permissions(0o644),
        )?;
        writer.write_all(data)?;
    }
    writer.finish().context("finalize TestFlight IPA")?;
    Ok(())
}

fn read_plist(archive: &mut ZipArchive<File>, index: usize) -> Result<plist::Dictionary> {
    let bytes = read_small(archive, index, MAX_PLIST)?;
    let value: Value = plist::from_bytes(&bytes).context("decode TestFlight IPA plist")?;
    match value {
        Value::Dictionary(fields) => Ok(fields),
        _ => anyhow::bail!("TestFlight IPA plist is not a dictionary"),
    }
}

fn read_small(archive: &mut ZipArchive<File>, index: usize, max: u64) -> Result<Vec<u8>> {
    ensure!(
        archive.by_index_data(index)?.size() <= max,
        "TestFlight ZIP member exceeds size limit"
    );
    let mut bytes = Vec::new();
    copy_member(archive, index, &mut bytes)?;
    Ok(bytes)
}

fn copy_member(archive: &mut ZipArchive<File>, index: usize, mut output: impl Write) -> Result<()> {
    let meta = archive.by_index_data(index)?;
    let size = meta.size();
    ensure!(!meta.encrypted(), "unsupported ZIP member encryption");
    let copied = if meta.compression() == APPLE_LZFSE {
        let entry = archive.by_index_raw(index)?;
        let expected_crc = entry.crc32();
        let mut decoder = LzfseRingDecoder::default();
        let mut reader = decoder.reader(entry);
        let mut crc = Crc::new();
        let mut buffer = [0; 16 * 1024];
        let mut copied = 0;
        loop {
            crate::application::operation::check()?;
            let count = reader
                .read(&mut buffer)
                .context("decode Apple ZIP LZFSE member")?;
            if count == 0 {
                break;
            }
            copied += count as u64;
            ensure!(copied <= size, "Apple ZIP member exceeded declared size");
            crc.update(&buffer[..count]);
            output.write_all(&buffer[..count])?;
        }
        ensure!(
            expected_crc == crc.sum(),
            "Apple ZIP member failed CRC validation"
        );
        copied
    } else {
        let mut entry = archive.by_index(index)?;
        crate::application::operation::copy(&mut entry, &mut output)
            .context("copy TestFlight ZIP member")?
    };
    ensure!(copied == size, "TestFlight ZIP member size mismatch");
    Ok(())
}

fn validate_name(name: &str) -> Result<()> {
    let path = name.strip_suffix('/').unwrap_or(name);
    ensure!(
        !path.contains(['\\', ':', '\0'])
            && path.split('/').all(|part| !matches!(part, "" | "." | "..")),
        "unsafe TestFlight ZIP path"
    );
    Ok(())
}

fn validate_symlink(name: &str, target: &str) -> Result<()> {
    ensure!(
        !target.is_empty() && !target.starts_with('/') && !target.contains(['\\', ':', '\0']),
        "unsafe TestFlight ZIP symlink"
    );
    let mut depth = name.split('/').count() - 1;
    for part in target.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                depth = depth
                    .checked_sub(1)
                    .context("TestFlight ZIP symlink escapes the archive")?
            }
            _ => depth += 1,
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::io::{Cursor, Seek};

    const PLIST: &str = "Payload/Beta.app/Info.plist";
    const EXE: &str = "Payload/Beta.app/Beta";
    const SINF: &str = "Payload/Beta.app/SC_Info/Beta.sinf";

    #[test]
    fn normalizes_apple_zip_and_preserves_encrypted_member_bytes() {
        let encrypted = b"synthetic encrypted executable".repeat(64);
        let (source, compressed_data) = fixture(&encrypted);
        assert!(compressed_data.len() < encrypted.len());
        let mut output = tempfile::tempfile().unwrap();
        normalize(
            source,
            &mut output,
            &app(),
            &build("5"),
            &[b"sinf".to_vec()],
        )
        .unwrap();
        output.rewind().unwrap();
        let mut zip = ZipArchive::new(output).unwrap();
        zip.validate_header_consistency().unwrap();
        let mut executable = zip.by_name(EXE).unwrap();
        assert_eq!(executable.compression(), CompressionMethod::Deflated);
        assert_eq!(executable.unix_mode().unwrap() & 0o777, 0o755);
        let mut data = Vec::new();
        executable.read_to_end(&mut data).unwrap();
        assert_eq!(data, encrypted);
        drop(executable);
        let mut sinf = Vec::new();
        zip.by_name(SINF).unwrap().read_to_end(&mut sinf).unwrap();
        assert_eq!(sinf, b"sinf");
    }

    #[test]
    fn rejects_build_mismatch_and_bad_apple_zip_crc() {
        let (source, _) = fixture(b"member data");
        let mut output = tempfile::tempfile().unwrap();
        let error = normalize(source, &mut output, &app(), &build("7"), &[]).unwrap_err();
        assert!(error.to_string().contains("build number differs"));

        let (mut source, original) = fixture(b"member data");
        let mut bytes = Vec::new();
        source.read_to_end(&mut bytes).unwrap();
        let start = bytes
            .windows(original.len())
            .position(|window| window == original)
            .unwrap();
        // Change the first decoded byte of the uncompressed LZFSE block.
        bytes[start + 8] ^= 1;
        source.rewind().unwrap();
        source.write_all(&bytes).unwrap();
        source.rewind().unwrap();
        let error = normalize(source, &mut output, &app(), &build("5"), &[]).unwrap_err();
        assert!(error.to_string().contains("CRC validation"));
    }

    fn app() -> BetaApp {
        BetaApp {
            id: 1,
            bundle_identifier: "com.example.beta".into(),
            name: None,
        }
    }

    fn build(number: &str) -> BetaBuild {
        BetaBuild {
            id: 2,
            version: None,
            build_number: Some(number.into()),
            expires_at: None,
        }
    }

    pub(in crate::testflight) fn fixture(executable: &[u8]) -> (File, Vec<u8>) {
        let mut compressed = Vec::new();
        lzfse_rust::encode_bytes(executable, &mut compressed).unwrap();
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        writer
            .start_file(PLIST, SimpleFileOptions::default())
            .unwrap();
        let info: plist::Dictionary = [
            ("CFBundleIdentifier", Value::from("com.example.beta")),
            ("CFBundleVersion", Value::from("5")),
            ("CFBundleExecutable", Value::from("Beta")),
        ]
        .into_iter()
        .collect();
        plist::to_writer_xml(&mut writer, &info).unwrap();
        writer
            .start_file(
                EXE,
                SimpleFileOptions::default()
                    .system(System::Unix)
                    .compression_method(CompressionMethod::Stored)
                    .unix_permissions(0o755),
            )
            .unwrap();
        writer.write_all(&compressed).unwrap();
        let mut bytes = writer.finish().unwrap().into_inner();
        let zip = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let entry = zip.by_index_data(1).unwrap();
        let local = entry.header_start() as usize;
        let central = entry.central_header_start() as usize;
        let mut crc = Crc::new();
        crc.update(executable);
        for (method, crc_at, size_at) in [
            (local + 8, local + 14, local + 22),
            (central + 10, central + 16, central + 24),
        ] {
            bytes[method..method + 2].copy_from_slice(&99u16.to_le_bytes());
            bytes[crc_at..crc_at + 4].copy_from_slice(&crc.sum().to_le_bytes());
            bytes[size_at..size_at + 4].copy_from_slice(&(executable.len() as u32).to_le_bytes());
        }
        let mut file = tempfile::tempfile().unwrap();
        file.write_all(&bytes).unwrap();
        file.rewind().unwrap();
        (file, compressed)
    }
}
