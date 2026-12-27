use crate::canvas::*;
use std::f32::consts::{PI, TAU};

// Sample a moving sheet along its warp. The weave narrows to a few near-
// coincident strands at the folds and opens into broad fans in between.
pub(super) fn silk(f: &mut Frame, t: f32) {
    let extent = 0.76 * f.half.x.min(1360.);
    let c = f.drift(t, p(extent * 0.97 + 38., 334.));
    let bend = polar(0.13 * (t * 0.19).cos());
    let sway = t * 0.41;
    let path = |u: f32, v: f32| {
        let a = u * 4.2 + sway;
        let b = 3.1 * u - 0.63 * sway;
        let ripple = v * (0.72 + 0.32 * (b + v).cos());
        let x = extent * u + 65. * (b + ripple).sin() + 55. * v * (a + v).cos();
        let y = 105. * (a + ripple).sin()
            + 74. * (b + ripple * 1.7).cos()
            + 52. * v * (a * 0.53 - sway).cos()
            + 34. * (2.2 * u + 1.4 * v - sway).sin();
        c + p(x, y).turn(bend)
    };
    for j in 0..40 {
        let v = j as f32 / 39. * 2. - 1.;
        let depth = 0.34 + 0.66 * wave(sway * 1.67 - 4.2 * v);
        let width = if j % 9 == 0 { 1.32 } else { 0.71 };
        let mut last = path(-1., v);
        for k in 1..=154 {
            let u = k as f32 / 77. - 1.;
            let at = path(u, v);
            let light = wave(u * 4.7 - 1.9 * sway + v * 2.5);
            let tint = wave(u * 2.7 + v * 1.4 - sway * 0.73);
            let color = rgb(0x9a72ff)
                .mix(rgb(0x197aff), tint * 1.9)
                .mix(rgb(0x2df6df), 1.9 * tint - 0.9)
                .mix(rgb(0xe2ffff), 0.60 * light.powi(7));
            let value = ease((1. - u.abs()) * 2.3) * depth * (0.52 + 0.93 * light);
            f.line(last, at, width, 4.6, color * value);
            if j % 9 == 0 && k % 2 == 0 {
                f.haze(at, 23., color * (0.13 * value * light));
            }
            last = at;
        }
    }
    for i in 0..165 {
        let u = (hash(i) + t * (0.021 + 0.046 * hash(i + 421))).fract() * 2. - 1.;
        let v = (hash(i + 178) - 0.5) * 2.9;
        let pos = path(u, v) + p(0., 32. * (t * 0.91 + i as f32).sin());
        let light = ease((1. - u.abs()) * 3.) * wave(t * 1.9 + i as f32);
        f.dot(pos, 0.65 + hash(i + 897), 13., rgb(0x9fedff) * light);
    }
}

