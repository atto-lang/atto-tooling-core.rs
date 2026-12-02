use std::io::Write;
use std::process::{Command, Output, Stdio};

fn invoke(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_atto-tooling-core"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("launch tool");
    if let Err(error) = child
        .stdin
        .take()
        .expect("pipe stdin")
        .write_all(input.as_bytes())
    {
        assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    }
    child.wait_with_output().expect("collect output")
}

fn check(args: &[&str], input: &str, code: i32, expected: &str) {
    let result = invoke(args, input);
    let stderr = String::from_utf8(result.stderr).expect("UTF-8 diagnostics");
    assert_eq!(result.status.code(), Some(code), "{stderr}");
    if code == 2 {
        assert!(
            result.stdout.is_empty(),
            "invalid input published partial stdout"
        );
        assert!(
            stderr.contains(expected),
            "expected {expected:?} in {stderr:?}"
        );
    } else {
        assert!(stderr.is_empty(), "{stderr}");
        assert_eq!(String::from_utf8(result.stdout).unwrap(), expected);
    }
}

#[test]
fn computes_utf16_column_after_crlf() {
    check(&["8"], "a🧪\r\nz", 0, "line=1 utf16_column=1\n");
}

#[test]
fn rejects_interior_byte_offset() {
    check(&["2"], "a🧪\n", 2, "outside a UTF-8 boundary");
}

#[test]
fn rejects_oversized_standard_input_before_parsing() {
    check(
        &["5"],
        &" ".repeat(1024 * 1024 + 1),
        2,
        "input exceeds 1048576 bytes",
    );
}

#[test]
fn recognizes_both_sides_of_crlf_and_lone_cr() {
    check(&["6"], "a🧪\r\nz", 0, "line=0 utf16_column=3\n");
    check(&["2"], "a\rb", 0, "line=1 utf16_column=0\n");
}
