use std::cell::{Cell, RefCell};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{
            LibraryLoader::GetModuleHandleW, Power::*, SystemServices::GUID_CONSOLE_DISPLAY_STATE,
        },
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::{PCWSTR, Result, w},
};

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Gallery,
    Saver,
    Preview,
}

#[derive(Clone, Copy)]
pub enum Event {
    Move(i32, i32),
    Down(i32, i32),
    Up(i32, i32),
    Cancel,
    Key(u16, bool),
}

#[derive(Default)]
pub struct Signals {
    pub close: Cell<bool>,
    pub repaint: Cell<bool>,
    pub recheck_displays: Cell<bool>,
    pub off: Cell<bool>,
    pub hand: Cell<bool>,
    pub events: RefCell<Vec<Event>>,
}

struct State {
    kind: Kind,
    origin: POINT,
    signals: Signals,
}

pub struct Window {
    pub hwnd: HWND,
    state: Box<State>,
    notify: Option<HPOWERNOTIFY>,
}

const CLASS: PCWSTR = w!("Nocturne.ScreenSaver");
const WM_MOUSELEAVE: u32 = 0x02a3;

pub fn register() -> Result<()> {
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        // Win32 MAKEINTRESOURCEW passes integer resource IDs in the low word.
        let icon = LoadIconW(Some(instance), PCWSTR(101_usize as *const u16)).unwrap_or_default();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(procedure),
            hInstance: instance,
            lpszClassName: CLASS,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            hIcon: icon,
            hIconSm: icon,
            ..Default::default()
        };
        if RegisterClassExW(&wc) == 0 {
            return Err(windows::core::Error::from_thread());
        }
    }
    Ok(())
}

pub fn poll() -> bool {
    unsafe {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
            if msg.message == WM_QUIT {
                return false;
            }
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    true
}

pub fn valid(hwnd: HWND) -> bool {
    unsafe { !hwnd.is_invalid() && IsWindow(Some(hwnd)).as_bool() }
}

pub fn client(hwnd: HWND) -> Result<RECT> {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut r)?;
    }
    Ok(r)
}

pub fn monitors() -> Result<Vec<RECT>> {
    unsafe extern "system" fn collect(
        monitor: HMONITOR,
        _: HDC,
        _: *mut RECT,
        param: LPARAM,
    ) -> windows::core::BOOL {
        unsafe {
            let list = &mut *(param.0 as *mut Vec<RECT>);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                if info.dwFlags & MONITORINFOF_PRIMARY != 0 {
                    list.insert(0, info.rcMonitor);
                } else {
                    list.push(info.rcMonitor);
                }
            }
        }
        true.into()
    }
    let mut result = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM((&mut result as *mut Vec<RECT>) as isize),
        )
        .ok()?;
    }
    if result.is_empty() {
        return Err(E_FAIL.into());
    }
    Ok(result)
}

