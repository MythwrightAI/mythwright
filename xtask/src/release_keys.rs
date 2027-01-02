//! Every public set is retained. Check the shape here, and the signatures
//! themselves with the product verifier in the CLI suite.
use crate::gates::GateResult;
use crate::repo::Repo;
use std::collections::BTreeMap;
use xtask::sha256::hex;

fn check(mut files: BTreeMap<String, Vec<u8>>, reasons: &str, id: &str) -> Option<usize> {
    let current = files.remove("current")?;
    let explained = |bytes: &[u8]| {
        let prefix = format!("{} ", hex(bytes));
        reasons.lines().any(|line| line.strip_prefix(&prefix).is_some_and(|why| !why.trim().is_empty()))
    };
    if current.is_empty() {
        return (files.is_empty() && explained(&current) && reasons.lines().count() == 1).then_some(0);
    }
    let mut n = 0;
    let mut last = Vec::new();
    while let Some(bytes) = files.remove(&format!("{}.list", n + 1)) {
        n += 1;
        let start = format!("# a signed list of files, format 1\n# keys {id} {n}\n# release ");
        if !bytes.starts_with(start.as_bytes()) {
            return None;
        }
        if !explained(&bytes)
            && (n == 1
                || files.remove(&format!("{n}.list.ed25519"))?.len() != 64
                || files.remove(&format!("{n}.list.ml-dsa-65"))?.len() != 3309)
        {
            return None;
        }
        last = bytes;
    }
    (files.is_empty() && last == current).then_some(n)
}

pub fn gate(repo: &Repo) -> GateResult {
    let one = BTreeMap::from([("current".into(), Vec::new())]);
    let why = format!("{} test", hex(&[]));
    let mut edited = one.clone();
    edited.insert("current".into(), vec![1]);
    if check(one, &why, "thing") != Some(0) || check(edited, &why, "thing").is_some() {
        return Err(vec!["The release key canary failed.".into()]);
    }
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(repo.root.join("release-keys")).map_err(|e| vec![e.to_string()])? {
        let entry = entry.map_err(|e| vec![e.to_string()])?;
        if !entry.file_type().is_ok_and(|t| t.is_file()) {
            return Err(vec!["Only plain key files belong in release-keys.".into()]);
        }
        files.insert(
            entry.file_name().to_string_lossy().into_owned(),
            std::fs::read(entry.path()).map_err(|e| vec![e.to_string()])?,
        );
    }
    let reasons = repo.read("contract/release-keys.txt").unwrap_or_default();
    let id = repo.brand("id").unwrap_or_default();
    check(files,&reasons,&id).map(|n|format!("{n} public sets")).ok_or_else(||vec!["release-keys/current must match the last numbered keys list. Keep both signatures or record its SHA-256 and a reason in contract/release-keys.txt.".into()])
}
