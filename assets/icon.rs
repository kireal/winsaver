//! Small orbital mark for the native executable. Render supersampled ARGB
//! icon sizes at build time so the asset needs no external image tooling.
use std::{fs, io, path::Path};

fn color(x: f32, y: f32) -> Option<[u8; 3]> {
    if x.abs().powi(4) + y.abs().powi(4) > 0.95 {
        return None;
    }
    let mut col = [15, 19, 29];
    for (i, tint) in [[134, 119, 250], [74, 174, 250], [125, 248, 214]]
        .into_iter()
        .enumerate()
    {
        let (sin, cos) = (-0.83 + (i as f32) * 0.39).sin_cos();
        let u = (x * cos + y * sin) / 0.79;
        let v = (y * cos - x * sin) / 0.32;
        let r = (u * u + v * v).sqrt();
        let stroke = (r - 1.).abs() / (u * u * 1.6 + v * v * 9.77).sqrt();
        if stroke < 0.051 {
            col = tint;
        }
    }
    if (x - 0.52).hypot(y + 0.58) < 0.115 {
        col = [221, 255, 245];
    }
    Some(col)
}

fn sample(x: u32, y: u32, size: u32) -> [u8; 4] {
    let mut sum = [0_u32; 3];
    let mut count = 0;
    for i in 0..16 {
        let coord = |pixel, sub| ((pixel * 4 + sub) as f32 + 0.5) / (2. * size as f32) - 1.;
        if let Some(rgb) = color(coord(x, i % 4), -coord(y, i / 4)) {
            for j in 0..3 {
                sum[j] += rgb[2 - j] as u32;
            }
            count += 1;
        }
    }
    let [b, g, r] = sum.map(|n| (n / count.max(1)) as u8);
    [b, g, r, (255 * count / 16) as u8]
}

pub fn write(path: &Path) -> io::Result<()> {
    let sizes = [16_u32, 24, 32, 48, 64];
    let mut header = vec![0, 0, 1, 0, sizes.len() as u8, 0];
    let mut data = Vec::new();
    for size in sizes {
        let offset = 6 + 16 * sizes.len() + data.len();
        let mask_size = size.div_ceil(32) * 4 * size;
        let image_size = size * size * 4 + mask_size;
        header.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        header.extend((40 + image_size).to_le_bytes());
        header.extend((offset as u32).to_le_bytes());
        for value in [40, size, size * 2, 0x0020_0001, 0, image_size, 0, 0, 0, 0] {
            data.extend(value.to_le_bytes());
        }
        for y in 0..size {
            for x in 0..size {
                data.extend(sample(x, y, size));
            }
        }
        data.resize(data.len() + mask_size as usize, 0);
    }
    header.extend(data);
    fs::write(path, header)
}
