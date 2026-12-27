//! Read back the exact GPU output for inspection. No capture code runs in the saver.
#[cfg(windows)]
use std::{
    env,
    fs::File,
    io::{BufWriter, Write},
    time::Instant,
};
#[cfg(windows)]
use winsaver::{
    Frame, Scene,
    gpu::{Renderer, View},
};

#[cfg(windows)]
fn png_file(path: &str, w: u32, h: u32, bgra: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path)?), w, h);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header()?;
    let rgb: Vec<_> = bgra
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|v| [v[2], v[1], v[0]])
        .collect();
    writer.write_image_data(&rgb)?;
    Ok(())
}

#[cfg(windows)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().collect();
    let arg = |n: usize, fallback| args.get(n).map(String::as_str).unwrap_or(fallback);
    let cmd = arg(1, "sheet");
    let w = arg(2, "640").parse::<u32>()?;
    let h = arg(3, "360").parse::<u32>()?;
    let t = arg(4, "0").parse::<f64>()?;
    let light = arg(5, "0.68").parse::<f32>()?;
    let gpu = Renderer::new()?;
    eprintln!("Adapter: {}", gpu.adapter_name()?);
    let mut frame = Frame::default();
    let (cols, rows) = if cmd == "sheet" { (2, 5) } else { (1, 1) };
    let target = gpu.offscreen(w * cols, h * rows)?;
    let mut reader = gpu.reader(&target)?;
    gpu.clear(&target);

    match cmd {
        "sheet" => {
            for (i, scene) in Scene::ALL.into_iter().enumerate() {
                let view = View {
                    x: i as u32 % cols * w,
                    y: i as u32 / cols * h,
                    width: w,
                    height: h,
                };
                gpu.draw(&target, view, frame.render(scene, w, h, t, 0), light)?;
            }
            png_file(arg(6, "sheet.png"), w * cols, h * rows, reader.read()?)?;
        }
        "video" => {
            let fps = 30;
            let seconds = arg(6, "4").parse::<u32>()?;
            let selected = Scene::from_name(arg(7, ""));
            let mut stdout = BufWriter::new(std::io::stdout().lock());
            for scene in Scene::ALL {
                if selected.is_some() && selected != Some(scene) {
                    continue;
                }
                for i in 0..seconds * fps {
                    let fade = (i.min(seconds * fps - i) as f32 / 14.).min(1.);
                    let time = t + f64::from(i) / f64::from(fps);
                    gpu.clear(&target);
                    gpu.draw(
                        &target,
                        target.full(),
                        frame.render(scene, w, h, time, 0),
                        light * fade,
                    )?;
                    stdout.write_all(reader.read()?)?;
                }
            }
            stdout.flush()?;
        }
        "audit" => {
            let samples = arg(6, "60").parse::<usize>()?;
            let mut persistent = vec![true; (w * h) as usize];
            for scene in Scene::ALL {
                persistent.fill(true);
                let mut max_level = 0;
                let mut max_coverage = 0_f64;
                let mut max_mean = 0_f64;
                let mut max_count = 0;
                let mut cpu = 0.;
                for n in 0..samples {
                    let clock = Instant::now();
                    let strokes = frame.render(scene, w, h, t + n as f64 * 0.731, 0);
                    cpu += clock.elapsed().as_secs_f64();
                    max_count = max_count.max(strokes.len());
                    gpu.clear(&target);
                    gpu.draw(&target, target.full(), strokes, light)?;
                    let pixels = reader.read()?;
                    let mut on = 0;
                    let mut sum = 0_u64;
                    for (v, always) in pixels.as_chunks::<4>().0.iter().zip(&mut persistent) {
                        let level = v[0].max(v[1]).max(v[2]);
                        max_level = max_level.max(level);
                        *always &= level > 0;
                        on += u32::from(level > 0);
                        sum += v[0] as u64 + v[1] as u64 + v[2] as u64;
                    }
                    max_coverage = max_coverage.max(on as f64 / f64::from(w * h));
                    max_mean = max_mean.max(sum as f64 / (765. * f64::from(w * h)));
                }
                let stuck = persistent.iter().filter(|p| **p).count();
                println!(
                    "{:10} black >= {:5.2}%   mean <= {:4.2}%   peak {:3}   always lit {:6}  {:5} instances   {:5.1} us/frame geometry",
                    scene.name(),
                    100. * (1. - max_coverage),
                    max_mean * 100.,
                    max_level,
                    stuck,
                    max_count,
                    cpu * 1e6 / samples as f64
                );
            }
        }
        _ => {
            let scene =
                Scene::from_name(cmd).ok_or("expected a scene name, sheet, video, or audit")?;
            gpu.draw(
                &target,
                target.full(),
                frame.render(scene, w, h, t, 0),
                light,
            )?;
            png_file(arg(6, "still.png"), w, h, reader.read()?)?;
        }
    }
    Ok(())
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The frame inspector requires Direct3D 11 on Windows.");
}