impl Window {
    pub fn gallery(owner: Option<HWND>, width: f32, height: f32) -> Result<Self> {
        let style = WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
        unsafe {
            let monitor = if let Some(owner) = owner {
                MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST)
            } else {
                let mut pointer = POINT::default();
                let _ = GetCursorPos(&mut pointer);
                MonitorFromPoint(pointer, MONITOR_DEFAULTTONEAREST)
            };
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(monitor, &mut info).ok()?;
            let mut dpi = GetDpiForSystem();
            let mut y_dpi = dpi;
            let _ = GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut y_dpi);
            let work = info.rcWork;
            let w = work.right - work.left;
            let h = work.bottom - work.top;
            let mut frame = RECT::default();
            AdjustWindowRectExForDpi(&mut frame, style, false, WINDOW_EX_STYLE::default(), dpi)?;
            let borders = (frame.right - frame.left, frame.bottom - frame.top);
            let scale = (dpi as f32 / 96.)
                .min((w - borders.0 - 24) as f32 / width)
                .min((h - borders.1 - 24) as f32 / height);
            let win_w = (width * scale).round() as i32 + borders.0;
            let win_h = (height * scale).round() as i32 + borders.1;
            let left = work.left + (w - win_w) / 2;
            let top = work.top + (h - win_h) / 2;
            let rect = RECT {
                left,
                top,
                right: left + win_w,
                bottom: top + win_h,
            };
            let win = Self::create(
                Kind::Gallery,
                rect,
                owner,
                style,
                WINDOW_EX_STYLE::default(),
            )?;
            set_dwm(win.hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, 1);
            set_dwm(win.hwnd, DWMWA_CAPTION_COLOR, 0x15110f);
            Ok(win)
        }
    }

    pub fn saver(rect: RECT) -> Result<Self> {
        let win = Self::create(
            Kind::Saver,
            rect,
            None,
            WS_POPUP,
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        )?;
        set_dwm(
            win.hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            DWMWCP_DONOTROUND.0,
        );
        Ok(win)
    }

    pub fn preview(parent: HWND) -> Result<Self> {
        Self::create(
            Kind::Preview,
            client(parent)?,
            Some(parent),
            WS_CHILD | WS_CLIPSIBLINGS,
            WS_EX_NOACTIVATE,
        )
    }

    fn create(
        kind: Kind,
        rect: RECT,
        parent: Option<HWND>,
        style: WINDOW_STYLE,
        ex: WINDOW_EX_STYLE,
    ) -> Result<Self> {
        unsafe {
            let mut origin = POINT::default();
            let _ = GetCursorPos(&mut origin);
            let state = Box::new(State {
                kind,
                origin,
                signals: Signals::default(),
            });
            let hwnd = CreateWindowExW(
                ex,
                CLASS,
                w!("Nocturne"),
                style,
                rect.left,
                rect.top,
                (rect.right - rect.left).max(1),
                (rect.bottom - rect.top).max(1),
                parent,
                None,
                Some(GetModuleHandleW(None)?.into()),
                None,
            )?;
            // The allocation stays stable through WM_NCDESTROY. A shared
            // reference and Cells allow reentrant messages from the OS.
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&*state as *const State) as isize);
            let notify = RegisterPowerSettingNotification(
                HANDLE(hwnd.0),
                &GUID_CONSOLE_DISPLAY_STATE,
                DEVICE_NOTIFY_WINDOW_HANDLE,
            )
            .ok();
            Ok(Self {
                hwnd,
                state,
                notify,
            })
        }
    }

    pub fn signals(&self) -> &Signals {
        &self.state.signals
    }

    pub fn show(&self, activate: bool) {
        unsafe {
            let _ = ShowWindow(
                self.hwnd,
                if activate { SW_SHOW } else { SW_SHOWNOACTIVATE },
            );
            if activate {
                let _ = SetForegroundWindow(self.hwnd);
            }
            if self.state.kind == Kind::Saver {
                let _ = SetCursor(None);
            }
        }
    }

    pub fn hide(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    pub fn minimized(&self) -> bool {
        unsafe { IsIconic(self.hwnd).as_bool() }
    }

    pub fn size(&self) -> Result<(u32, u32)> {
        let r = client(self.hwnd)?;
        Ok((r.right.max(1) as u32, r.bottom.max(1) as u32))
    }

    pub fn fit(&self, parent: HWND) -> Result<()> {
        let target = client(parent)?;
        let (w, h) = self.size()?;
        if (w as i32, h as i32) != (target.right.max(1), target.bottom.max(1)) {
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    None,
                    0,
                    0,
                    target.right.max(1),
                    target.bottom.max(1),
                    SWP_NOZORDER | SWP_NOACTIVATE,
                )?;
            }
        }
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            if let Some(n) = self.notify {
                let _ = UnregisterPowerSettingNotification(n);
            }
            if valid(self.hwnd) {
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

fn set_dwm(hwnd: HWND, attr: DWMWINDOWATTRIBUTE, value: i32) {
    unsafe {
        let _ = DwmSetWindowAttribute(hwnd, attr, (&value as *const i32).cast(), 4);
    }
}

pub fn set_pointer(hand: bool) {
    unsafe {
        if let Ok(cursor) = LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }) {
            let _ = SetCursor(Some(cursor));
        }
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State;
        let Some(state) = ptr.as_ref() else {
            return DefWindowProcW(hwnd, msg, w, l);
        };
        let s = &state.signals;
        let saver = state.kind == Kind::Saver;
        let gallery = state.kind == Kind::Gallery;
        let x = l.0 as i16 as i32;
        let y = (l.0 >> 16) as i16 as i32;
        match msg {
            WM_NCDESTROY => {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                s.close.set(true);
                return DefWindowProcW(hwnd, msg, w, l);
            }
            WM_CLOSE | WM_DESTROY => s.close.set(true),
            WM_DISPLAYCHANGE if saver => s.recheck_displays.set(true),
            WM_PAINT => {
                let _ = ValidateRect(Some(hwnd), None);
                s.repaint.set(true);
            }
            WM_SIZE => s.repaint.set(true),
            WM_DPICHANGED if gallery => {
                let r = *(l.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            WM_POWERBROADCAST if w.0 == PBT_POWERSETTINGCHANGE as usize && l.0 != 0 => {
                let info = &*(l.0 as *const POWERBROADCAST_SETTING);
                if info.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && info.DataLength == 4 {
                    s.off.set(info.Data[0] == 0);
                    s.repaint.set(true);
                }
                return LRESULT(1);
            }
            WM_SYSCOMMAND if saver && w.0 as u32 & 0xfff0 == SC_SCREENSAVE => {}
            WM_SETCURSOR if saver => {
                let _ = SetCursor(None);
                return LRESULT(1);
            }
            WM_ACTIVATEAPP if saver && w.0 == 0 => s.close.set(true),
            WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL
            | WM_MOUSEHWHEEL | WM_KEYDOWN | WM_SYSKEYDOWN | WM_POINTERDOWN
                if saver =>
            {
                s.close.set(true)
            }
            WM_MOUSEMOVE if saver => {
                let mut pos = POINT::default();
                if GetCursorPos(&mut pos).is_ok()
                    && (pos.x.abs_diff(state.origin.x) > 4 || pos.y.abs_diff(state.origin.y) > 4)
                {
                    s.close.set(true);
                }
            }
            WM_MOUSEACTIVATE if state.kind == Kind::Preview => {
                return LRESULT(MA_NOACTIVATE as isize);
            }
            WM_SETCURSOR if gallery && l.0 as u16 == HTCLIENT as u16 => {
                set_pointer(s.hand.get());
                return LRESULT(1);
            }
            WM_MOUSEMOVE if gallery => {
                let mut event = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    ..Default::default()
                };
                let _ = TrackMouseEvent(&mut event);
                s.events.borrow_mut().push(Event::Move(x, y));
            }
            WM_MOUSELEAVE if gallery => s.events.borrow_mut().push(Event::Move(-1, -1)),
            WM_LBUTTONDOWN if gallery => {
                let _ = SetCapture(hwnd);
                s.events.borrow_mut().push(Event::Down(x, y));
            }
            WM_LBUTTONUP if gallery => {
                s.events.borrow_mut().push(Event::Up(x, y));
                let _ = ReleaseCapture();
            }
            WM_CAPTURECHANGED if gallery => s.events.borrow_mut().push(Event::Cancel),
            WM_KEYDOWN if gallery => {
                if l.0 & (1 << 30) != 0
                    && matches!(VIRTUAL_KEY(w.0 as u16), VK_SPACE | VK_RETURN | VK_F11)
                {
                    return LRESULT(0);
                }
                let shift = GetKeyState(VK_SHIFT.0 as i32) < 0;
                s.events.borrow_mut().push(Event::Key(w.0 as u16, shift));
            }
            _ => return DefWindowProcW(hwnd, msg, w, l),
        }
        LRESULT(0)
    }
}
