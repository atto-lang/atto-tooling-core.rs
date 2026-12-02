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
