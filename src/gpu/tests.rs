use super::*;
use crate::{Frame, Scene};

#[test]
#[ignore = "requires a Direct3D-capable Windows host"]
fn black_background_and_sdr_ceiling() -> Result<()> {
    let gpu = Renderer::new()?;
    let mut frame = Frame::default();
    let mut issues = Vec::new();
    for (w, h) in [(960, 540), (1120, 480), (540, 960), (720, 720)] {
        let target = gpu.offscreen(w, h)?;
        let mut reader = gpu.reader(&target)?;
        for scene in Scene::ALL {
            let mut always_lit = vec![true; (w * h) as usize];
            for n in 0..24 {
                let strokes = frame.render(scene, w, h, n as f64 * 1.61, 568);
                gpu.clear(&target);
                gpu.draw(&target, target.full(), strokes, 0.68)?;
                let mut lit = 0;
                for (px, persistent) in reader
                    .read()?
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(&mut always_lit)
                {
                    let peak = px[0].max(px[1]).max(px[2]);
                    assert!(peak <= 174, "{scene:?} over brightness ceiling");
                    *persistent &= peak > 0;
                    lit += u32::from(peak > 0);
                }
                assert!(lit > 0, "{scene:?} went dark");
                assert!(
                    lit < w * h * 3 / 10,
                    "{scene:?} lit {lit} pixels at {w}×{h}"
                );
            }
            let count = always_lit.iter().filter(|&&on| on).count();
            if count > 0 {
                issues.push((scene.name(), w, h, count));
            }
        }
        gpu.clear(&target);
        gpu.draw(&target, target.full(), frame.strokes(), 0.)?;
        assert!(
            reader
                .read()?
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[..3] == [0, 0, 0])
        );
    }
    assert!(issues.is_empty(), "continuously lit samples: {issues:?}");
    Ok(())
}

#[test]
#[ignore = "offscreen GPU time benchmark"]
fn timestamp_draws() -> Result<()> {
    let gpu = Renderer::new()?;
    println!("D3D11 GPU timestamps on {}", gpu.adapter_name()?);
    let mut frame = Frame::default();
    let query = |kind| -> Result<ID3D11Query> {
        let mut out = None;
        unsafe {
            gpu.device.CreateQuery(
                &D3D11_QUERY_DESC {
                    Query: kind,
                    MiscFlags: 0,
                },
                Some(&mut out),
            )?;
        }
        Ok(out.unwrap())
    };
    let clock = query(D3D11_QUERY_TIMESTAMP_DISJOINT)?;
    let first = query(D3D11_QUERY_TIMESTAMP)?;
    let last = query(D3D11_QUERY_TIMESTAMP)?;
    let ctx = &gpu.context;
    for (w, h) in [(3440, 1440), (3840, 2160)] {
        let target = gpu.offscreen(w, h)?;
        let mut reader = gpu.reader(&target)?;
        for scene in Scene::ALL {
            let mut times = Vec::new();
            for n in 0..7 {
                let strokes = frame.render(scene, w, h, n as f64 * 4.138, 0);
                gpu.clear(&target);
                gpu.draw(&target, target.full(), strokes, 0.68)?;
                unsafe {
                    ctx.Begin(&clock);
                    ctx.End(&first);
                }
                const REPEATS: usize = 32;
                for _ in 0..REPEATS {
                    gpu.clear(&target);
                    gpu.draw(&target, target.full(), strokes, 0.68)?;
                }
                unsafe {
                    ctx.End(&last);
                    ctx.End(&clock);
                }
                // Block on a copy ordered after the timestamp batch.
                reader.read()?;
                let mut hz = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
                let mut start = 0u64;
                let mut end = 0u64;
                unsafe {
                    ctx.GetData(
                        &clock,
                        Some((&raw mut hz).cast()),
                        size_of_val(&hz) as u32,
                        0,
                    )?;
                    ctx.GetData(&first, Some((&raw mut start).cast()), 8, 0)?;
                    ctx.GetData(&last, Some((&raw mut end).cast()), 8, 0)?;
                }
                if !hz.Disjoint.as_bool() && hz.Frequency > 0 && end > start {
                    times.push(1e6 * (end - start) as f64 / (hz.Frequency as f64 * REPEATS as f64));
                }
            }
            assert!(!times.is_empty());
            times.sort_by(f64::total_cmp);
            println!(
                "{w}×{h} {:10} median {:5.1} us/frame (clear + upload + draw, no Present)",
                scene.name(),
                times[times.len() / 2]
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "requires Windows WARP"]
fn software_fallback() -> Result<()> {
    let gpu = Renderer::with_driver(D3D_DRIVER_TYPE_WARP)?;
    assert!(gpu.software);
    let mut frame = Frame::default();
    let target = gpu.offscreen(1280, 720)?;
    let mut reader = gpu.reader(&target)?;
    gpu.clear(&target);
    gpu.draw(
        &target,
        target.full(),
        frame.render(Scene::Umbra, 1280, 720, 7., 1),
        0.68,
    )?;
    assert!(reader.read()?.as_chunks::<4>().0.iter().any(|v| v[2] > 120));
    Ok(())
}
