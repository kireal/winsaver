mod controls;
mod layout;
mod paint;

use super::{
    pacing::Pacer,
    prefs, report_error, saver,
    window::{self, Window},
};
use controls::{Action, HEIGHT, Ui, WIDTH};
use layout::Layout;
use std::time::Instant;
use windows::{Win32::Foundation::HWND, core::Result};
use winsaver::{Settings, gpu::Renderer};

pub fn run(gpu: &Renderer, settings: Settings, owner: Option<HWND>) -> Result<()> {
    let win = Window::gallery(owner, WIDTH, HEIGHT)?;
    let (mut width, mut height) = win.size()?;
    let mut surface = gpu.surface(win.hwnd, width, height)?;
    let mut layout = Layout::new(gpu, width, height)?;
    let mut ui = Ui::new(settings);
    let signals = win.signals();
    let mut pacer = Pacer::new();
    let mut last = Instant::now();
    let mut time = 0.;
    let mut events = Vec::new();
    layout.render(gpu, surface.target(), &mut ui, time)?;
    surface.present()?;
    win.show(true);
    while window::poll() && !signals.close.get() {
        std::mem::swap(&mut events, &mut signals.events.borrow_mut());
        for event in events.drain(..) {
            match ui.handle(event, layout.scale) {
                Action::Close => return Ok(()),
                Action::Fullscreen => {
                    win.hide();
                    let result = saver::run(gpu, ui.settings, None, true);
                    win.show(true);
                    result?;
                    ui.dirty = true;
                }
                Action::Save => {
                    if let Err(err) = prefs::save(ui.settings) {
                        report_error(Some(win.hwnd), &format!("Couldn't save settings.\n\n{err}"));
                    } else {
                        ui.saved = true;
                        ui.dirty = true;
                    }
                }
                Action::Install => {
                    if let Err(err) = prefs::install(win.hwnd, ui.settings) {
                        report_error(
                            Some(win.hwnd),
                            &format!("Couldn't set up the screen saver.\n\n{err}"),
                        );
                    }
                }
                Action::None => {}
            }
        }
        let hand = ui.hover.is_some();
        if signals.hand.replace(hand) != hand {
            window::set_pointer(hand);
        }
        if signals.off.get() || win.minimized() {
            pacer.idle();
            continue;
        }
        if signals.repaint.replace(false) && win.size()? != (width, height) {
            (width, height) = win.size()?;
            surface.resize(gpu, width, height)?;
            layout = Layout::new(gpu, width, height)?;
            ui.dirty = true;
        }
        let limit = if gpu.software { 15 } else { ui.settings.fps };
        if !pacer.ready(limit, ui.dirty) {
            continue;
        }

        let now = Instant::now();
        time += (now - last).as_secs_f64().min(0.1) * f64::from(ui.settings.speed) / 100.;
        last = now;
        layout.render(gpu, surface.target(), &mut ui, time)?;
        surface.present()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "renders the gallery to a local PNG using Direct3D"]
    fn render_gallery() -> std::result::Result<(), Box<dyn std::error::Error>> {
        let gpu = Renderer::new()?;
        std::fs::create_dir_all("captures")?;
        for (w, h) in [(1060, 696), (1325, 870)] {
            let mut layout = Layout::new(&gpu, w, h)?;
            let mut ui = Ui::new(Settings::default());
            if w > 1060 {
                ui.settings.scene = winsaver::Scene::Medusa;
            }
            let target = gpu.offscreen(w, h)?;
            layout.render(&gpu, &target, &mut ui, 1.5)?;
            let mut reader = gpu.reader(&target)?;
            let pixels = reader.read()?;
            let rgb: Vec<_> = pixels
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|v| [v[2], v[1], v[0]])
                .collect();
            let file = std::fs::File::create(format!("captures/gallery-{w}.png"))?;
            let mut encoder = png::Encoder::new(file, w, h);
            encoder.set_color(png::ColorType::Rgb);
            encoder.write_header()?.write_image_data(&rgb)?;
        }
        Ok(())
    }
}