// Viewed from the side, a jellyfish bell consists of curved meridians
// joined at its apex. A contraction travels down the arms a little later.
pub(super) fn medusa(f: &mut Frame, t: f32) {
    let swim = 1.7 * t;
    let squeeze = wave(swim);
    let axis = polar(-0.33 + 0.41 * (t * 0.21).sin());
    let c = f.drift(t, p(446., 336.)) + axis * (146. + 22. * swim.sin());
    let r = 126. + 35. * squeeze;
    let h = 182. - 27. * squeeze;
    let bell = |u: f32, v: f32| {
        let angle = u * 1.79;
        let (s, z) = v.sin_cos();
        let flare = 1. + 0.047 * u * u * (v * 9. + t * 1.28).sin();
        let w = r * angle.sin() * flare;
        let x = h * angle.cos() + w * z * 0.25 + 8. * u.powi(4) * (12. * v - t).sin();
        c + p(x, s * w).turn(axis)
    };
    let deep = rgb(0x4b4bf9);
    let cool = rgb(0x2cceff);
    let rim = rgb(0x96fff4);
    let rose = rgb(0xe482ff);
    f.haze(c + axis * (h * 0.28), r * 1.35, deep * 0.18);
    f.haze(
        c + axis * (h * 0.63),
        r * 0.82,
        cool * (0.19 + 0.10 * squeeze),
    );
    for j in 0..48 {
        let v = TAU * j as f32 / 48. + t * 0.16;
        let bright = wave(v + PI * 0.5);
        let mut prev = bell(0., v);
        for i in 1..=38 {
            let u = i as f32 / 38.;
            let pos = bell(u, v);
            let color = deep
                .mix(cool, 0.25 + 0.72 * bright)
                .mix(rose, u * u * 0.76)
                .mix(rim, wave(u * 6. - swim * 0.74).powi(5) * 0.68);
            let model = (0.32 + 0.71 * bright) * if j % 4 == 0 { 1.27 } else { 0.8 };
            f.line(
                prev,
                pos,
                if j % 4 == 0 { 1.42 } else { 0.71 },
                12.,
                color * model,
            );
            if j % 2 == 0 && i % 4 == 0 {
                f.haze(pos, 39., color * (0.21 * model));
            }
            prev = pos;
        }
    }
    for j in 0..11 {
        let u = 1. - j as f32 * 0.094;
        let mut prev = bell(u, 0.);
        for i in 1..=102 {
            let v = TAU * i as f32 / 102.;
            let pos = bell(u, v);
            let value = if j == 0 {
                0.7 + 0.29 * v.cos()
            } else {
                0.16 + 0.08 * (6. * u - swim).cos()
            };
            f.line(
                prev,
                pos,
                if j == 0 { 1.46 } else { 0.65 },
                12.,
                rim.mix(rose, u * u) * value,
            );
            if j == 0 {
                f.haze(pos, 25., rose * (0.30 * value));
            }
            prev = pos;
        }
    }
    for j in 0..35 {
        let v = j as f32 * 2.4 + t * 0.16;
        let start = bell(1., v);
        let len = 210. + 365. * hash(j + 5);
        let w = 0.63 + hash(j + 45) * 0.75;
        let mut prev = start;
        for i in 1..=76 {
            let u = i as f32 / 76.;
            let s = u * len;
            let phase = 0.022 * s - swim * 1.33 + v * 0.35;
            let y = (s * 0.011 - t * 1.3).sin() * 32.
                + 18. * phase.cos()
                + 55. * (v - s * 0.008 + t * 0.62).sin()
                - v.sin() * 65.;
            let pos = start + p(-s, y * ease(u * 2.6)).turn(axis);
            let spark = wave(0.03 * s - 2.3 * swim + v).powi(12);
            let value = (0.24 + hash(j + 12) * 0.53 + spark * 0.53) * ease((1. - u) * 2.4);
            let color = rose.mix(cool, u + 0.34 * v.sin()).mix(rim, spark);
            f.line(prev, pos, w, 9., color * value);
            if j % 4 == 0 && i % 4 == 0 {
                f.dot(pos, 1.8, 18., color * (value * (0.82 + 0.73 * spark)));
            }
            prev = pos;
        }
    }
    for j in 0..320 {
        let u = hash(j);
        let v = hash(j + 872) * TAU + t * 0.16;
        let light = wave(t * 1.7 + v + 5. * u);
        f.dot(
            bell(u, v),
            0.78 + 1.05 * hash(j + 467),
            11.,
            rim * (0.36 + 0.85 * light),
        );
    }
    for j in 0..125 {
        let u = (hash(j) + t * (0.018 + 0.025 * hash(j + 149))).fract();
        let y = (hash(j + 454) - 0.5) * 670. + 28. * (t + j as f32).sin();
        let pos = c + p(290. - 1030. * u, y).turn(axis);
        let power = (PI * u).sin() * wave(t + j as f32) * 0.64;
        f.dot(pos, 0.6 + 1.24 * hash(j + 239), 14., cool * power);
    }
}

