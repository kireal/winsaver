use super::{
    pacing::Pacer,
    window::{self, Window},
};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use windows::{
    Win32::Foundation::{HWND, RECT},
    core::Result,
};
use winsaver::{
    Frame, Playback, Settings,
    gpu::{Renderer, Surface},
};

struct Screen {
    // Release DXGI's references before destroying the native window.
    surface: Surface,
    window: Window,
    playlist: Playback,
}

fn buffer_size(window: &Window, software: bool) -> Result<(u32, u32)> {
    let (w, h) = window.size()?;
    if software && w.max(h) > 1280 {
        // WARP runs on the CPU. Let DXGI scale the fallback image to fit.
        let ratio = 1280. / w.max(h) as f32;
        return Ok((
            (w as f32 * ratio).round().max(1.) as u32,
            (h as f32 * ratio).round().max(1.) as u32,
        ));
    }
    Ok((w, h))
}

fn open_screens(
    gpu: &Renderer,
    settings: Settings,
    parent: Option<HWND>,
    start_selected: bool,
    seed: u32,
    monitors: &[RECT],
) -> Result<Vec<Screen>> {
    let windows = if let Some(owner) = parent {
        vec![Window::preview(owner)?]
    } else {
        monitors
            .iter()
            .copied()
            .map(Window::saver)
            .collect::<Result<Vec<_>>>()?
    };
    let mut screens = Vec::with_capacity(windows.len());
    for (i, window) in windows.into_iter().enumerate() {
        let (w, h) = buffer_size(&window, gpu.software)?;
        let surface = gpu.surface(window.hwnd, w, h)?;
        gpu.clear(surface.target());
        surface.present()?;
        let start = start_selected.then_some(settings.scene);
        let playlist = Playback::new(settings, seed.wrapping_add(i as u32 * 8317), start);
        screens.push(Screen {
            surface,
            window,
            playlist,
        });
    }
    for (i, screen) in screens.iter().enumerate().rev() {
        screen.window.show(i == 0 && parent.is_none());
    }
    Ok(screens)
}

pub fn run(
    gpu: &Renderer,
    mut settings: Settings,
    parent: Option<HWND>,
    start_selected: bool,
) -> Result<()> {
    let preview = parent.is_some();
    if preview || gpu.software {
        settings.fps = settings.fps.min(15);
    }
    if preview {
        settings.black_after = 0;
        if settings.shuffle {
            settings.interval = 30;
        }
    }

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let mut monitors = if preview { vec![] } else { window::monitors()? };
    let mut screens = open_screens(gpu, settings, parent, start_selected, seed, &monitors)?;

    let start = Instant::now();
    let mut frame = Frame::default();
    let mut pacer = Pacer::new();
    let mut black = false;
    while window::poll() {
        if screens.iter().any(|s| s.window.signals().close.get()) {
            break;
        }
        if let Some(owner) = parent
            && !window::valid(owner)
        {
            break;
        }
        if screens[0].window.signals().off.get() {
            pacer.idle();
            continue;
        }
        // A display can disconnect while going to sleep. Keep the other
        // monitors covered without restarting the blackout timer.
        if screens
            .iter()
            .any(|s| s.window.signals().recheck_displays.replace(false))
        {
            let current = window::monitors()?;
            if current != monitors {
                screens = open_screens(gpu, settings, parent, start_selected, seed, &current)?;
                monitors = current;
            }
        }
        let mut repaint = false;
        for screen in &screens {
            repaint |= screen.window.signals().repaint.replace(false);
        }
        if black && !repaint {
            pacer.idle();
            continue;
        }
        if !pacer.ready(settings.fps, repaint) {
            continue;
        }

        let elapsed = start.elapsed().as_secs_f64();
        for screen in &mut screens {
            if let Some(owner) = parent {
                screen.window.fit(owner)?;
                let (w, h) = buffer_size(&screen.window, gpu.software)?;
                let target = screen.surface.target();
                if (w, h) != (target.width, target.height) {
                    screen.surface.resize(gpu, w, h)?;
                }
            }
            let target = screen.surface.target();
            gpu.clear(target);
            if let Some(s) = screen.playlist.sample(elapsed) {
                let strokes = frame.render(s.scene, target.width, target.height, s.time, s.seed);
                gpu.draw(target, target.full(), strokes, s.brightness)?;
            } else {
                black = true;
            }
            screen.surface.present()?;
        }
    }
    if !preview {
        window::set_pointer(false);
    }
    Ok(())
}
