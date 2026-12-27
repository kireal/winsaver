use crate::canvas::*;
use std::f32::consts::{PI, TAU};

// Rotate the 3D point around two axes, then project it onto the image plane.
// Return the camera-space depth for shading the back-facing strands.
fn project(xy: P, z: f32, pitch: P, roll: P) -> (P, f32) {
    let yz = p(xy.y, z).turn(pitch);
    let point = p(xy.x, yz.x).turn(roll) * (1700. / (1700. - yz.y));
    (point, yz.y)
}

pub(super) fn trefoil(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(354., 340.));
    let pitch = polar(0.34 + 0.77 * (0.26 * t).sin());
    let roll = polar(t * 0.23);
    let spin = polar(t * 0.15);
    let tube = 94. + 19. * (0.49 * t).cos();
    for j in 0..19 {
        let phi = TAU * j as f32 / 19. + 0.53 * t;
        let mut prev = P::default();
        for i in 0..=308 {
            let u = i as f32 * TAU / 308.;
            let twist = phi + u * 7.;
            let (sz, cz) = (u * 3. + 0.32 * twist.sin()).sin_cos();
            let radius = tube + 32. * twist.cos();
            let xy = polar(u * 2.).turn(spin) * (188. + radius * cz);
            let (point, depth) = project(xy, radius * sz, pitch, roll);
            let pos = point + c;
            if i > 0 {
                let forward = 0.5 + depth / 511.;
                let glow = wave(4. * u - 1.7 * t + 0.51 * phi.cos()).powi(5);
                let color = rgb(0xa02ae8)
                    .mix(rgb(0xff4058), forward)
                    .mix(rgb(0xffaf49), 0.25 + 0.63 * twist.cos())
                    .mix(rgb(0xffebc6), glow * 0.86);
                let light = (0.26 + 0.78 * forward + 0.32 * glow) * (0.82 + 0.18 * twist.sin());
                f.line(prev, pos, 0.77 + 0.52 * forward, 7.8, color * light);
                if j % 4 == 0 && i % 2 == 0 {
                    f.haze(pos, 23., color * (0.27 * glow * light));
                }
            }
            prev = pos;
        }
    }
}

pub(super) fn bloom(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(385., 385.));
    let pitch = polar(0.73 * (t * 0.287).sin());
    let roll = polar(t * 0.13);
    let breath = wave(t * 0.7);
    let radius = 275. + 52. * breath;
    for i in 0..2150 {
        let u = (i as f32 + 0.5) / 2150.;
        let r = u.sqrt();
        let a = i as f32 * 2.399_963_1 + 0.78 * r * (t * 0.62).cos();
        let petal = (a * 7. + 5. * r + t * 0.63).sin();
        let axis = polar(a);
        let xy = axis * (r * radius * (1. + 0.16 * petal * u));
        let z = (1. - u).sqrt() * 133. * (0.72 + 0.52 * breath)
            + 62. * (r * 7. - t * 1.27).sin()
            + petal * r * 68.;
        let (point, depth) = project(xy, z - 51., pitch, roll);
        let pos = c + point;
        let wavefront = wave(r * 12. - t * 1.89);
        let hue = rgb(0xff4a62)
            .mix(rgb(0xffb235), 1.13 - u + 0.30 * petal)
            .mix(rgb(0xfffabe), wavefront * wavefront * 0.72);
        let light = (0.4 + 0.2 * petal + 0.29 * wavefront + depth * 0.0014) * ease((1. - u) * 8.);
        let half = 0.6 + u * (1.85 + 1.61 * wavefront);
        let dir = axis.turn(roll) * half;
        f.line(
            pos - dir,
            pos + dir,
            1.33 + wavefront,
            8.,
            hue * (light * 1.23),
        );
    }
}

// Rings with square symmetry. A phase delay between slices turns a stack
// of rounded frames into an open, continuously twisting sculpture.
pub(super) fn prism(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(315., 346.));
    let pitch = polar(0.71 + 0.53 * (0.309 * t).cos());
    let roll = polar(0.218 * t);
    for j in 0..28 {
        let v = j as f32 / 27. * 2. - 1.;
        let twist = polar(t * 0.29 + v * (1.14 + 1.41 * (t * 0.325).sin()));
        let r = 136. + 43. * (3.72 * v - t * 0.73).cos();
        let z = v * 225.;
        let mut prev = P::default();
        for i in 0..=64 {
            let a = TAU * i as f32 / 64.;
            let q = polar(a);
            let bevel = (q.x.abs().powi(8) + q.y.abs().powi(8)).powf(-0.125);
            let (pt, depth) = project(q.turn(twist) * (r * bevel), z, pitch, roll);
            let pos = c + pt;
            let shine = wave(a * 4. + v * 4. - t * 1.2).powi(4);
            let color = rgb(0x6452fd)
                .mix(rgb(0xee56cc), wave(2. * v + t * 0.29))
                .mix(rgb(0x75ecff), wave(3. * v - t * 0.48).powi(3))
                .mix(rgb(0xffedff), 0.62 * shine);
            let light = 0.56 + 0.00136 * depth + 0.11 * shine;
            if i > 0 {
                f.line(prev, pos, 1.27, 10., color * (1.16 * light));
            }
            prev = pos;
        }
    }
}

pub(super) fn echo(f: &mut Frame, t: f32) {
    let c = f.drift(t, p(390., 390.));
    let roll = polar(t * 0.117);
    let phi = 1.06 * (t * 0.19).sin();
    for j in 0..14 {
        let v = j as f32 / 13.;
        let offset = 0.34 * (v - 0.5);
        let mut prev = P::default();
        for i in 0..=460 {
            let a = TAU * i as f32 / 460.;
            let theta = a + offset * 0.05;
            let x = 204. * (theta * 3. + phi + offset).sin() + 78. * (theta * 7. - 0.29 * t).cos();
            let y = 204. * (theta * 4. + t * 0.30 - offset).cos() + 78. * (theta * 5. + phi).sin();
            let pt = c + p(x, y).turn(roll);
            let tint = wave(3. * a + v * PI - t * 0.57);
            let light = wave(theta * 5. - t + v * 2.);
            let color = rgb(0x279fc3)
                .mix(rgb(0x5dffae), tint)
                .mix(rgb(0xeaffcf), 0.82 * light.powi(5));
            if i > 0 {
                f.line(prev, pt, 0.76, 5., color * (0.31 + 0.86 * light * light));
            }
            prev = pt;
        }
    }
}
