//! Exercise the actual screen saver executable on a temporary, noninteractive
//! desktop. No switching desktops, real input, or writes to user preferences.
#![cfg(windows)]
use std::{
    env, fs, io,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    thread::sleep,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromWindow},
        System::{ProcessStatus::*, StationsAndDesktops::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::{HSTRING, PWSTR, w},
};

struct Desktop {
    old: HDESK,
    test: HDESK,
    name: String,
    dir: PathBuf,
}

impl Desktop {
    fn new() -> io::Result<Self> {
        let name = format!("NocturneTest{}", std::process::id());
        let dir = env::temp_dir().join(&name);
        fs::create_dir(&dir)?;
        let exe = env::var_os("NOCTURNE_TEST_BINARY")
            .unwrap_or_else(|| env!("CARGO_BIN_EXE_nocturne").into());
        fs::copy(exe, dir.join("Nocturne.scr"))?;
        unsafe {
            let old = GetThreadDesktop(GetCurrentThreadId())?;
            let access = DESKTOP_CREATEWINDOW.0
                | DESKTOP_READOBJECTS.0
                | DESKTOP_WRITEOBJECTS.0
                | DESKTOP_ENUMERATE.0
                | DESKTOP_CREATEMENU.0;
            let test = CreateDesktopW(
                &HSTRING::from(&name),
                None,
                None,
                DESKTOP_CONTROL_FLAGS(0),
                access,
                None,
            )?;
            SetThreadDesktop(test)?;
            Ok(Self {
                old,
                test,
                name,
                dir,
            })
        }
    }

    fn start(&self, args: &str) -> io::Result<Child> {
        let exe = self.dir.join("Nocturne.scr");
        let cmd = format!("\"{}\" {args}", exe.display());
        let mut cmd: Vec<u16> = cmd.encode_utf16().chain([0]).collect();
        let mut desktop: Vec<_> = self.name.encode_utf16().chain([0]).collect();
        let mut process = PROCESS_INFORMATION::default();
        let info = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            lpDesktop: PWSTR(desktop.as_mut_ptr()),
            ..Default::default()
        };
        let mut vars = Vec::new();
        for (k, v) in env::vars_os() {
            vars.extend(k.encode_wide());
            vars.push('=' as u16);
            let val = if k.eq_ignore_ascii_case("LOCALAPPDATA") {
                self.dir.as_os_str()
            } else {
                &v
            };
            vars.extend(val.encode_wide());
            vars.push(0);
        }
        vars.push(0);
        unsafe {
            CreateProcessW(
                &HSTRING::from(exe.as_os_str()),
                Some(PWSTR(cmd.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_UNICODE_ENVIRONMENT,
                Some(vars.as_ptr().cast()),
                None,
                &info,
                &mut process,
            )?;
            CloseHandle(process.hThread)?;
        }
        Ok(Child(process.hProcess, process.dwProcessId))
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            let _ = SetThreadDesktop(self.old);
            let _ = CloseDesktop(self.test);
        }
        let _ = fs::remove_file(self.dir.join("Nocturne.scr"));
        let _ = fs::remove_file(self.dir.join("Nocturne/settings.ini"));
        let _ = fs::remove_dir(self.dir.join("Nocturne"));
        let _ = fs::remove_dir(&self.dir);
    }
}

struct Child(HANDLE, u32);
impl Child {
    fn check_displays(&self) {
        let expected = unsafe { GetSystemMetrics(SM_CMONITORS) };
        let mut found = Vec::new();
        until("one borderless window per display", || unsafe {
            found.clear();
            let mut previous = None;
            while let Ok(hwnd) = FindWindowExW(None, previous, w!("Nocturne.ScreenSaver"), None) {
                previous = Some(hwnd);
                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid != self.1 || !IsWindowVisible(hwnd).as_bool() {
                    continue;
                }
                let mut outer = RECT::default();
                GetWindowRect(hwnd, &mut outer).unwrap();
                let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
                let mut info = MONITORINFO {
                    cbSize: size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                GetMonitorInfoW(monitor, &mut info).ok().unwrap();
                assert_eq!(outer, info.rcMonitor);
                assert!(!found.contains(&outer));
                found.push(outer);
            }
            found.len() == expected as usize
        });
        println!("Verified {} full-screen windows at {found:?}", found.len());
    }

    fn window(&self, parent: Option<HWND>) -> HWND {
        let mut result = None;
        until("visible Nocturne window", || unsafe {
            assert_eq!(
                WaitForSingleObject(self.0, 0),
                WAIT_TIMEOUT,
                "saver exited early"
            );
            let Ok(hwnd) = FindWindowExW(parent, None, w!("Nocturne.ScreenSaver"), None) else {
                return false;
            };
            let mut pid = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == self.1 && IsWindowVisible(hwnd).as_bool() {
                result = Some(hwnd);
            }
            result.is_some()
        });
        result.unwrap()
    }

    fn expect_exit(&self) {
        unsafe {
            assert_eq!(
                WaitForSingleObject(self.0, 3000),
                WAIT_OBJECT_0,
                "exit timed out"
            );
            let mut code = 1;
            GetExitCodeProcess(self.0, &mut code).unwrap();
            assert_eq!(code, 0);
        }
    }

    fn cpu(&self) -> f64 {
        let [mut created, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        unsafe {
            GetProcessTimes(self.0, &mut created, &mut exited, &mut kernel, &mut user).unwrap();
        }
        let ticks = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) + u64::from(t.dwLowDateTime);
        (ticks(kernel) + ticks(user)) as f64 * 1e-7
    }

    fn usage(&self) {
        sleep(Duration::from_millis(700));
        let t = Instant::now();
        let start = self.cpu();
        sleep(Duration::from_secs(4));
        let cpu = (self.cpu() - start) * 100. / t.elapsed().as_secs_f64();
        let mut memory = PROCESS_MEMORY_COUNTERS::default();
        unsafe {
            GetProcessMemoryInfo(
                self.0,
                &mut memory,
                size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            )
            .unwrap();
        }
        println!(
            "CPU {cpu:.2}% of one logical processor, {:.1} MiB working set, {:.1} MiB private commit",
            memory.WorkingSetSize as f64 / 1048576.,
            memory.PagefileUsage as f64 / 1048576.
        );
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        unsafe {
            if WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT {
                let _ = TerminateProcess(self.0, 1);
                let _ = WaitForSingleObject(self.0, 3000);
            }
            let _ = CloseHandle(self.0);
        }
    }
}

fn until(description: &str, mut predicate: impl FnMut() -> bool) {
    let start = Instant::now();
    while !predicate() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "timed out waiting for {description}"
        );
        // Handle cross-process messages directed at the preview parent.
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        sleep(Duration::from_millis(20));
    }
}

