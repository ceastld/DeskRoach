use deskroach::{Scene, Species};

fn single() -> Scene {
    let mut scene = Scene::new(28);
    scene.select(Some(Species::Spider));
    scene.set_count(1);
    scene
}

fn advance(s: &mut Scene, seconds: f32) {
    for _ in 0..(seconds * 60.).round() as usize {
        s.tick(1. / 60., 1280., 720., 1., None);
    }
}

fn silk(s: &Scene) -> ((i32, i32), Vec<u32>) {
    let (side, _) = s.web_layer().expect("expected a visible web");
    let mut pixels = vec![u32::MAX; (side * side) as usize];
    let position = s.paint_web(&mut pixels);
    assert!(pixels.contains(&0));
    assert!(pixels
        .iter()
        .all(|p| (0..3).all(|i| ((p >> (8 * i)) & 255) <= p >> 24)));
    (position, pixels)
}

#[test]
fn the_web_grows_behind_one_spider_then_settles_and_fades() {
    let mut s = single();
    assert!(s.auto_web() && s.can_weave());
    advance(&mut s, 2.);
    assert!(s.web_layer().is_none());
    advance(&mut s, 6.);
    assert!(s.weaving());
    let (corner, early) = silk(&s);
    assert!(corner == (0, 0) || corner == (1280 - 184, 0));
    s.paused = true;
    let before = s.web_layer();
    advance(&mut s, 4.);
    assert_eq!(s.web_layer(), before);
    assert_eq!(silk(&s).1, early);
    s.paused = false;
    advance(&mut s, 20.);
    let (anchor, full) = silk(&s);
    assert_eq!(anchor, corner);
    assert_eq!((s.count, s.layers()), (1, 1));
    assert!(!s.weaving());
    let threads = |buf: &[u32]| buf.iter().filter(|px| **px != 0).count();
    assert!(threads(&full) > 2 * threads(&early));
    let still = s.web_layer();
    advance(&mut s, 6.);
    assert_eq!(s.web_layer(), still);
    assert_eq!(silk(&s).1, full);
    advance(&mut s, 50.);
    assert!(s.web_layer().is_none());
}

#[test]
fn a_pointer_sweep_plucks_the_hub_then_stops_repainting() {
    let mut s = single();
    s.weave_now();
    advance(&mut s, 30.);
    let ((x, y), still) = silk(&s);
    let at = |t: f32| (if x == 0 { t } else { 1280. - t }, y as f32 + 50.);
    for t in [13., 48.] {
        s.tick(1. / 60., 1280., 720., 1., Some(at(t)));
    }
    assert_ne!(silk(&s).1, still);
    advance(&mut s, 1.);
    assert_eq!(silk(&s).1, still);
    let idle = s.web_layer();
    advance(&mut s, 1.);
    assert_eq!(s.web_layer(), idle);
}

#[test]
fn manual_controls_respect_pairing_clear_scatter_and_display_changes() {
    let mut s = single();
    s.set_auto_web(false);
    s.set_breeding(false);
    advance(&mut s, 10.);
    assert!(!s.weaving() && s.web_layer().is_none());
    s.weave_now();
    advance(&mut s, 6.);
    assert!(s.weaving() && s.web_layer().is_some());
    s.add_one(Species::Spider);
    s.pair_now();
    advance(&mut s, 0.5);
    assert!(!s.weaving());
    advance(&mut s, 13.);
    assert_eq!(s.population_of(Species::Spider), 5);
    assert!(s.web_layer().is_none());
    s.weave_now();
    advance(&mut s, 6.);
    assert!(s.web_layer().is_some());
    s.scatter();
    advance(&mut s, 4.);
    assert!(s.web_layer().is_none());
    s.weave_now();
    advance(&mut s, 6.);
    assert!(s.web_layer().is_some());
    s.clear_web();
    assert!(!s.weaving() && s.web_layer().is_none());
    s.weave_now();
    advance(&mut s, 6.);
    s.set_displays(&[(0., 0., 640., 720.), (640., 0., 1280., 720.)]);
    assert!(s.web_layer().is_none());
    s.weave_now();
    advance(&mut s, 10.);
    let ((x, y), _) = silk(&s);
    assert!(x == 0 || x == 1280 - 184);
    assert_eq!(y, 0);
    s.select(Some(Species::Fly));
    assert!(!s.weaving() && !s.can_weave() && s.web_layer().is_none());
}

#[test]
fn removing_a_roach_does_not_reassign_the_web_in_a_mixed_colony() {
    let mut s = Scene::new(4);
    s.select(None);
    s.set_breeding(false);
    s.weave_now();
    advance(&mut s, 6.);
    let (anchor, early) = silk(&s);
    s.expire_one();
    advance(&mut s, 2.);
    assert_eq!(s.count, 7);
    assert!(s.weaving());
    let (same, later) = silk(&s);
    assert_eq!(anchor, same);
    assert_ne!(early, later);
}
