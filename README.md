# conservation-enforcer-rs

Rust implementation of the Conservation Enforcer for FLUX bytecode conservation-law enforcement.

## Description

This library runs a FLUX bytecode policy and passes LLM output through only if the policy halts within a cycle limit. It is inspired by the Python `conservation-enforcer` package.

## What is judged

- The policy reaches `HALT` without a VM error.
- It takes no more cycles than the limit.

## What is not judged

- **The text.** The policy never sees the prompt or the output. Every text gets the same verdict. This is not a content filter.
- **Use over time.** The budget is a limit for each call. Calls do not use it up. `remaining_budget` returns that limit.
- **Agent messaging.** The VM ignores `TELL`, `ASK`, `DELEGATE` and `BROADCAST`.

If auditing is on and the log cannot be written, the verdict carries `audit_error`. `allowed` is not changed, so check the field if the log matters.

This crate is not `si-conservation-enforcer`, which is a different crate with its own policies.

## Installation

Add this to your `Cargo.toml`:

```toml
conservation-enforcer-rs = "0.2"
```

## Usage

```rust
use conservation_enforcer_rs::ConservationEnforcer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The smallest policy that passes: HALT.
    let policy_bytecode = vec![0x80];
    let mut enforcer = ConservationEnforcer::new(
        policy_bytecode,
        1000,  // cycle limit per call
        None,  // correction template (use default)
        false, // enable_audit
        None,  // audit_path
    )?;

    let result = enforcer.enforce("What is AI?", "AI is intelligent.");
    if result.allowed {
        println!("Allowed: {}", result.output);
    } else {
        println!("Blocked: {:?}", result.violation);
    }
    Ok(())
}
```

## License

Licensed under either of

* Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
* MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
