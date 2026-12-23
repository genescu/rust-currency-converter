//! The `exchange` binary itself: exit codes and output for cases that need
//! no network.

use std::process::{Command, Output};

fn exchange(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_exchange"))
        .args(args)
        .output()
        .expect("run exchange")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn unknown_currency_gives_a_clear_message_and_exit_code_2() {
    for (args, code) in [
        (["1", "abc", "to", "eur"], "ABC"),
        (["1", "usd", "to", "xyz"], "XYZ"),
    ] {
        let out = exchange(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        let stderr = text(&out.stderr);
        assert!(
            stderr.starts_with(&format!("error: Unknown currency: {code}\n")),
            "{stderr}"
        );
        assert!(stderr.contains("exchange --list"), "{stderr}");
    }
}

#[test]
fn list_prints_the_supported_codes() {
    let out = exchange(&["--list"]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = text(&out.stdout);
    for code in ["BTC  Bitcoin", "ETH  Ethereum", "XMR  Monero", "EUR", "USD"] {
        assert!(stdout.contains(code), "{code}");
    }
}

#[test]
fn help_exits_0_and_bad_arguments_exit_2() {
    let help = exchange(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(text(&help.stdout).starts_with("Usage: exchange"));

    let bad = exchange(&["100", "usd"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(text(&bad.stderr).contains("Usage: exchange"));
}

#[test]
fn same_currency_needs_no_network() {
    let out = exchange(&["0.5", "btc", "to", "BTC"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(text(&out.stdout), "0.50 BTC = 0.50 BTC\n");
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_text_gives_an_error_not_a_crash() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let out = Command::new(env!("CARGO_BIN_EXE_exchange"))
        .args([
            OsStr::new("1"),
            OsStr::from_bytes(b"us\xff"),
            OsStr::new("to"),
            OsStr::new("eur"),
        ])
        .output()
        .expect("run exchange");

    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = text(&out.stderr);
    assert!(
        stderr.starts_with("error: argument 'us\u{fffd}' is not valid text (UTF-8)\n"),
        "{stderr}"
    );
    assert!(stderr.contains("Usage: exchange"), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

#[test]
fn a_closed_output_pipe_ends_quietly() {
    use std::io::Read;
    use std::process::Stdio;

    for args in [["--list"], ["--help"]] {
        // Close the read end before the program starts. Dropping a piped stdout after
        // `spawn()` races with the child: when it writes first, the write lands in the
        // pipe buffer and the broken-pipe path is never taken.
        let (reader, writer) = std::io::pipe().expect("create pipe");
        drop(reader);
        let mut child = Command::new(env!("CARGO_BIN_EXE_exchange"))
            .args(args)
            .stdout(writer)
            .stderr(Stdio::piped())
            .spawn()
            .expect("run exchange");
        let mut stderr = String::new();
        child
            .stderr
            .take()
            .expect("stderr")
            .read_to_string(&mut stderr)
            .expect("read stderr");
        let status = child.wait().expect("wait");

        assert_eq!(status.code(), Some(0), "{args:?}: {stderr}");
        assert!(stderr.is_empty(), "{args:?}: {stderr}");
    }
}
