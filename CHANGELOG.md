# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0]

### Changed (behaviour)
- The licence is MIT everywhere.
- A policy that does not reach `HALT` is blocked with violation code 4. This includes an empty policy, which used to allow everything.
- `EnforcementResult` has a new field, `audit_error`. It is set when auditing is enabled and the verdict was not written. Before, the error was dropped.
- `replenish_budget` saturates instead of overflowing.

### Added
- `cycle_limit_per_call()`.

### Documentation
- The text is never inspected, and the budget is a limit per call that is not used up.
- The README example compiles.

## [0.1.1] - 2026-07-22

### Added
- CHANGELOG.md following Keep-A-Changelog format
- Regression test for cycle-budget tracking on empty policy (empty_policy_with_zero_budget_denies)

### Changed
- Bumped version to 0.1.1

## [0.1.0] - Initial Release

First published release to crates.io:
- FluxVM 0.1.1 API alignment
- 7 unit tests covering core enforcement behavior
- ConservationEnforcer with policy bytecode execution, budget tracking, and audit logging
