#[path = "../../src/checked.rs"]
mod checked;
#[path = "../../src/unpack.rs"]
mod unpack;

use checked::Expected;
use sha2::{Digest, Sha256};
use std::{fs, io::Cursor};

fn signed() -> Expected {
    Expected::Signed { key: "test".into(), files: vec![(3, checked::hex(&Sha256::digest(b"abc")))] }
}
#[test]
fn an_archive_under_another_name_is_found_by_its_hash() {
    let dir = crate::scratch("renamed");
    let file = dir.join("another (1).zip");
    fs::write(&file, b"abc").unwrap();
    let (_, said) = signed().copy(&file, &dir).unwrap();
    assert!(
        said.contains("Signed by the release key test")
            && said.contains("The file is the one its list names.")
    );
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn a_file_longer_than_its_signed_size_is_not_copied_whole() {
    let mut input = Cursor::new([0; 10000]);
    assert!(checked::limited(&mut input, &mut Vec::new(), 3).is_err());
    assert_eq!(input.position(), 4);
}
#[test]
fn an_archive_changed_while_it_is_checked_is_not_what_is_unpacked() {
    let dir = crate::scratch("changed");
    let file = dir.join("archive");
    let archive = |bytes: &[u8]| {
        let mut zip = packaged::Zip::new(Vec::new(), 0);
        zip.file(&format!("a/{}.exe", brand::CLI), bytes, true).unwrap();
        zip.finish().unwrap()
    };
    let good = archive(b"checked");
    fs::write(&file, &good).unwrap();
    let expected = Expected::Signed {
        key: "test".into(),
        files: vec![(good.len() as u64, checked::hex(&Sha256::digest(&good)))],
    };
    let (copy, _) = expected.copy(&file, &dir).unwrap();
    fs::write(file, archive(b"changed")).unwrap();
    let program = unpack::program(copy, &dir, true).unwrap();
    assert_eq!(fs::read(program).unwrap(), b"checked");
    fs::remove_dir_all(dir).unwrap();
}
#[test]
fn refuses_without_teaching_a_bypass() {
    use link::signed::Refusal::*;
    for why in [Wrong, Signature, Missing, Newer("0.9.0".into())] {
        let said = checked::refusal(why, "file", 2);
        assert!(!said.contains("--sha256"));
        assert!(!said.is_empty());
    }
    assert!(checked::age([0, 6, 0], "0.7.0", false).is_err());
    assert!(checked::age([0, 6, 0], "0.7.0", true).is_ok());
    assert!(checked::age([0, 10, 0], "0.7.0", false).is_ok());
}
#[tokio::test]
async fn a_typed_hash_checks_without_unpacking() {
    let dir = crate::scratch("typed");
    let file = dir.join("file");
    fs::write(&file, b"abc").unwrap();
    let hash = checked::hex(&Sha256::digest(b"abc"));
    let run = crate::run_in(
        &dir,
        "http://127.0.0.1:1",
        &[],
        &["install", "--check", file.to_str().unwrap(), "--sha256", &hash],
    )
    .await;
    assert_eq!(run.code, 0, "{}", run.err);
    assert!(run.err.contains("Nothing signed says"));
    let run = crate::run_in(
        &dir,
        "http://127.0.0.1:1",
        &[],
        &["install", file.to_str().unwrap(), "--check", "--sha256", &"0".repeat(64)],
    )
    .await;
    assert!(run.code != 0 && run.err.trim().ends_with("Nothing was installed."), "{}", run.err);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_build_without_keys_needs_a_typed_hash_and_rejects_junk_archives() {
    let dir = crate::scratch("no-key");
    let file = dir.join("file");
    fs::write(&file, b"abc").unwrap();
    assert!(
        matches!(checked::expected(&file,b"",None,false),Err(s) if s=="This build knows no release key.")
    );
    assert!(unpack::program(fs::File::open(&file).unwrap(), &dir, false).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_change_to_the_built_in_keys_is_signed_or_explained() {
    use link::signed::{Keys, Signed};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../release-keys");
    let current = include_bytes!("../../../../release-keys/current");
    if current.is_empty() {
        return;
    }
    let reasons = include_str!("../../../../contract/release-keys.txt");
    let mut last = None;
    let count = Keys::read(current, brand::ID).expect("valid public keys").number;
    for n in 1..=count {
        let file = root.join(format!("{n}.list"));
        let bytes = fs::read(&file).unwrap();
        let keys = Keys::read(&bytes, brand::ID).unwrap();
        assert_eq!(keys.number, n);
        let digest = format!("{} ", checked::hex(&Sha256::digest(&bytes)));
        if !reasons.lines().any(|l| l.strip_prefix(&digest).is_some_and(|why| !why.trim().is_empty())) {
            let previous: Keys = last.take().expect("the initial set needs a reason");
            let signed = Signed::read(&file).unwrap();
            assert_eq!(signed.bytes, bytes);
            let mut signed = Some(signed);
            assert_eq!(previous.follow(brand::ID, |_| signed.take()).number, n);
        }
        last = Some(keys);
    }
    assert_eq!(fs::read(root.join(format!("{count}.list"))).unwrap(), current.as_slice());
}

#[path = "../../../../xtask/src/zip.rs"]
mod packaged;

#[test]
fn only_plain_files_inside_the_package_are_unpacked() {
    let dir = crate::scratch("windows-package");
    let file = dir.join("archive");
    for (index, part) in [
        "../escape",
        "/absolute",
        "a/../../escape",
        "a/..\\escape",
        "C:/program",
        "a/file:stream",
        "a/NUL",
        "a/second",
    ]
    .iter()
    .enumerate()
    {
        let mut zip = packaged::Zip::new(Vec::new(), 0);
        zip.file(&format!("a/{}.exe", brand::CLI), b"program", true).unwrap();
        zip.file(part, b"body", false).unwrap();
        fs::write(&file, zip.finish().unwrap()).unwrap();
        let result = unpack::program(fs::File::open(&file).unwrap(), &dir.join(index.to_string()), true);
        if *part == "a/second" {
            assert_eq!(fs::read(result.unwrap()).unwrap(), b"program")
        } else {
            assert!(result.is_err(), "{part}")
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tar_links_devices_and_traversal_are_refused() {
    use std::io::Write;
    let dir = crate::scratch("tar");
    let file = dir.join("archive");
    for (index, kind) in b"1234600".iter().copied().enumerate() {
        let mut header = [0u8; 512];
        let name = if index == 5 { "../outside".to_owned() } else { format!("a/{}", brand::CLI) };
        header[..name.len()].copy_from_slice(name.as_bytes());
        header[100..107].copy_from_slice(b"0000755");
        header[124..135].copy_from_slice(b"00000000000");
        header[148..156].fill(b' ');
        header[156] = kind;
        let sum: u32 = header.iter().map(|&x| u32::from(x)).sum();
        header[148..154].copy_from_slice(format!("{sum:06o}").as_bytes());
        let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        gzip.write_all(&header).unwrap();
        gzip.write_all(&[0; 1024]).unwrap();
        fs::write(&file, gzip.finish().unwrap()).unwrap();
        let result = unpack::program(fs::File::open(&file).unwrap(), &dir.join(index.to_string()), false);
        assert_eq!(result.is_ok(), index == 6, "{result:?}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn an_install_names_the_window_only_where_its_program_is_in_the_copy() {
    use kernel::desktop::{on_path_said, window_program};
    let dir = crate::scratch("told-last");
    let bin = r"C:\Users\ada\.local\bin";
    let (window, up) =
        (format!("`{} desktop`", brand::CLI), format!("`{} up` starts the factory", brand::CLI));
    let said = |added| {
        let copy = [dir.clone()];
        let found = window_program(&copy, &[brand::ID, "desktop"], ".exe", std::path::Path::is_file);
        on_path_said(bin, added, brand::CLI, found.is_some())
    };
    fs::write(dir.join(format!("{}.exe", brand::CLI)), "the command").unwrap();
    for added in [true, false] {
        let said = said(added);
        assert!(!said.contains(&window) && !said.contains("window"), "{said}");
        assert!(said.contains(bin) && said.contains(&up), "{said}");
    }
    fs::write(dir.join(format!("{}.exe", brand::ID)), "the window").unwrap();
    for added in [true, false] {
        let said = said(added);
        assert!(said.contains(bin) && said.contains(&format!("{window} opens the window")), "{said}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn install_check_is_a_switch_but_api_check_keeps_its_value() {
    let args = |words: &[&str]| manual::args::Args::parse(words.iter().map(|s| s.to_string())).unwrap();
    assert_eq!(args(&["install", "--check", "download"]).word(1), Some("download"));
    assert_eq!(args(&["api", "save", "--check", "200"]).value("check"), Some("200"));
}

#[tokio::test]
async fn an_incomplete_digest_never_suggests_bypassing_the_signature() {
    let dir = crate::scratch("missing-hash");
    let run = crate::run_in(&dir, "http://127.0.0.1:1", &[], &["install", "archive", "--sha256"]).await;
    assert_ne!(run.code, 0);
    assert!(
        !run.err.contains("--sha256") && run.err.trim().ends_with("Nothing was installed."),
        "{}",
        run.err
    );
    fs::remove_dir_all(dir).unwrap();
}