fn message(hwnd: HWND, msg: u32, key: usize) {
    unsafe {
        PostMessageW(Some(hwnd), msg, WPARAM(key), LPARAM(0)).unwrap();
    }
}

fn size(hwnd: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut r).unwrap();
    }
    (r.right, r.bottom)
}

fn check_save(hwnd: HWND, path: &Path) {
    // Select the next scene and click Save in the DPI-scaled gallery.
    let (w, h) = size(hwnd);
    message(hwnd, WM_KEYDOWN, 0x27);
    let xy = (w * 890 / 1060) | ((h * 608 / 696) << 16);
    for msg in [WM_LBUTTONDOWN, WM_LBUTTONUP] {
        unsafe {
            PostMessageW(Some(hwnd), msg, WPARAM(0), LPARAM(xy as isize)).unwrap();
        }
    }
    until("preferences written", || path.is_file());
    let saved = fs::read_to_string(path).unwrap();
    assert!(saved.contains("scene=Umbra"));
    assert!(saved.contains("brightness=68"));
}

#[test]
#[ignore = "launches real .scr processes on a temporary Windows desktop"]
fn windows_protocol() -> io::Result<()> {
    let desktop = Desktop::new()?;
    let config = desktop.start("/c")?;
    let gallery = config.window(None);
    println!("Gallery opened at {:?}", size(gallery));
    check_save(gallery, &desktop.dir.join("Nocturne/settings.ini"));
    message(gallery, WM_KEYDOWN, 0x7a); // F11
    until("gallery hidden", || unsafe {
        !IsWindowVisible(gallery).as_bool()
    });
    config.check_displays();
    let full = config.window(None);
    message(full, WM_KEYDOWN, 0x1b);
    until("gallery restored", || unsafe {
        IsWindowVisible(gallery).as_bool()
    });
    message(gallery, WM_CLOSE, 0);
    config.expect_exit();

    unsafe {
        let parent = CreateWindowExW(
            WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!("Test preview host"),
            WS_POPUP | WS_VISIBLE,
            0,
            0,
            192,
            108,
            None,
            None,
            None,
            None,
        )?;
        let preview = desktop.start(&format!("/p {}", parent.0 as usize))?;
        let child = preview.window(Some(parent));
        assert_eq!(size(child), (192, 108));
        message(child, WM_KEYDOWN, 0x1b);
        SetWindowPos(parent, None, 0, 0, 326, 172, SWP_NOACTIVATE | SWP_NOZORDER)?;
        until("preview resizing", || size(child) == (326, 172));
        println!("Embedded preview resized to {:?}", size(child));
        DestroyWindow(parent)?;
        preview.expect_exit();
    }

    let long_run = env::var_os("NOCTURNE_SOAK").is_some();
    if long_run {
        fs::write(
            desktop.dir.join("Nocturne/settings.ini"),
            "shuffle=true\ninterval=30\nfps=30\nblack_after=5\n",
        )?;
    }
    let saver = desktop.start("/s")?;
    let screen = saver.window(None);
    saver.check_displays();
    assert!(size(screen).0 >= 320);
    message(screen, WM_DISPLAYCHANGE, 32);
    sleep(Duration::from_millis(100));
    saver.check_displays();
    if long_run {
        let start = Instant::now();
        for i in 0..10 {
            sleep(Duration::from_secs(i * 30 + 6).saturating_sub(start.elapsed()));
            assert_eq!(unsafe { WaitForSingleObject(saver.0, 0) }, WAIT_TIMEOUT);
            print!("Scene slot {}. ", i + 1);
            saver.usage();
        }
        sleep(Duration::from_secs(302).saturating_sub(start.elapsed()));
        let before = saver.cpu();
        sleep(Duration::from_secs(5));
        let diff = saver.cpu() - before;
        println!("Blackout consumed {diff:.4} CPU seconds over 5 seconds.");
        assert!(diff < 0.05);
        assert_eq!(unsafe { WaitForSingleObject(saver.0, 0) }, WAIT_TIMEOUT);
    } else {
        saver.usage();
    }
    message(screen, WM_KEYDOWN, 0x1b);
    saver.expect_exit();
    let second = desktop.start("/S")?;
    message(second.window(None), WM_LBUTTONDOWN, 0);
    second.expect_exit();
    let invalid = desktop.start("/p:0")?;
    invalid.expect_exit();
    Ok(())
}
