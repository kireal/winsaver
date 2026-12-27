mod gallery;
mod pacing;
mod prefs;
mod saver;
mod window;

use crate::args::Mode;
use windows::{
    Win32::{Foundation::HWND, System::Com::*, UI::WindowsAndMessaging::*},
    core::{HSTRING, Result, w},
};
use winsaver::gpu::Renderer;

pub fn report_error(owner: Option<HWND>, text: &str) {
    unsafe {
        let _ = MessageBoxW(
            owner,
            &HSTRING::from(text),
            w!("Nocturne"),
            MB_OK | MB_ICONERROR,
        );
    }
}

pub fn run(mode: Mode) -> Result<()> {
    let hwnd = |id| HWND(id as *mut std::ffi::c_void);
    if let Mode::Preview(parent) = mode
        && !window::valid(hwnd(parent))
    {
        return Ok(());
    }
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let result = (|| {
        window::register()?;
        let settings = prefs::load();
        let gpu = Renderer::new()?;
        match mode {
            Mode::Gallery(parent) => gallery::run(
                &gpu,
                settings,
                parent.map(hwnd).filter(|h| window::valid(*h)),
            ),
            Mode::Saver => saver::run(&gpu, settings, None, false),
            Mode::Preview(parent) => saver::run(&gpu, settings, Some(hwnd(parent)), false),
        }
    })();
    unsafe {
        CoUninitialize();
    }
    result
}
