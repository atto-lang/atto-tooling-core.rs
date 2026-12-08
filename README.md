# Convert source offsets to editor positions

A reusable Rust library converts a UTF-8 byte offset into a zero-based line and UTF-16 column. The CLI applies it to source on stdin.

## Input

Pass a decimal byte offset and pipe the source text to stdin. Interior UTF-8 bytes and offsets beyond the buffer are rejected.

## Run

```sh
cargo run --locked -- 5 < examples/input.txt
```

Expected stdout:

```text
line=0 utf16_column=3
```

Run the tests with `cargo test --locked`.

## Current scope

This crate provides coordinate conversion for editor adapters. Diagnostic schemas and cross-tool queries are future work.

## Input limits

Standard input is limited to 1 MiB.

## Repository-specific AI execution handoff (proposed)

### Scope and ownership

Shared tooling primitives: retain UTF-8 byte offsets as canonical source coordinates; editor adapters own presentation. Existing library `src/lib.rs` converts byte offsets to UTF-16 positions; `src/main.rs` provides bounded CLI.

### Architecture and integration

Proposed modules: coordinates.rs, revision.rs, diagnostic.rs, identity.rs; tests/fixtures/ for Unicode and source revisions. Coordinate with atto-index.rs, atto-lsp.rs, atto-tooling-protocol.rs and atto-spec. Proposed paths are not assertions about the current tree. Inspect existing source and reuse existing code before introducing new modules.

### Phased delivery

- [ ] Freeze current coordinate convention, including CR, LF, CRLF and interior-byte rejection.
- [ ] Add checked inverse position conversion with explicit CRLF ambiguity policy.
- [ ] Introduce digest-bound source revisions and diagnostics.
- [ ] Add compiler adapters and differential vectors.
- [ ] Qualify shared API and migration.

### Acceptance and verification

Exhaustively compare Unicode boundary cases against independent code-point/UTF-16 oracle; reject surrogate interiors, stale revisions and malformed offsets. Never assume a bijection at CRLF interior. Require deterministic diagnostic ordering.

Run applicable locked Rust tests, formatting and strict lint checks; record actual commands, toolchain, exact head/tree, test counts, negative controls and results. Record compiler parity separately for Java, Rust, LLVM, .NET, Cranelift, Wasm, JS, Forge and Wasmtime when applicable. Use [atto-spec](https://github.com/atto-lang/atto-spec), [compiler parity](https://github.com/atto-lang/atto-compilers-parity-testing) and [platform conformance](https://github.com/atto-lang/atto-platform-conformance). Host tests, bounded models, solver proofs and compiled guest tests are different evidence classes. UNKNOWN and zero-step CI are not PASS.

### AI agent instructions

Read [organization AGENTS.md](https://github.com/atto-lang/.github/blob/main/AGENTS.md) and local instructions; inspect current main and competing/legacy PRs. Stack dependent work, resolve conflicts semantically, and requalify changed trees. Use scoped draft PRs with evidence and explicit blockers. Alternate private CI requires independently authorized exact source/destination transfer and verified tree identity, never cross-org credentials. Do not bypass review or branch protections. Update this plan with exact evidence and next smallest independently testable slice.
