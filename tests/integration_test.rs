//! Integration tests for sigmaos-repod.

use repod::{parse_config, parse_db, render_db, DbEntry, RepodDb};

#[test]
fn test_config_and_db_workflow() {
    let cfg = parse_config("url=https://m/\nrepos=extra,core\narches=x86_64\n").unwrap();
    assert_eq!(cfg.repos, vec!["extra", "core"]);

    let mut db = RepodDb::default();
    db.entries.insert(
        "extra/os/x86_64".into(),
        vec![DbEntry {
            name: "foo".into(),
            version: "1.0-1".into(),
            arch: "x86_64".into(),
            repo_path: "extra/os/x86_64".into(),
            filename: "foo-1.0-1-x86_64.pkg.tar.zst".into(),
        }],
    );
    let text = render_db(&db);
    let parsed = parse_db(&text).unwrap();
    assert_eq!(parsed.in_repo("extra/os/x86_64")[0].name, "foo");
}

#[test]
fn test_db_entry_fields() {
    let e = DbEntry {
        name: "a".into(),
        version: "1-1".into(),
        arch: "any".into(),
        repo_path: "extra/os/x86_64".into(),
        filename: "a-1-1-any.pkg.tar.zst".into(),
    };
    assert_eq!(e.arch, "any");
}
