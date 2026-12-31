use deskroach::Scene;

fn advance(scene: &mut Scene, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        scene.tick(1.0 / 60.0, 1920.0, 1080.0, 1.0, None);
    }
}
fn painted_mass(scene: &Scene, index: usize) -> u64 {
    let n = scene.size(index) as usize;
    let mut pixels = vec![0; n * n];
    scene.paint(index, &mut pixels);
    assert_eq!(pixels[0], 0);
    for &pixel in &pixels {
        for shift in [0, 8, 16] {
            assert!((pixel >> shift) & 255 <= pixel >> 24);
        }
    }
    pixels.iter().map(|p| (p >> 24) as u64).sum::<u64>() / 255
}

#[test]
fn automatic_breeding_reaches_the_cap_and_all_young_mature() {
    for seed in 0..12 {
        let mut scene = Scene::new(seed);
        scene.aging = false;
        assert_eq!(scene.limit, 24);
        scene.set_limit(12);
        let mut paired = false;
        let mut egg = false;
        let mut previous = 3;
        for frame in 0..60 * 110 {
            scene.tick(1.0 / 60.0, 1920.0, 1080.0, 1.0, None);
            if scene.stage() == "正在配对" {
                paired = true;
            }
            if scene.stage() == "正在孵化" {
                egg = true;
                assert!(paired);
            }
            if scene.count > previous {
                assert!(paired && egg);
                assert_eq!(scene.count, previous + 1);
                previous = scene.count;
            }
            if frame == 60 * 12 {
                assert!(scene.count >= 6, "seed {seed}: {}", scene.stage());
            }
            assert!(scene.count <= 12);
        }
        assert_eq!(scene.count, 12, "seed {seed}");
        assert_eq!(scene.adults(), 12);
        assert!(!scene.can_pair());
        assert_eq!(scene.layers(), 12);
    }
}

#[test]
fn one_manual_brood_hatches_and_grows_while_auto_is_off() {
    let mut s = Scene::new(7);
    s.set_breeding(false);
    advance(&mut s, 20.0);
    assert_eq!(s.count, 3);
    s.pair_now();
    assert!(!s.can_pair());
    advance(&mut s, 4.9);
    assert_eq!(s.stage(), "正在孵化");
    assert_eq!(s.layers(), 4);
    assert!(painted_mass(&s, 3) > 70);
    s.paused = true;
    advance(&mut s, 8.0);
    assert_eq!(s.stage(), "正在孵化");
    s.paused = false;
    advance(&mut s, 4.8);
    assert_eq!((s.count, s.adults(), s.layers()), (6, 3, 6));
    let stride = s.size(3);
    let first = painted_mass(&s, 3);
    advance(&mut s, 13.0);
    let mid = painted_mass(&s, 3);
    advance(&mut s, 26.0);
    let end = painted_mass(&s, 3);
    assert_eq!(s.adults(), 6);
    assert_eq!(s.count, 6);
    assert_eq!(s.size(3), stride);
    assert!(
        first * 2 < mid && mid < end && first * 4 < end,
        "{first} -> {mid} -> {end}"
    );
}

#[test]
fn limit_changes_and_resets_never_leave_a_phantom_egg() {
    let mut s = Scene::new(56);
    s.set_count(1);
    assert!(!s.can_pair());
    advance(&mut s, 18.0);
    assert_eq!(s.count, 1);
    s.set_count(2);
    s.set_limit(3);
    s.pair_now();
    advance(&mut s, 12.0);
    assert_eq!((s.count, s.layers()), (3, 3));
    s.set_limit(1);
    advance(&mut s, 16.0);
    assert_eq!(s.count, 3);
    s.set_limit(24);
    s.pair_now();
    advance(&mut s, 4.9);
    assert_eq!(s.layers(), 4);
    s.set_count(6);
    advance(&mut s, 0.2);
    assert_eq!((s.count, s.layers(), s.adults()), (6, 6, 6));
    s.pair_now();
    advance(&mut s, 0.35);
    s.scatter();
    s.set_breeding(false);
    advance(&mut s, 10.0);
    assert_eq!((s.layers(), s.adults()), (6, 6));
}

#[test]
fn display_changes_preserve_the_colony() {
    let mut s = Scene::new(3852);
    s.aging = false;
    s.set_limit(24);
    for second in 0..220 {
        let (w, h, dpi) = if second % 13 < 8 {
            (2048.0, 1152.0, 1.25)
        } else {
            (1280.0, 720.0, 1.0)
        };
        s.scale = [0.7, 1.0, 1.5][second % 3];
        for _ in 0..30 {
            s.tick(1.0 / 30.0, w, h, dpi, Some((45.0, 45.0)));
            assert!(s.layers() <= 24 && s.count >= s.adults());
        }
        if second % 9 == 0 {
            for i in 0..s.layers() {
                assert!(painted_mass(&s, i) > 10);
            }
        }
    }
    assert_eq!(s.count, 24);
    assert_eq!(s.adults(), 24);
}
