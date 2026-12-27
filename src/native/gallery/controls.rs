use super::{super::window::Event, paint::Rect};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use winsaver::{Scene, Settings};

pub const WIDTH: f32 = 1060.;
pub const HEIGHT: f32 = 696.;
pub const LEFT_PANE: f32 = 720.;
pub const SIDEBAR: f32 = 748.;
pub const ROW: f32 = 284.;
pub const STAGE: Rect = Rect(0., 0., LEFT_PANE, 338.);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Control {
    Tile(usize),
    Previous,
    Next,
    Fullscreen,
    Reset,
    Mode(usize),
    Duration(usize),
    Brightness,
    Speed,
    Rate(usize),
    Timeout(usize),
    Save,
    Install,
}
use Control::*;

pub const CONTROLS: [Control; 32] = [
    Tile(0),
    Tile(1),
    Tile(2),
    Tile(3),
    Tile(4),
    Tile(5),
    Tile(6),
    Tile(7),
    Tile(8),
    Tile(9),
    Previous,
    Next,
    Fullscreen,
    Reset,
    Mode(0),
    Mode(1),
    Duration(0),
    Duration(1),
    Duration(2),
    Duration(3),
    Brightness,
    Speed,
    Rate(0),
    Rate(1),
    Rate(2),
    Rate(3),
    Timeout(0),
    Timeout(1),
    Timeout(2),
    Timeout(3),
    Save,
    Install,
];

impl Control {
    pub fn rect(self) -> Rect {
        let option = |top: f32, count, i| {
            let width = (ROW - 6.) / count as f32;
            Rect(SIDEBAR + 3. + width * i as f32, top + 3., width, 32.)
        };
        match self {
            Tile(i) => Rect(
                26. + (i % 5) as f32 * 136.,
                477. + (i / 5) as f32 * 104.,
                124.,
                92.,
            ),
            Previous => Rect(620., 430., 32., 30.),
            Next => Rect(660., 430., 32., 30.),
            Fullscreen => Rect(550., 357., 142., 40.),
            Reset => Rect(973., 25., 59., 34.),
            Mode(i) => option(77., 2, i),
            Duration(i) => option(163., 4, i),
            Brightness => Rect(SIDEBAR, 263., ROW, 30.),
            Speed => Rect(SIDEBAR, 334., ROW, 30.),
            Rate(i) => option(412., 4, i),
            Timeout(i) => option(498., 4, i),
            Save => Rect(SIDEBAR, 586., ROW, 44.),
            Install => Rect(SIDEBAR, 638., ROW, 36.),
        }
    }

    pub fn thumb(self) -> Rect {
        let Rect(x, y, w, _) = self.rect();
        Rect(x, y, w, 66.)
    }

    fn slider(self) -> bool {
        matches!(self, Brightness | Speed)
    }

