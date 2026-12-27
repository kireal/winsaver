use crate::canvas::*;
use std::f32::consts::TAU;

pub(super) fn umbra(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(407., 228.));
    let roll = polar(0.29 * (t * 0.18).sin() - 0.18);
    let inclination = 0.19 + 0.09 * (0.27 * t).sin();
    let hot = rgb(0xffedd1);
    let gold = rgb(0xff952e);
    let rust = rgb(0xc53619);
    let scale = 1.12 + 0.086 * (t * 0.45).cos();

    // A stylized lensed disk. Lift the far side around a moving silhouette.
    let track = |r: f32, a: f32| {
        let (s, cos) = a.sin_cos();
        let x = r * cos;
        let bend = 1. / (1. + (x / 114.).powi(4));
        let rise = s.min(0.) * (112. - r * 0.071) * bend;
        let y = r * s * inclination + rise;
        c + p(x, y).turn(roll) * scale
    };

    // Broken concentric paths travel at different orbital speeds.
    for i in 0..3800 {
        let v = hash(i + 2478);
        let r = 128. + v * v * 358.;
        let a = hash(i) * TAU + t * 1.84 * (128. / r).powf(1.5);
        let extent = (0.008 + 0.18 * hash(i + 1492).powi(3)) * 165. / r;
        let pos = track(r, a);
        let side = wave(a + 1.57);
        let power = (0.54 + 0.77 * hash(i + 4011)) * (0.52 + 0.64 * side) * ease((1. - v) * 1.4);
        let color = rust.mix(gold, 0.91 - v).mix(hot, (1. - v).powi(4));
        f.line(
            pos,
            track(r, a + extent),
            0.62 + 0.66 * hash(i + 364),
            9.,
            color * power,
        );
        if i % 4 == 0 {
            f.haze(pos, 18. + v * 22., gold * (power * 0.22));
        }
    }
    for j in 0..8 {
        let mut prev = P::default();
        let r = 100. + 1.16 * j as f32;
        for i in 0..=157 {
            let a = i as f32 / 157. * TAU;
            let pos = c + (polar(a) * (r * scale)).turn(roll);
            let light = wave(a * 2. - t * 0.48);
            let power = (0.48 + 0.52 * light) * (1. - (j as f32 / 8.).sqrt());
            if i > 0 {
                f.line(prev, pos, 1.14, 24., gold.mix(hot, 0.65 * light) * power);
                if j == 0 {
                    f.haze(pos, 37., gold * (power * 0.23));
                }
            }
            prev = pos;
        }
    }
    for i in 0..680 {
        let v = hash(i + 235);
        let angle = TAU * hash(i) + t * (0.2 + 0.34 * (1. - v));
        let (s, cos) = angle.sin_cos();
        let x = (190. + v * 435.) * cos;
        let y = s * (78. + 163. * hash(i + 2419)) * (0.41 + 0.59 * v);
        if x * x + y * y > 120. * 120. {
            let light = wave(t * 1.4 + hash(i + 332) * TAU) * (1. - v) * 0.72;
            f.dot(
                c + p(x, y).turn(roll) * scale,
                0.57 + 0.93 * hash(i + 710),
                9.,
                gold.mix(hot, v) * light,
            );
        }
    }
}

pub(super) fn voyage(f: &mut Frame, t: f32) {
    let c = f.drift(t, f.half * 0.52);
    let turn = polar(0.08 * t);
    let scale = f.half.x.max(f.half.y);
    for i in 0..1820 {
        let age = (hash(i) + t * (0.078 + hash(i + 3730) * 0.065)).fract();
        let angle = hash(i + 235) * TAU;
        let axis = polar(angle).turn(turn);
        let radial = (0.09 + 0.85 * hash(i + 501).sqrt()) * scale;
        let z = 1. - age;
        let dist = radial * 0.285 / (z + 0.033);
        let offset = axis * dist;
        let pt = c + offset;
        if pt.x.abs() > f.half.x + 100. || pt.y.abs() > f.half.y + 100. {
            continue;
        }
        let heat = hash(i + 731);
        let light = (0.24 + 1.02 * hash(i + 3471)) * ease(age * 1.3) * ease(z * 27.);
        let color = rgb(0x507cf7)
            .mix(rgb(0xd5faff), heat * 1.52)
            .mix(rgb(0xff9978), 5. * (heat - 0.8));
        let len = (0.93 + dist * 0.0039 / (z + 0.035)).min(55.);
        f.line(
            pt,
            pt - axis * len,
            0.42 + 0.91 * age.powi(4),
            9.,
            color * light,
        );
        if i % 17 == 0 {
            f.haze(pt, 15. + 18. * age, color * (0.24 * light));
            f.dot(pt, 2.05 * age, 16., color * (1.44 * light));
        }
    }
}
