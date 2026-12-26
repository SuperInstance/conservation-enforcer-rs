# Changelog

## 0.2.0

- `Violation.code` is the number of the broken law, not the VM return value.
- Malformed bytecode returns `VmError::MalformedBytecode` (new variant) instead of panicking.
- An empty policy, or one that fails to run, blocks the reply.
- The assembler rejects missing or extra operands and out-of-range immediates.
- Policy limits are held to 0..=65535 instead of wrapping; `max_expansion` is at most 1000.
- Long replies are judged in reasonable time.
- Audit lines stay valid JSON for any reason text.
- Large budgets no longer overflow.
- `AuditLog::log` returns a `Result`; `audit_failures()` counts lost entries.
