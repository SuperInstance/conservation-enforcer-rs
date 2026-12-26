use conservation_enforcer::{assemble, policies, ConservationEnforcer, FluxVM};
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn violation_code_names_the_broken_law() {
    let mut e = ConservationEnforcer::new(policies::repetition_policy(300), 100);
    let v = e.enforce("q", "no no no no no no").violation.unwrap();
    assert_eq!(v.code, 2);
}

#[test]
fn malformed_bytecode_is_an_error_not_a_panic() {
    // truncated, bad register, jump outside the program
    for code in [
        &[0x2B][..],
        &[0x0E, 16],
        &[0x01, 0, 200],
        &[0x04, 0, 100, 0],
    ] {
        let r = catch_unwind(AssertUnwindSafe(|| FluxVM::new().run(code)));
        assert!(matches!(r, Ok(Err(_))), "{code:?}");
    }
}

#[test]
fn missing_operands_and_large_immediates_are_errors() {
    for src in [
        "MOV R1",
        "IADD R1, R2",
        "MOVI R0",
        "MOVI R0, 100000",
        "MOVI R0, -1",
        "HALT R0",
        "JMP",
    ] {
        let r = catch_unwind(|| assemble(src));
        assert!(matches!(r, Ok(Err(_))), "{src}");
    }
}

#[test]
fn policy_limits_outside_the_range_do_not_wrap() {
    let text = "one two three four five six seven eight";
    // -1 used to become 65535, 65636 used to become 100.
    let mut e = ConservationEnforcer::new(policies::repetition_policy(-1), 100);
    assert!(!e.enforce("q", text).allowed);
    let mut e = ConservationEnforcer::new(policies::length_budget_policy(65_537), 100);
    assert!(e.enforce("q", text).allowed);
}

#[test]
fn length_limit_uses_max_tokens() {
    let mut e = ConservationEnforcer::new(policies::length_budget_policy(10), 1000);
    assert!(e.enforce("q", &"a".repeat(40)).allowed);
    assert!(!e.enforce("q", &"a".repeat(2000)).allowed);
}

#[test]
fn an_empty_policy_blocks() {
    let mut e = ConservationEnforcer::new(Vec::new(), 100);
    assert!(!e.enforce("q", "anything").allowed);
}

#[test]
fn extreme_budgets_do_not_overflow() {
    let mut e = ConservationEnforcer::new(policies::budget_decay_policy(50, 10, 100), i64::MAX);
    e.replenish_budget(1);
    assert!(e.enforce("q", "a").allowed);
}
