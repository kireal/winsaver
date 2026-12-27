use winsaver::{Playback, Scene, Settings};

#[test]
fn settings_round_trip_and_validation() {
    let custom = Settings {
        scene: Scene::Fireflies,
        shuffle: false,
        fps: 24,
        brightness: 55,
        interval: 120,
        speed: 150,
        black_after: 0,
    };
    assert_eq!(Settings::parse(&custom.encode()), custom);
    let bad = Settings::parse(
        "scene=Bad\nshuffle=no\ninterval=0\nfps=122\nblack_after=-2\nbrightness=1000\nspeed=0",
    );
    assert_eq!(
        bad,
        Settings {
            brightness: 85,
            speed: 50,
            ..Settings::default()
        }
    );
}

#[test]
fn shuffle_has_complete_cycles_and_no_adjacent_repeats() {
    let s = Settings {
        black_after: 0,
        ..Settings::default()
    };
    for seed in 0..120 {
        let play = Playback::new(s, seed, Some(Scene::Prism));
        assert_eq!(play.sample(1.).unwrap().scene, Scene::Prism);
        let mut last = None;
        for pass in 0..15 {
            let mut seen = Vec::new();
            for i in 0..Scene::ALL.len() {
                let time = (pass * Scene::ALL.len() + i) as f64 * f64::from(s.interval);
                let scene = play.sample(time + 1.).unwrap().scene;
                assert_ne!(last, Some(scene));
                assert!(!seen.contains(&scene));
                seen.push(scene);
                last = Some(scene);
            }
        }
    }
}

#[test]
fn solo_stays_on_selection_and_fades_to_sleep() {
    let s = Settings {
        shuffle: false,
        scene: Scene::Voyage,
        speed: 50,
        black_after: 5,
        ..Settings::default()
    };
    let play = Playback::new(s, 98384, None);
    let full = play.sample(60.).unwrap();
    assert_eq!(full.time, 30.);
    assert_eq!(full.scene, Scene::Voyage);
    assert!((full.brightness - 0.68).abs() < 0.0001);
    assert!(play.sample(298.).unwrap().brightness < full.brightness);
    assert!(play.sample(300.).is_none());
    assert!(play.sample(9999.).is_none());
}

#[test]
fn fades_are_black_between_scenes() {
    let play = Playback::new(Settings::default(), 12, None);
    for seconds in [0., 60., 120., 180.] {
        assert_eq!(play.sample(seconds).unwrap().brightness, 0.);
        assert!(play.sample(seconds + 0.05).unwrap().brightness < 0.01);
        assert!(play.sample(seconds + 59.95).unwrap().brightness < 0.01);
    }
}
