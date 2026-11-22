#![cfg(all(windows, feature = "hosted-windows-tests"))]
use dh_runtime::{locale::Language, sandbox};
use std::{fs, path::PathBuf};

#[test]
fn hosted_windows_rejects_source_hardlinks_as_database_targets() {
    sandbox::ensure(Language::En).unwrap();
    assert!(
        sandbox::allowed_root(&fs::canonicalize(&sandbox::fixture_roots()[0]).unwrap()).unwrap()
    );
    let roots = sandbox::fixture_roots();
    let source = roots[0].join("state-link-source.txt");
    fs::write(&source, b"source bytes").unwrap();
    let alias = sandbox::state_base().join("state-link-alias.sqlite");
    fs::hard_link(&source, &alias).unwrap();
    assert!(sandbox::database_path(&alias, true, Language::En).is_err());
    assert_eq!(fs::read(&source).unwrap(), b"source bytes");
}

#[test]
fn hosted_windows_paths_cannot_escape_fixture_and_state_boundaries() {
    sandbox::ensure(Language::En).unwrap();
    assert!(!sandbox::allowed_root(&PathBuf::from(std::env::var("WINDIR").unwrap())).unwrap());
    assert!(!sandbox::allowed_root(&sandbox::fixture_roots()[0].join("../state")).unwrap());
    assert!(
        sandbox::database_path(
            &sandbox::fixture_roots()[0].join("scan.sqlite"),
            true,
            Language::En
        )
        .is_err()
    );
    assert!(
        sandbox::database_path(
            &sandbox::state_base().join("../outside.sqlite"),
            true,
            Language::En
        )
        .is_err()
    );
}
