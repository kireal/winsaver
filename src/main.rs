#![cfg_attr(windows, windows_subsystem = "windows")]

mod args;
#[cfg(windows)]
mod native;

#[cfg(windows)]
fn main() {
    let args: Vec<_> = std::env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    let Some(mode) = args::Mode::parse(&args) else {
        return;
    };
    if let Err(err) = native::run(mode)
        && matches!(mode, args::Mode::Gallery(_))
    {
        native::report_error(
            None,
            &format!("Nocturne couldn't open the gallery.\n\n{err}"),
        );
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Nocturne requires Windows 10 or 11 with Direct3D 11.");
}
