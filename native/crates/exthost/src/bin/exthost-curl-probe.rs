//! Stands in for `curl.exe` in the Windows console-window test: it reports a successful, empty response when Windows
//! gives it no console window and fails when a console window is attached.

#[cfg(windows)]
fn main() {
    use std::io::Write;

    use windows_sys::Win32::System::Console::GetConsoleWindow;

    // SAFETY: GetConsoleWindow takes no arguments and only reads the process's console state; no pointer passes.
    if unsafe { GetConsoleWindow() }.is_null() {
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(b"200");
        let _ = stdout.flush();
        return;
    }
    eprintln!("exthost-curl-probe: curl.exe ran with a console window");
    std::process::exit(1);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("exthost-curl-probe: the console-window probe runs on Windows only");
    std::process::exit(1);
}
