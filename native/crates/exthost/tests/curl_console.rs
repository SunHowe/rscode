//! On Windows every Marketplace query spawns `curl.exe`, and a console window on that child takes focus from the
//! Extensions search box (rscode#356). Run the real request path against a `curl.exe` that reports whether it has a
//! console window.

#![cfg(windows)]

use std::path::PathBuf;

use exthost::request::{Request, SessionProxy, request, set_session_proxy};

#[test]
fn curl_is_started_without_a_console_window() {
    let probe = PathBuf::from(env!("CARGO_BIN_EXE_exthost-curl-probe"));
    // Rust searches the directory of the running executable before System32, so the request's `curl` resolves to this
    // copy of the probe. The directory belongs to this test binary alone.
    let curl = std::env::current_exe().unwrap().parent().unwrap().join("curl.exe");
    std::fs::copy(&probe, &curl).unwrap();
    // A direct session proxy keeps Windows from reading the IE or PAC settings: the local `curl.exe` is the whole test.
    set_session_proxy(SessionProxy { rules: String::new(), bypass_rules: String::new() });
    let result = request(&Request::get("http://example.invalid/extensionquery"));
    let _ = std::fs::remove_file(&curl);

    let response = result.expect("curl.exe runs without a console window");
    assert_eq!(response.status, 200);
}
