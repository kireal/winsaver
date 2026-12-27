use super::{
    controls::{Control::*, *},
    paint::{Font::*, *},
};
use windows::core::Result;
use winsaver::{
    Frame, Scene, Settings, Stroke,
    gpu::{Renderer, Target, View},
};

const PANEL: u32 = 0x14171c;
const LIBRARY: u32 = 0x0e1014;
const TEXT: u32 = 0xf1f4f7;
const MUTED: u32 = 0x9aa4b3;
const DIM: u32 = 0x68717e;
const ACCENT: u32 = 0x91e9d2;
const TRACK: u32 = 0x0b0e12;
const HOVER: u32 = 0x242b32;
const RULE: u32 = 0x282e36;
const SELECTED: u32 = 0x283e3b;

pub struct Layout {
    pub scale: f32,
    cache: Target,
    paint: Paint,
    thumbs: Vec<(View, Vec<Stroke>)>,
    frame: Frame,
}

impl Layout {
    pub fn new(gpu: &Renderer, w: u32, h: u32) -> Result<Self> {
        let scale = (w as f32 / WIDTH).min(h as f32 / HEIGHT);
        let cache = gpu.offscreen(w, h)?;
        let paint = Paint::new(&cache, scale)?;
        let mut frame = Frame::default();
        let thumbs = Scene::ALL
            .into_iter()
            .enumerate()
            .map(|(i, scene)| {
                let area = Tile(i).thumb().inset(3.).view(scale);
                let time = [0., 0., 0., 0., 0., 0., 3., 1., 3., 0.][i];
                (
                    area,
                    frame
                        .render(scene, area.width, area.height, time, 0)
                        .to_vec(),
                )
            })
            .collect();
        Ok(Self {
            scale,
            cache,
            paint,
            thumbs,
            frame,
        })
    }

    pub fn render(
        &mut self,
        gpu: &Renderer,
        target: &Target,
        ui: &mut Ui,
        time: f64,
    ) -> Result<()> {
        if ui.dirty {
            gpu.clear(&self.cache);
            self.paint.begin();
            self.left(ui);
            self.sidebar(ui);
            if let Some(control) = ui.focus {
                self.paint.border(control.rect().inset(-2.), 7., TEXT, 1.3);
            }
            self.paint.end()?;
            for (area, geometry) in &self.thumbs {
                gpu.draw(&self.cache, *area, geometry, 0.96)?;
            }
            ui.dirty = false;
        }
        gpu.copy(target, &self.cache);
        let stage = STAGE.view(self.scale);
        let strokes = self
            .frame
            .render(ui.settings.scene, stage.width, stage.height, time, 0);
        gpu.draw(target, stage, strokes, ui.settings.brightness as f32 / 100.)
    }

    fn left(&self, ui: &Ui) {
        let p = &self.paint;
        let scene = ui.settings.scene;
        p.text(scene.name(), Rect(27., 342., 476., 38.), Title, LEFT, TEXT);
        p.text(
            scene.description(),
            Rect(28., 381., 490., 24.),
            Body,
            LEFT,
            MUTED,
        );
        let rect = Fullscreen.rect();
        p.fill(
            rect,
            9.,
            if ui.hover == Some(Fullscreen) {
                HOVER
            } else {
                0x13151a
            },
        );
        p.border(rect.inset(0.5), 9., 0x30343b, 1.);
        for (x, y, sx, sy) in [
            (570., 370., 1., 1.),
            (584., 370., -1., 1.),
            (570., 384., 1., -1.),
            (584., 384., -1., -1.),
        ] {
            p.line((x, y - sy * 0.75), (x, y + sy * 5.), TEXT, 1.5);
            p.line((x, y), (x + sx * 5., y), TEXT, 1.5);
        }
        p.text(
            "Full screen",
            Rect(598., 356., 90., 40.),
            Semibold,
            LEFT,
            TEXT,
        );

        p.fill(Rect(0., 418., LEFT_PANE, HEIGHT - 416.), 0., LIBRARY);
        p.line((0., 418.5), (LEFT_PANE, 418.5), RULE, 1.);
        p.text("Scenes", Rect(26., 429., 137., 31.), Section, LEFT, TEXT);
        p.text(
            &format!("{:02}   /   10", scene as usize + 1),
            Rect(530., 430., 74., 30.),
            Caption,
            RIGHT,
            MUTED,
        );
        for ctrl in [Previous, Next] {
            let area = ctrl.rect();
            p.fill(
                area,
                7.,
                if ui.hover == Some(ctrl) {
                    HOVER
                } else {
                    0x191d23
                },
            );
            let dx = if ctrl == Previous { -1. } else { 1. };
            let x = area.0 + 16.;
            let y = area.1 + 15.;
            p.line((x - 2. * dx, y - 5.), (x + 3.5 * dx, y + 0.5), TEXT, 1.6);
            p.line((x - 2. * dx, y + 5.), (x + 3.5 * dx, y - 0.5), TEXT, 1.6);
        }
        for (i, choice) in Scene::ALL.into_iter().enumerate() {
            let active = choice == scene;
            let hover = ui.hover == Some(Tile(i));
            let area = Tile(i).thumb();
            p.fill(area, 8., 0);
            p.border(
                area,
                8.,
                if active {
                    ACCENT
                } else if hover {
                    DIM
                } else {
                    RULE
                },
                if active { 1.8 } else { 1. },
            );
            let color = if active {
                ACCENT
            } else if hover {
                TEXT
            } else {
                MUTED
            };
            p.text(
                choice.name(),
                Rect(area.0, area.1 + 68., area.2, 24.),
                Label,
                CENTER,
                color,
            );
        }
    }