pub(super) fn dunes(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(f.half.x * 0.81, 292.));
    let width = 0.84 * f.half.x.min(1500.);
    let tilt = polar(0.09 * (t * 0.34).sin());
    let mut horizon = [f32::MAX; 161];
    for j in 0..46 {
        let v = 1. - 2. * j as f32 / 45.;
        let mut prev = P::default();
        let mut visible = false;
        for (i, top) in horizon.iter_mut().enumerate() {
            let u = i as f32 / 80. - 1.;
            let height = 95. * (4.6 * u + 2.8 * v + 0.46 * t).sin()
                + 65. * (4.1 * u - 3.8 * v + 0.31 * t).cos()
                + 42. * (7.4 * u + 4. * v - 0.6 * t).cos();
            let x = u * width;
            let y = 143. * v - height * (1. - u * u);
            let pos = c + p(x, y).turn(tilt);
            let mask = y < *top;
            *top = top.min(y);
            let fade = ease((1. - u.abs()) * 2.2) * ease((1. - v.abs()) * 3.6);
            let value = (0.68 + height * 0.0027) * fade;
            let color = rgb(0x155ec1)
                .mix(rgb(0x16daa2), 0.48 + 0.36 * v + 0.003 * height)
                .mix(rgb(0xccffe4), 0.008 * (height - 55.));
            if i > 0 && mask && visible {
                f.line(prev, pos, 0.93, 5., color * value);
            }
            visible = mask;
            prev = pos;
        }
    }
}

pub(super) fn fireflies(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(f.half.x * 0.62, 330.));
    let width = f.half.x.min(1370.) * 0.60;
    let path = |t: f32, phase: f32| {
        let x = width * (0.76 * (t * 0.63 + phase).sin() + 0.24 * (1.08 * t + phase).cos());
        let y = 176. * (1.04 * t + phase).cos() + 88. * (0.85 * t - phase).cos();
        c + p(x, y)
    };
    for j in 0..3 {
        let phase = j as f32 * TAU / 3.;
        let tint = [rgb(0x41ffee), rgb(0x8672ff), rgb(0xff618f)][j];
        // Follow the source with a few flowing tails, then scatter drifting
        // embers along the same path. Short trails keep the rest pitch black.
        for k in 0..7 {
            let mut prev = path(t, phase);
            for i in 1..=105 {
                let u = i as f32 / 105.;
                let tau = t - 2.47 * u;
                let spin = 3.2 * tau + k as f32 * 0.8976 + phase;
                let pos = path(tau, phase) + polar(spin) * (39. * u.sqrt());
                let power = (1. - u).powi(2) * (0.58 + 0.29 * spin.cos());
                f.line(prev, pos, 1.26, 12., tint * power);
                if k == 0 && i % 2 == 0 {
                    f.haze(pos, 62., tint * (power * 0.32));
                }
                prev = pos;
            }
        }
        let source = path(t, phase);
        f.haze(source, 49., tint * 0.82);
        f.dot(source, 3.4, 23., tint.mix(rgb(0xfffbe8), 0.78));
        for i in 0..1150 {
            let u = (hash(i + 32) + t * (0.17 + 0.08 * hash(i + 789))).fract();
            let tau = t - u * 3.92;
            let a = hash(i + 187) * TAU + tau * 1.58 + phase;
            let radius = (0.31 + u * 2.65) * 38. * hash(i + 2567).powi(2);
            let offset = polar(a + 3. * u) * radius
                + polar(tau * 4.6 + i as f32 * (PI / 3.)) * (12. + 14. * u);
            let pos = path(tau, phase) + offset;
            let factor = (1. - u) * (0.90 - u * 0.49) * (0.55 + 0.81 * hash(i + 127));
            let color = tint.mix(rgb(0xfff4da), 0.65 * factor.powi(2));
            f.dot(pos, 0.83 + 1.57 * hash(i + 75), 12., color * factor);
        }
    }
}
