use crate::{Scene, canvas::ease};

/// Playback preferences. Brightness and speed are percentages, interval is in
/// seconds and black_after is in minutes. Zero disables the blackout timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub scene: Scene,
    pub shuffle: bool,
    pub interval: u32,
    pub brightness: u32,
    pub speed: u32,
    pub fps: u32,
    pub black_after: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scene: Scene::Silk,
            shuffle: true,
            interval: 60,
            brightness: 68,
            speed: 100,
            fps: 30,
            black_after: 10,
        }
    }
}

impl Settings {
    pub const INTERVALS: [u32; 4] = [30, 60, 120, 300];
    pub const RATES: [u32; 4] = [15, 24, 30, 60];
    pub const TIMEOUTS: [u32; 4] = [5, 10, 20, 0];
    pub const BRIGHTNESS: (u32, u32) = (10, 85);
    pub const SPEED: (u32, u32) = (50, 150);

    pub fn normalized(mut self) -> Self {
        let defaults = Self::default();
        self.brightness = self
            .brightness
            .clamp(Self::BRIGHTNESS.0, Self::BRIGHTNESS.1);
        self.speed = self.speed.clamp(Self::SPEED.0, Self::SPEED.1);
        if !Self::INTERVALS.contains(&self.interval) {
            self.interval = defaults.interval;
        }
        if !Self::RATES.contains(&self.fps) {
            self.fps = defaults.fps;
        }
        if !Self::TIMEOUTS.contains(&self.black_after) {
            self.black_after = defaults.black_after;
        }
        self
    }

    /// Ignore unknown and malformed items so an old preferences file stays usable.
    pub fn parse(input: &str) -> Self {
        let mut s = Self::default();
        for line in input.lines() {
            let Some((key, raw)) = line.split_once('=') else {
                continue;
            };
            let value = raw.trim();
            match key.trim() {
                "scene" => s.scene = Scene::from_name(value).unwrap_or(s.scene),
                "shuffle" => s.shuffle = value.parse().unwrap_or(s.shuffle),
                "interval" => s.interval = value.parse().unwrap_or(s.interval),
                "brightness" => s.brightness = value.parse().unwrap_or(s.brightness),
                "speed" => s.speed = value.parse().unwrap_or(s.speed),
                "fps" => s.fps = value.parse().unwrap_or(s.fps),
                "black_after" => s.black_after = value.parse().unwrap_or(s.black_after),
                _ => {}
            }
        }
        s.normalized()
    }

    pub fn encode(self) -> String {
        format!(
            "scene={}\nshuffle={}\ninterval={}\nbrightness={}\nspeed={}\nfps={}\nblack_after={}\n",
            self.scene.name(),
            self.shuffle,
            self.interval,
            self.brightness,
            self.speed,
            self.fps,
            self.black_after
        )
    }
}

/// A complete description of the next frame on one monitor.
#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub scene: Scene,
    pub seed: u32,
    pub time: f64,
    pub brightness: f32,
}

/// Each pass visits every scene exactly once. The first scene after a shuffle
/// is guaranteed to differ from the last one in the previous pass.
pub struct Playback {
    settings: Settings,
    seed: u32,
    start: Option<Scene>,
}

impl Playback {
    pub fn new(settings: Settings, seed: u32, start: Option<Scene>) -> Self {
        Self {
            settings: settings.normalized(),
            seed,
            start,
        }
    }

    fn order(&self, cycle: u32) -> [Scene; Scene::ALL.len()] {
        let mut list = Scene::ALL;
        let mut state = self.seed ^ cycle.wrapping_mul(0x9e37_79b9);
        for i in (1..list.len()).rev() {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let j = ((state as u64 * (i + 1) as u64) >> 32) as usize;
            list.swap(i, j);
        }
        if cycle == 0
            && let Some(first) = self.start
        {
            let pos = list.iter().position(|&s| s == first).unwrap();
            list.swap(0, pos);
        }
        list
    }

    fn pick(&self, index: u32) -> Scene {
        if !self.settings.shuffle {
            return self.settings.scene;
        }
        let n = Scene::ALL.len() as u32;
        let cycle = index / n;
        let mut list = self.order(cycle);
        if cycle > 0 && index % n < 2 && self.order(cycle - 1)[n as usize - 1] == list[0] {
            list.swap(0, 1);
        }
        list[(index % n) as usize]
    }

    /// Return None after the last fade. The host then presents solid black
    /// once and can stop scheduling frames altogether.
    pub fn sample(&self, seconds: f64) -> Option<Sample> {
        let s = &self.settings;
        let elapsed = seconds.max(0.);
        let until_black = if s.black_after == 0 {
            f64::INFINITY
        } else {
            f64::from(s.black_after) * 60. - elapsed
        };
        if until_black <= 0. {
            return None;
        }

        // Re-phase very long solo sessions in the dark, keeping the f32
        // animation clock precise even after days of continuous operation.
        let duration = if s.shuffle {
            f64::from(s.interval)
        } else {
            1800.
        };
        let index = (elapsed / duration) as u32;
        let local = elapsed % duration;
        let fade = ease((local / 1.2) as f32)
            .min(ease(((duration - local) / 1.4) as f32))
            .min(ease((until_black / 4.) as f32));
        Some(Sample {
            scene: self.pick(index),
            seed: self.seed.wrapping_add(index.wrapping_mul(0x9e37_79b9)),
            time: local * f64::from(s.speed) / 100.,
            brightness: fade * s.brightness as f32 * 0.01,
        })
    }
}
