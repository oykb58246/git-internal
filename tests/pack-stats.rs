use std::{fs, path::PathBuf};

use git_internal::{
    errors::GitError,
    hash::{HashKind, set_hash_kind_for_test},
    internal::pack::{Pack, PackStats},
};

fn pack_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/packs")
        .join(name)
}

#[test]
fn pack_stats_counts_existing_pack() -> Result<(), GitError> {
    let _guard = set_hash_kind_for_test(HashKind::Sha1);

    let stats = Pack::stats(pack_path("ref-delta-sha1.pack"))?;

    assert!(stats.total > 0);
    assert_eq!(
        stats.commits + stats.trees + stats.blobs + stats.tags + stats.deltas,
        stats.total
    );
    assert_ne!(stats, PackStats::default());

    Ok(())
}

#[test]
fn pack_stats_returns_error_for_missing_file() {
    let _guard = set_hash_kind_for_test(HashKind::Sha1);

    let err = Pack::stats(pack_path("missing.pack")).expect_err("missing pack should fail");

    assert!(matches!(err, GitError::IOError(_)));
}

#[test]
fn pack_stats_returns_error_for_invalid_header() {
    let _guard = set_hash_kind_for_test(HashKind::Sha1);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("invalid.pack");
    fs::write(&path, b"not a pack file").unwrap();

    let err = Pack::stats(path).expect_err("invalid pack should fail");

    assert!(matches!(
        err,
        GitError::InvalidPackHeader(_) | GitError::InvalidPackFile(_)
    ));
}