    fn sidebar(&self, ui: &Ui) {
        let p = &self.paint;
        let s = &ui.settings;
        p.fill(
            Rect(LEFT_PANE, 0., WIDTH - LEFT_PANE + 2., HEIGHT + 2.),
            0.,
            PANEL,
        );
        p.line((LEFT_PANE + 0.5, 0.), (LEFT_PANE + 0.5, HEIGHT), RULE, 1.);
        p.text(
            "Playback",
            Rect(SIDEBAR, 23., 180., 36.),
            Heading,
            LEFT,
            TEXT,
        );
        p.text(
            "Reset",
            Reset.rect(),
            Label,
            RIGHT,
            if ui.hover == Some(Reset) { TEXT } else { MUTED },
        );
        self.options(
            ui,
            &["Shuffle all", "Selected only"],
            Mode,
            usize::from(!s.shuffle),
        );
        let label =
            |text, y, color| p.text(text, Rect(SIDEBAR, y, ROW, 25.), Semibold, LEFT, color);
        label(
            "Change scene every",
            132.,
            if s.shuffle { TEXT } else { DIM },
        );
        self.options(
            ui,
            &["30 sec", "1 min", "2 min", "5 min"],
            Duration,
            Settings::INTERVALS
                .iter()
                .position(|&i| i == s.interval)
                .unwrap(),
        );
        for y in [221.5, 561.5] {
            p.line((SIDEBAR, y), (SIDEBAR + ROW, y), 0x2d333b, 1.);
        }
        self.slider(
            ui,
            Brightness,
            "Brightness",
            s.brightness,
            &format!("{}%", s.brightness),
        );
        self.slider(
            ui,
            Speed,
            "Motion speed",
            s.speed,
            &format!("{:.2}×", s.speed as f32 / 100.),
        );
        label("Frame rate", 381., TEXT);
        p.text("FPS", Rect(SIDEBAR, 381., ROW, 25.), Caption, RIGHT, MUTED);
        self.options(
            ui,
            &["15", "24", "30", "60"],
            Rate,
            Settings::RATES.iter().position(|&i| i == s.fps).unwrap(),
        );
        label("Fade to black after", 467., TEXT);
        self.options(
            ui,
            &["5 min", "10 min", "20 min", "Never"],
            Timeout,
            Settings::TIMEOUTS
                .iter()
                .position(|&i| i == s.black_after)
                .unwrap(),
        );
        let button = if ui.pressed == Some(Save) {
            0x70cbb6
        } else if ui.hover == Some(Save) {
            0xadf5e1
        } else {
            ACCENT
        };
        p.fill(Save.rect(), 9., button);
        p.text(
            if ui.saved {
                "Settings saved"
            } else {
                "Save settings"
            },
            Save.rect(),
            Semibold,
            CENTER,
            0x101d1c,
        );
        p.text(
            "Set as Windows screen saver…",
            Install.rect(),
            Label,
            CENTER,
            if ui.hover == Some(Install) {
                ACCENT
            } else {
                MUTED
            },
        );
    }

    fn options(&self, ui: &Ui, names: &[&str], option: fn(usize) -> Control, selected: usize) {
        let p = &self.paint;
        p.fill(Rect(SIDEBAR, option(0).rect().1 - 3., ROW, 38.), 9., TRACK);
        for (i, name) in names.iter().enumerate() {
            let control = option(i);
            let rect = control.rect();
            let color = if !ui.enabled(control) {
                DIM
            } else if i == selected {
                p.fill(rect, 7., SELECTED);
                ACCENT
            } else if ui.hover == Some(control) {
                p.fill(rect, 7., HOVER);
                TEXT
            } else {
                MUTED
            };
            p.text(name, rect, Label, CENTER, color);
        }
    }

    fn slider(&self, ui: &Ui, control: Control, label: &str, value: u32, formatted: &str) {
        let p = &self.paint;
        let Rect(x, y, w, _) = control.rect();
        let (lo, hi) = control.range();
        let fill = (w - 14.) * (value - lo) as f32 / (hi - lo) as f32;
        let area = Rect(x, y - 28., w, 24.);
        p.text(label, area, Semibold, LEFT, TEXT);
        p.text(formatted, area, Semibold, RIGHT, ACCENT);
        p.fill(Rect(x + 7., y + 13., w - 14., 4.), 2., 0x343b42);
        p.fill(Rect(x + 7., y + 13., fill, 4.), 2., ACCENT);
        if ui.hover == Some(control) || ui.pressed == Some(control) {
            p.circle(x + 7. + fill, y + 15., 11., SELECTED);
        }
        p.circle(x + 7. + fill, y + 15., 7., ACCENT);
    }
}