    pub fn range(self) -> (u32, u32) {
        match self {
            Speed => Settings::SPEED,
            Brightness => Settings::BRIGHTNESS,
            _ => (0, 1),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Action {
    #[default]
    None,
    Close,
    Fullscreen,
    Save,
    Install,
}

pub struct Ui {
    pub settings: Settings,
    pub hover: Option<Control>,
    pub focus: Option<Control>,
    pub pressed: Option<Control>,
    pub saved: bool,
    pub dirty: bool,
}

impl Ui {
    pub fn new(settings: Settings) -> Self {
        Self {
            settings,
            hover: None,
            focus: None,
            pressed: None,
            saved: false,
            dirty: true,
        }
    }

    pub fn enabled(&self, c: Control) -> bool {
        self.settings.shuffle || !matches!(c, Duration(_))
    }

    fn hit(&self, x: f32, y: f32) -> Option<Control> {
        CONTROLS
            .into_iter()
            .find(|c| self.enabled(*c) && c.rect().contains(x, y))
    }

    fn slider(&mut self, control: Control, x: f32) {
        let Rect(left, _, w, _) = control.rect();
        let u = ((x - left - 7.) / (w - 14.)).clamp(0., 1.);
        let (lo, hi) = control.range();
        let val = (lo as f32 + u * (hi - lo) as f32).round() as u32;
        match control {
            Brightness => self.settings.brightness = val,
            Speed => self.settings.speed = val,
            _ => {}
        }
    }

    fn activate(&mut self, c: Control) -> Action {
        let s = &mut self.settings;
        match c {
            Tile(i) => s.scene = Scene::ALL[i],
            Next | Previous => {
                let n = Scene::ALL.len();
                s.scene = Scene::ALL[(s.scene as usize + if c == Next { 1 } else { n - 1 }) % n];
            }
            Fullscreen => return Action::Fullscreen,
            Reset => *s = Settings::default(),
            Mode(i) => s.shuffle = i == 0,
            Duration(i) => s.interval = Settings::INTERVALS[i],
            Rate(i) => s.fps = Settings::RATES[i],
            Timeout(i) => s.black_after = Settings::TIMEOUTS[i],
            Save => return Action::Save,
            Install => return Action::Install,
            _ => {}
        }
        Action::None
    }

    fn key(&mut self, key: VIRTUAL_KEY, shift: bool) -> Action {
        self.dirty = true;
        match key {
            VK_ESCAPE => return Action::Close,
            VK_F11 => return Action::Fullscreen,
            VK_RETURN | VK_SPACE => match self.focus {
                Some(Tile(_)) | None => return Action::Fullscreen,
                Some(c) => return self.activate(c),
            },
            VK_TAB => {
                // Only the selected option in a group is a Tab stop.
                let s = self.settings;
                let tabs = [
                    Tile(s.scene as usize),
                    Fullscreen,
                    Reset,
                    Mode(usize::from(!s.shuffle)),
                    Duration(
                        Settings::INTERVALS
                            .iter()
                            .position(|&v| v == s.interval)
                            .unwrap(),
                    ),
                    Brightness,
                    Speed,
                    Rate(Settings::RATES.iter().position(|&v| v == s.fps).unwrap()),
                    Timeout(
                        Settings::TIMEOUTS
                            .iter()
                            .position(|&v| v == s.black_after)
                            .unwrap(),
                    ),
                    Save,
                    Install,
                ];
                let n = tabs.len();
                let mut index = tabs
                    .iter()
                    .position(|&c| self.focus == Some(c))
                    .unwrap_or(if shift { 0 } else { n - 1 });
                loop {
                    index = (index + if shift { n - 1 } else { 1 }) % n;
                    if self.enabled(tabs[index]) {
                        break;
                    }
                }
                self.focus = Some(tabs[index]);
            }
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let up = key == VK_RIGHT || key == VK_UP;
                let adjust = |value: u32, (lo, hi)| {
                    if up {
                        (value + 5).min(hi)
                    } else {
                        value.saturating_sub(5).max(lo)
                    }
                };
                let cycle = |i: usize, n: usize| (i + if up { 1 } else { n - 1 }) % n;
                let choice = match self.focus {
                    Some(Mode(i)) => Some(Mode(1 - i)),
                    Some(Duration(i)) => Some(Duration(cycle(i, Settings::INTERVALS.len()))),
                    Some(Rate(i)) => Some(Rate(cycle(i, Settings::RATES.len()))),
                    Some(Timeout(i)) => Some(Timeout(cycle(i, Settings::TIMEOUTS.len()))),
                    Some(Tile(i)) => Some(Tile(if key == VK_UP || key == VK_DOWN {
                        (i + 5) % Scene::ALL.len()
                    } else {
                        cycle(i, Scene::ALL.len())
                    })),
                    _ => None,
                };
                if let Some(c) = choice {
                    self.focus = Some(c);
                    return self.activate(c);
                }
                match self.focus {
                    Some(Brightness) => {
                        self.settings.brightness =
                            adjust(self.settings.brightness, Settings::BRIGHTNESS)
                    }
                    Some(Speed) => {
                        self.settings.speed = adjust(self.settings.speed, Settings::SPEED)
                    }
                    _ => {
                        let result = self.activate(if up { Next } else { Previous });
                        self.focus = None;
                        return result;
                    }
                }
            }
            _ => {}
        }
        Action::None
    }

    pub fn handle(&mut self, event: Event, scale: f32) -> Action {
        let old = self.settings;
        let mut action = Action::None;
        match event {
            Event::Key(key, shift) => action = self.key(VIRTUAL_KEY(key), shift),
            Event::Cancel => {
                self.dirty |= self.pressed.take().is_some();
            }
            Event::Move(x, y) | Event::Down(x, y) | Event::Up(x, y) => {
                let (x, y) = (x as f32 / scale, y as f32 / scale);
                let hit = self.hit(x, y);
                self.dirty |= hit != self.hover;
                self.hover = hit;
                if matches!(event, Event::Down(..)) {
                    self.pressed = hit;
                    self.focus = None;
                    self.dirty = true;
                }
                if let Some(c) = self.pressed
                    && c.slider()
                    && x >= 0.
                {
                    self.slider(c, x);
                }
                if matches!(event, Event::Up(..)) {
                    self.dirty = true;
                    if let Some(c) = self.pressed.take()
                        && hit == Some(c)
                    {
                        action = self.activate(c);
                    }
                }
            }
        }
        if self.settings != old {
            self.saved = false;
            self.dirty = true;
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_groups_and_change_choice() {
        let mut ui = Ui::new(Settings::default());
        let key = |ui: &mut Ui, k: VIRTUAL_KEY| ui.handle(Event::Key(k.0, false), 1.);
        key(&mut ui, VK_TAB);
        key(&mut ui, VK_LEFT);
        assert_eq!(ui.settings.scene, Scene::Echo);
        assert_eq!(key(&mut ui, VK_RETURN), Action::Fullscreen);
        for _ in 0..3 {
            key(&mut ui, VK_TAB);
        }
        key(&mut ui, VK_RIGHT);
        assert!(!ui.settings.shuffle);
        key(&mut ui, VK_TAB);
        assert_eq!(ui.focus, Some(Brightness));
        key(&mut ui, VK_DOWN);
        assert_eq!(ui.settings.brightness, 63);
        assert_eq!(key(&mut ui, VK_ESCAPE), Action::Close);
    }

    #[test]
    fn clicks_obey_dpi_and_only_activate_on_release() {
        let mut ui = Ui::new(Settings::default());
        assert_eq!(ui.handle(Event::Down(1650, 1216), 2.), Action::None);
        assert_eq!(ui.handle(Event::Up(0, 0), 2.), Action::None);
        ui.handle(Event::Down(1650, 1216), 2.);
        assert_eq!(ui.handle(Event::Up(1650, 1216), 2.), Action::Save);
        ui.handle(Event::Down(780, 280), 1.);
        ui.handle(Event::Move(1040, 280), 1.);
        ui.handle(Event::Up(1040, 280), 1.);
        assert_eq!(ui.settings.brightness, Settings::BRIGHTNESS.1);
    }
}
