use std::io::Write;
use std::process::{Command, Output, Stdio};

fn run_repl(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rucco"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn compiles_forms_across_input_lines_and_skips_trivia() {
    let output =
        run_repl("\n; only a comment\n(if t ; test\n 'yes\n\n 'no)\n' ; prefix\n(a . b)\n");
    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty(), "{:?}", output);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "((ldc t) (sel ((ldc yes) (join)) ((ldc no) (join))) (stop))\n((ldc (a . b)) (stop))\n"
    );
}

#[test]
fn recovers_after_reader_and_compiler_errors() {
    let output = run_repl(")\n(unsupported 2)\n(quote)\n1 2\n42\n");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "((ldc 42) (stop))\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Unexpected character ')'"), "{stderr}");
    assert!(stderr.contains("Unsupported form: unsupported"), "{stderr}");
    assert!(
        stderr.contains("quote: wrong number of arguments"),
        "{stderr}"
    );
    assert!(
        stderr.contains("Expected one form, found trailing input"),
        "{stderr}"
    );
}

#[test]
fn eof_reports_an_unfinished_form_instead_of_silently_discarding_it() {
    let output = run_repl("(if t\n 1\n");
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("Unexpected end of input"));
}
