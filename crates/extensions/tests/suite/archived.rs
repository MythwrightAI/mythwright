//! A package handed over as one file (card 298): a tar, a gzipped tar or a
//! zip read into its manifest and the files beside it, as its folder would
//! be read; what could not be a package's refused, each in a sentence; and
//! a package's hash, an archive's or its files'.

use std::collections::BTreeMap;

use extensions::archived::{Unpacked, unpack};
use extensions::origin::{files, matches, sha256};

use crate::packed::{gz, tar, zip};

const MANIFEST: &[u8] = b"extension: reach\ntitle: Reach\nblueprints:\n  open: blueprints/open.js\n";
const SCRIPT: &[u8] = b"var meta = {};\n";

fn wanted() -> Unpacked {
    let beside = BTreeMap::from([
        ("blueprints/open.js".to_string(), "var meta = {};\n".to_string()),
        ("blueprints/prompts/ask.md".to_string(), "Ask.\n".to_string()),
    ]);
    Unpacked { manifest: String::from_utf8(MANIFEST.to_vec()).unwrap(), beside }
}

#[test]
fn a_package_packed_as_a_tar_a_gzipped_tar_or_a_zip_reads_as_its_folder_does() {
    // At its top, as `tar -C reach .` packs it, with what a package does not hold passed over.
    let top: &[(&str, &[u8])] = &[
        ("./", b""),
        ("./extension.yaml", MANIFEST),
        ("./blueprints/", b""),
        ("./blueprints/open.js", SCRIPT),
        ("./blueprints/prompts/ask.md", b"Ask.\n"),
        ("./README.md", b"Not kept.\n"),
        ("./blueprints/notes.txt", b"Not kept.\n"),
    ];
    assert_eq!(unpack(&tar(top)).unwrap(), wanted());
    assert_eq!(unpack(&gz(&tar(top))).unwrap(), wanted());
    // In its one folder, as `tar -c reach` and a zip program pack it.
    let folder: &[(&str, &[u8])] = &[
        ("reach/extension.yaml", MANIFEST),
        ("reach/blueprints/open.js", SCRIPT),
        ("reach/blueprints/prompts/ask.md", b"Ask.\n"),
    ];
    assert_eq!(unpack(&tar(folder)).unwrap(), wanted());
    assert_eq!(unpack(&zip(folder, true)).unwrap(), wanted());
    assert_eq!(unpack(&zip(folder, false)).unwrap(), wanted());
}

#[test]
fn what_could_not_be_a_package_is_refused_each_in_a_sentence() {
    let refused = |bytes: Vec<u8>| unpack(&bytes).unwrap_err();
    let said = refused(tar(&[("extension.yaml", MANIFEST), ("../outside.js", SCRIPT)]));
    assert!(said.contains("`../outside.js`, which would be put outside the package"), "{said}");
    let said = refused(tar(&[("extension.yaml", MANIFEST), ("blueprints/open.js", b"->/etc/passwd")]));
    assert!(said.contains("is not a plain file or folder"), "{said}");
    let said = refused(tar(&[("one/extension.yaml", MANIFEST), ("two/extension.yaml", MANIFEST)]));
    assert!(said.contains("holds no `extension.yaml`, at its top or in its one folder"), "{said}");
    let said = refused(b"extension: reach\n".to_vec());
    assert!(said.contains("a .tar, a .tar.gz (.tgz) or a .zip"), "{said}");
    // A byte changed in what a zip holds is caught by its own check.
    let mut damaged = zip(&[("extension.yaml", MANIFEST)], false);
    let at = damaged.windows(5).position(|five| five == b"title").unwrap();
    damaged[at] = b'T';
    assert!(refused(damaged).contains("it was damaged"));
    let mut cut = tar(&[("extension.yaml", MANIFEST)]);
    cut.truncate(600);
    assert!(refused(cut).contains("not a whole tar"));
    let said = refused(zip(&[("extension.yaml", &[0xff, 0xfe])], false));
    assert!(said.contains("`extension.yaml` in the archive is not text"), "{said}");
}

#[test]
fn an_archives_hash_is_its_own_and_a_folders_is_what_sha256sum_prints_of_its_files_hashed_again() {
    assert_eq!(sha256(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    // `sha256sum blueprints/open.js extension.yaml | sha256sum`, run in the folder.
    let beside = BTreeMap::from([("blueprints/open.js".to_string(), "var meta = {};\n".to_string())]);
    assert_eq!(
        files("extension: reach\n", &beside),
        "79a6782f64d0a927ecd92323cfe2256df5898032705d4f935f4a7c53ffaffdd6"
    );
    let actual = sha256(b"x");
    assert_eq!(matches("archive", None, &actual), Ok(()));
    assert_eq!(matches("archive", Some(&format!(" {} ", actual.to_uppercase())), &actual), Ok(()));
    let other = sha256(b"y");
    let said = matches("archive", Some(&other), &actual).unwrap_err();
    assert!(
        said.contains(&format!("the archive's SHA-256 is {actual}, not the {other} it was given with"))
            && said.ends_with("Nothing was installed."),
        "{said}"
    );
    assert!(matches("archive", Some("abc"), &actual).unwrap_err().contains("is not a SHA-256"));
}
