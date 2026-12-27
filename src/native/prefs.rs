use std::{env, fs, io, path::PathBuf};
use winsaver::Settings;

fn path() -> io::Result<PathBuf> {
    let base = env::var_os("LOCALAPPDATA")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is unavailable"))?;
    Ok(PathBuf::from(base).join("Nocturne").join("settings.ini"))
}

pub fn load() -> Settings {
    path()
        .and_then(fs::read_to_string)
        .map(|raw| Settings::parse(&raw))
        .unwrap_or_default()
}

pub fn save(settings: Settings) -> io::Result<()> {
    let path = path()?;
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, settings.encode())?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(tmp);
        return Err(e);
    }
    Ok(())
}

pub fn install(owner: windows::Win32::Foundation::HWND, settings: Settings) -> io::Result<()> {
    use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
    let answer = unsafe {
        MessageBoxW(
            Some(owner),
            w!(
                "Save your settings and set Nocturne as the Windows screen saver for this account?\n\nA copy goes in %LOCALAPPDATA%\\Nocturne. Choose the wait time in the Windows dialog. Your display sleep timer stays unchanged."
            ),
            w!("Set up Nocturne"),
            MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2,
        )
    };
    if answer != IDYES {
        return Ok(());
    }
    save(settings)?;
    let file = path()?.with_file_name("Nocturne.scr");
    let source = env::current_exe()?;
    if source != file && fs::canonicalize(&file).ok() != Some(fs::canonicalize(&source)?) {
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        fs::copy(source, &tmp)?;
        if let Err(err) = fs::rename(&tmp, &file) {
            let _ = fs::remove_file(tmp);
            return Err(err);
        }
    }
    let windows =
        env::var_os("SystemRoot").ok_or_else(|| io::Error::other("Windows folder unavailable"))?;
    std::process::Command::new(PathBuf::from(windows).join("System32").join("rundll32.exe"))
        .arg("desk.cpl,InstallScreenSaver")
        .arg(file)
        .spawn()?;
    Ok(())
}
