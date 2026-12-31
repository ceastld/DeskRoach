use deskroach::{Scene, Species};

fn tick(scene: &mut Scene) {
    scene.tick(1. / 60., 1280., 720., 1., None);
}

fn until(scene: &mut Scene, seconds: usize, condition: impl Fn(&Scene) -> bool) {
    for _ in 0..seconds * 60 {
        if condition(scene) {
            return;
        }
        tick(scene);
    }
    panic!("timed out at {:?}", scene.stage());
}

fn web() -> Scene {
    let mut s = Scene::new(28);
    s.select(Some(Species::Spider));
    s.set_count(1);
    s.set_auto_web(false);
    s.weave_now();
    assert!(s.predation() && !s.can_release_fly());
    until(&mut s, 32, Scene::can_release_fly);
    s
}

fn frame(s: &Scene, i: usize) -> Vec<u32> {
    let mut pixels = vec![0; (s.size(i) * s.size(i)) as usize];
    s.paint(i, &mut pixels);
    assert!(pixels
        .iter()
        .all(|px| (0..3).all(|k| ((px >> (8 * k)) & 255) <= px >> 24)));
    pixels
}

#[test]
fn collision_wrapping_and_consumption_are_distinct_and_pause_together() {
    let mut s = web();
    s.set_limit(1);
    s.release_fly();
    assert_eq!(s.count, 1);
    s.set_limit(6);
    s.set_predation(false);
    s.release_fly();
    assert_eq!(s.count, 1);
    s.set_predation(true);
    let web = s.web_layer();
    s.release_fly();
    s.release_fly();
    assert_eq!(s.population_of(Species::Fly), 1);
    until(&mut s, 2, |s| s.stage() == "苍蝇被网困住");
    let struggling = frame(&s, 1);
    for _ in 0..10 {
        tick(&mut s);
    }
    assert_ne!(s.web_layer(), web);
    assert_ne!(frame(&s, 1), struggling);
    until(&mut s, 2, |s| s.stage() == "蜘蛛正在裹丝");
    let frozen = (s.web_layer(), frame(&s, 0), frame(&s, 1));
    s.paused = true;
    for _ in 0..600 {
        tick(&mut s);
    }
    assert_eq!(frozen, (s.web_layer(), frame(&s, 0), frame(&s, 1)));
    s.paused = false;
    until(&mut s, 2, |s| s.stage() == "蜘蛛正在进食");
    assert_eq!((s.layers(), s.count), (2, 2));
    let mass = |s: &Scene| frame(s, 1).iter().map(|p| p >> 24).sum::<u32>();
    let full = mass(&s);
    for _ in 0..120 {
        tick(&mut s);
    }
    assert!(mass(&s) < full / 2);
    until(&mut s, 2, |s| s.count == 1);
    assert_eq!(s.population_of(Species::Fly), 0);
    assert_eq!(s.population_of(Species::Spider), 1);
    assert_eq!(s.selection(), Some(Species::Spider));
    assert_eq!((s.layers(), s.remains_count()), (1, 0));
    assert!(!s.can_release_fly());
    for _ in 0..60 * 17 {
        tick(&mut s);
    }
    assert!(!s.can_release_fly());
    until(&mut s, 2, Scene::can_release_fly);
}

#[test]
fn interrupted_hunts_free_the_original_fly_without_removing_the_spider() {
    for action in 0..6 {
        let mut s = web();
        s.release_fly();
        until(&mut s, 2, |s| s.stage() == "苍蝇被网困住");
        match action {
            0 => s.clear_web(),
            1 => s.set_predation(false),
            2 => s.scatter(),
            3 => s.set_displays(&[(0., 0., 640., 720.), (640., 0., 1280., 720.)]),
            4 => s.scale = 1.5,
            _ => {
                let mut buf = frame(&s, 0);
                let (x, y) = s.paint(0, &mut buf);
                let half = s.size(0) / 2;
                s.tick(
                    1. / 60.,
                    1280.,
                    720.,
                    1.,
                    Some(((x + half) as f32, (y + half) as f32)),
                );
            }
        }
        tick(&mut s);
        assert_ne!(s.stage(), "苍蝇被网困住");
        let pos = |s: &Scene| s.paint(1, &mut frame(s, 1));
        let old = pos(&s);
        for _ in 0..24 {
            tick(&mut s);
        }
        assert_ne!(pos(&s), old, "frozen fly after action {action}");
        assert_eq!((s.count, s.population_of(Species::Fly)), (2, 1));
        assert_eq!(s.population_of(Species::Spider), 1);
    }
}

#[test]
fn a_brood_keeps_its_last_slot_and_survives_removing_an_earlier_fly() {
    let mut s = web();
    s.set_breeding(false);
    s.release_fly();
    until(&mut s, 3, |s| s.stage() == "蜘蛛正在进食");
    s.add_one(Species::Ant);
    s.add_one(Species::Ant);
    s.pair_now();
    until(&mut s, 5, |s| s.population_of(Species::Fly) == 0);
    until(&mut s, 8, |s| s.stage() == "正在孵化");
    s.set_limit(4);
    assert!(!s.can_add());
    s.add_one(Species::Fly);
    until(&mut s, 6, |s| s.population_of(Species::Ant) == 3);
    assert_eq!((s.count, s.layers()), (4, 4));
}

#[test]
fn actual_mixed_colonies_have_broods_and_meals_without_tray_commands() {
    let mut with_meals = 0;
    let mut all_bred = 0;
    for seed in 0..12 {
        let mut s = Scene::new(seed);
        s.select(None);
        s.set_displays(&[(0., 0., 2560., 1440.), (2560., 0., 4480., 1200.)]);
        let mut ate = false;
        let mut peak = [0; 4];
        let mut prev = 0;
        for _ in 0..30 * 180 {
            s.tick(1. / 30., 4480., 1440., 1.25, None);
            let flies = s.population_of(Species::Fly);
            for (high, kind) in peak.iter_mut().zip(Species::ALL) {
                *high = (*high).max(s.population_of(kind));
            }
            ate |= flies < prev;
            prev = flies;
            assert!(s.count <= s.limit);
            assert!(s.population_of(Species::Ant) >= 2);
            assert!(s.population_of(Species::Spider) >= 2);
        }
        assert!(peak[Species::Fly as usize] > 2, "no fly brood for {seed}");
        all_bred += usize::from(peak.iter().all(|n| *n > 2));
        with_meals += usize::from(ate);
    }
    assert!(with_meals >= 9, "only {with_meals} colonies had a meal");
    assert!(
        all_bred >= 9,
        "only {all_bred} colonies raised all four species"
    );
}

#[test]
fn releases_work_at_different_frame_rates_and_sizes() {
    for seed in 0..24 {
        let mut s = Scene::new(seed);
        s.select(Some(Species::Spider));
        s.set_count(1);
        s.weave_now();
        let fps = [10, 30, 60, 120][seed as usize % 4];
        let scale = [0.7, 1.25, 2., 4.][seed as usize / 4 % 4];
        let frame = |s: &mut Scene| s.tick(1. / fps as f32, 2560., 1440., scale, None);
        for _ in 0..fps * 36 {
            frame(&mut s);
            if s.can_release_fly() {
                break;
            }
        }
        assert!(s.can_release_fly(), "no web for {seed}");
        s.release_fly();
        assert_eq!(s.count, 2);
        for _ in 0..fps * 8 {
            frame(&mut s);
        }
        assert_eq!(s.count, 1, "seed {seed}, {} at {fps}fps", s.stage());
    }
}
