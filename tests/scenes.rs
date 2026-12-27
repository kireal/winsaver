use winsaver::{Frame, Scene};

#[test]
fn each_scene_has_unique_name_and_moving_finite_geometry() {
    let mut frame = Frame::default();
    for scene in Scene::ALL {
        assert_eq!(Scene::from_name(scene.name()), Some(scene));
        for (w, h) in [
            (160, 90),
            (1080, 1920),
            (3440, 1440),
            (1000, 1000),
            (3840, 2160),
        ] {
            let initial = frame.render(scene, w, h, 15., 78).to_vec();
            assert!(!initial.is_empty());
            assert!(initial.len() <= 16384);
            assert!(initial.iter().all(|s| s.ends.iter().all(|v| v.is_finite())
                && s.radius.is_finite()
                && s.glow.is_finite()));
            let next = frame.render(scene, w, h, 15.1, 78);
            let moved = initial
                .iter()
                .zip(next)
                .filter(|(a, b)| a.ends != b.ends)
                .count();
            assert!(moved > initial.len() * 9 / 10, "{scene:?}: {moved} moved");
            let again = frame.render(scene, w, h, 15., 78);
            assert_eq!(initial.len(), again.len());
            assert!(
                initial
                    .iter()
                    .zip(again)
                    .all(|(a, b)| a.ends == b.ends && a.rgba == b.rgba)
            );
        }
    }
}

#[test]
fn empty_target_is_harmless() {
    let mut f = Frame::default();
    assert!(f.render(Scene::Silk, 0, 0, 1., 0).is_empty());
    assert!(f.render(Scene::Silk, 31, 0, 1., 0).is_empty());
    assert!(f.render(Scene::Silk, 100, 100, f64::NAN, 0).is_empty());
}

#[test]
#[ignore = "extended sampling of scene bounds"]
fn framing() {
    let mut frame = Frame::default();
    for scene in Scene::ALL {
        if scene == Scene::Voyage {
            continue;
        } // stars fly past the camera
        for (w, h) in [(1000, 1000), (1000, 1820), (1910, 1000), (2390, 1000)] {
            let mut worst = [0_f32; 2];
            let mut clipped = 0;
            let mut count = 0;
            for n in 0..240 {
                let geo = frame.render(scene, w, h, n as f64 * 0.735, 0);
                for s in geo {
                    if s.rgba[0].max(s.rgba[1]).max(s.rgba[2]) < 105 {
                        continue;
                    }
                    let x = s.ends[0];
                    let y = s.ends[1];
                    let dx = (-x).max(x - w as f32);
                    let dy = (-y).max(y - h as f32);
                    count += 1;
                    if dx > 0. || dy > 0. {
                        clipped += 1;
                        worst[0] = worst[0].max(dx);
                        worst[1] = worst[1].max(dy);
                    }
                }
            }
            assert!(count > 0);
            assert_eq!(clipped, 0, "{scene:?} {w}x{h} worst overshoot {worst:?}");
        }
    }
}
