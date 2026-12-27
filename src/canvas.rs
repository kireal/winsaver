use std::ops::{Add, Mul, Sub};

use crate::Scene;

/// A short, round-ended line in absolute pixel coordinates.
/// A zero length line is a particle. A negative radius draws only soft light.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub ends: [f32; 4],
    pub radius: f32,
    pub glow: f32,
    pub rgba: [u8; 4],
}

const _: () = assert!(size_of::<Stroke>() == 28);

/// Reusable storage for one screen's geometry. Rendering clears the previous
/// frame and keeps its capacity, including when switching between scenes.
#[derive(Default)]
pub struct Frame {
    pub(crate) strokes: Vec<Stroke>,
    scale: f32,
    pub(crate) half: P,
    center: P,
    rotate: bool,
    fade_edges: bool,
}

impl Frame {
    /// Generate a scene at an absolute time in seconds. The same inputs
    /// always produce the same frame, regardless of the display refresh rate.
    pub fn render(
        &mut self,
        scene: Scene,
        width: u32,
        height: u32,
        time: f64,
        seed: u32,
    ) -> &[Stroke] {
        self.strokes.clear();
        if width == 0 || height == 0 || !time.is_finite() {
            return &self.strokes;
        }

        let dim = p(width as f32, height as f32);
        let short = dim.x.min(dim.y);
        let aspect = dim.x.max(dim.y) / short;
        // Square screens have less space for travel. Reserve a wider black
        // border there, allowing the entire silhouette to leave the center.
        let fit = 0.70 + 0.30 * ease((aspect - 1.) / 0.70);
        self.scale = short * 0.001 * fit;
        self.center = dim * 0.5;
        self.rotate = height > width && scene.widescreen();
        self.fade_edges = scene != Scene::Voyage;
        self.half = if self.rotate { p(dim.y, dim.x) } else { dim } * (0.5 / self.scale);
        let t = (time + 317.0 * hash(seed) as f64) as f32;
        scene.paint(self, t);
        &self.strokes
    }

    pub fn strokes(&self) -> &[Stroke] {
        &self.strokes
    }

    /// Drift over both axes. The second oscillation breaks up the dwell at the
    /// ends of a sinusoidal sweep. Its phase is independent of the local spin.
    pub(crate) fn drift(&self, t: f32, margin: P) -> P {
        let range = self.half - margin;
        p(
            range.x.max(55.) * (0.74 * (t * 0.121).sin() + 0.26 * (t * 0.283 + 0.8).cos()),
            range.y.max(55.) * (0.74 * (t * 0.169 + 0.7).sin() + 0.26 * (t * 0.317).cos()),
        )
    }

    #[inline]
    fn to_screen(&self, v: P) -> P {
        let xy = if self.rotate { p(-v.y, v.x) } else { v };
        self.center + xy * self.scale
    }

    #[inline]
    pub(crate) fn line(&mut self, a: P, b: P, radius: f32, glow: f32, color: Color) {
        self.push(a, b, (radius * self.scale).max(0.40), glow, color);
    }

    #[inline]
    pub(crate) fn dot(&mut self, a: P, radius: f32, glow: f32, color: Color) {
        self.line(a, a, radius, glow, color);
    }

    #[inline]
    pub(crate) fn haze(&mut self, a: P, radius: f32, color: Color) {
        self.push(a, a, -1., radius, color);
    }

    #[inline]
    fn push(&mut self, a: P, b: P, radius: f32, glow: f32, mut color: Color) {
        if self.fade_edges {
            // Taper loose particles at the boundary. Use the more distant
            // endpoint so even a fast-moving segment cannot clip a bright end.
            let padding = (self.half.x - a.x.abs().max(b.x.abs()))
                .min(self.half.y - a.y.abs().max(b.y.abs()));
            if padding < 52. {
                if padding <= 0. {
                    return;
                }
                color = color * ease(padding / 52.);
            }
        }
        let a = self.to_screen(a);
        let b = self.to_screen(b);
        self.strokes.push(Stroke {
            ends: [a.x, a.y, b.x, b.y],
            radius,
            glow: glow * self.scale,
            rgba: [color.0 as u8, color.1 as u8, color.2 as u8, 255],
        });
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct P {
    pub x: f32,
    pub y: f32,
}

pub(crate) const fn p(x: f32, y: f32) -> P {
    P { x, y }
}

pub(crate) fn polar(angle: f32) -> P {
    let (s, c) = angle.sin_cos();
    p(c, s)
}

impl P {
    pub fn perp(self) -> Self {
        p(-self.y, self.x)
    }
    pub fn turn(self, axis: P) -> Self {
        axis * self.x + axis.perp() * self.y
    }
}

impl Add for P {
    type Output = Self;
    fn add(self, v: Self) -> Self {
        p(self.x + v.x, self.y + v.y)
    }
}
impl Sub for P {
    type Output = Self;
    fn sub(self, v: Self) -> Self {
        p(self.x - v.x, self.y - v.y)
    }
}
impl Mul<f32> for P {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        p(self.x * k, self.y * k)
    }
}

/// Color components are in SDR display codes, before the global brightness limit.
#[derive(Clone, Copy)]
pub(crate) struct Color(pub f32, pub f32, pub f32);

pub(crate) const fn rgb(hex: u32) -> Color {
    Color(
        (hex >> 16) as f32,
        (hex >> 8 & 255) as f32,
        (hex & 255) as f32,
    )
}

impl Color {
    pub fn mix(self, v: Color, k: f32) -> Self {
        let k = k.clamp(0., 1.);
        Self(
            self.0 + k * (v.0 - self.0),
            self.1 + k * (v.1 - self.1),
            self.2 + k * (v.2 - self.2),
        )
    }
}
impl Mul<f32> for Color {
    type Output = Self;
    fn mul(self, k: f32) -> Self {
        Self(self.0 * k, self.1 * k, self.2 * k)
    }
}

/// Fast deterministic pseudo-random number in [0, 1), indexed by particle.
pub(crate) fn hash(n: u32) -> f32 {
    let mut v = n.wrapping_add(0x9e37_79b9);
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb_352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846c_a68b);
    ((v ^ (v >> 16)) >> 8) as f32 / 16_777_216.
}

pub(crate) fn ease(k: f32) -> f32 {
    let x = k.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

pub(crate) fn wave(angle: f32) -> f32 {
    0.5 + 0.5 * angle.sin()
}
