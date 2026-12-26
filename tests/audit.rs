use conservation_enforcer_rs::ConservationEnforcer;

fn run(path: Option<String>) -> conservation_enforcer_rs::EnforcementResult {
    ConservationEnforcer::new(vec![0x80], 1000, None, true, path)
        .unwrap()
        .enforce("q", "a")
}

#[test]
fn an_unwritable_audit_is_reported() {
    let dir = std::env::temp_dir().join("no-such-dir-for-audit/audit.jsonl");
    assert!(run(Some(dir.to_string_lossy().into_owned()))
        .audit_error
        .is_some());
    assert!(run(None).audit_error.is_some());
}

#[test]
fn a_written_audit_has_no_error() {
    let path = std::env::temp_dir().join(format!("audit-ok-{}.jsonl", std::process::id()));
    let r = run(Some(path.to_string_lossy().into_owned()));
    assert_eq!(r.audit_error, None);
    assert_eq!(std::fs::read_to_string(&path).unwrap().lines().count(), 1);
    std::fs::remove_file(path).unwrap();
}
