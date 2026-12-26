use conservation_enforcer_rs::ConservationEnforcer;

const HALT: u8 = 0x80;

fn enforcer(policy: Vec<u8>) -> ConservationEnforcer {
    ConservationEnforcer::new(policy, 1000, None, false, None).unwrap()
}

#[test]
fn an_empty_policy_blocks() {
    let r = enforcer(vec![]).enforce("q", "a");
    assert!(!r.allowed);
    assert_eq!(r.violation.unwrap().code, 4);
}

#[test]
fn a_policy_that_never_reaches_halt_blocks() {
    // NOP and fall off the end; a truncated MOVI; a jump past the end.
    for policy in [vec![0x00], vec![0x2B, 0], vec![0x04, 0, 100, 0, HALT]] {
        let r = enforcer(policy.clone()).enforce("q", "a");
        assert!(!r.allowed, "{policy:?}");
        assert_eq!(r.violation.unwrap().code, 4);
    }
}

#[test]
fn a_halting_policy_allows() {
    let r = enforcer(vec![0x00, HALT]).enforce("q", "a");
    assert!(r.allowed);
    assert_eq!(r.output, "a");
}

#[test]
fn replenishing_cannot_wrap_the_limit() {
    let mut e = enforcer(vec![HALT]);
    e.replenish_budget(i64::MAX);
    assert_eq!(e.remaining_budget(), i64::MAX);
}
