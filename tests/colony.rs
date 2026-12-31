use deskroach::{Scene, Species};
fn walk(s: &mut Scene, seconds: f32) {
    for _ in 0..(seconds * 60.0).round() as usize {
        s.tick(1. / 60., 1280., 720., 1.0, None);
    }
}

fn verify_art(s: &Scene) {
    for i in 0..s.layers() {
        let stride = s.size(i) as usize;
        let mut buf = vec![0; stride * stride];
        s.paint(i, &mut buf);
        assert!(buf.iter().any(|v| *v != 0));
        for (j, px) in buf.into_iter().enumerate() {
            if j < stride || j % stride == 0 || (j + 1) % stride == 0 || j >= stride * (stride - 1)
            {
                assert_eq!(px, 0, "clipped {}", s.species_name());
            }
            assert!((0..3).all(|k| (px >> (8 * k)) & 255 <= px >> 24));
        }
    }
}
#[test]
fn tiny_silhouettes_keep_their_edges_and_transparency_at_every_zoom() {
    let mut s = Scene::new(156);
    s.select(None);
    s.set_breeding(false);
    for zoom in [0.7, 1., 1.5] {
        s.scale = zoom;
        for dpi in [1., 1.25, 1.5, 2.] {
            for _ in 0..6 {
                s.tick(1. / 60., 2560., 1440., dpi, None);
                verify_art(&s);
            }
        }
    }
}

#[test]
fn all_species_can_hatch_and_their_offspring_match() {
    for species in Species::ALL {
        let mut s = Scene::new(900);
        s.select(Some(species));
        s.set_breeding(false);
        s.set_count(2);
        s.pair_now();
        walk(&mut s, 4.6);
        assert_eq!(s.stage(), "正在孵化", "{species:?}");
        verify_art(&s);
        walk(&mut s, 6.8);
        assert_eq!(s.adults(), 2);
        assert_eq!(s.population_of(species), 5);
        verify_art(&s);
        walk(&mut s, 36.0);
        assert_eq!(s.adults(), 5);
        verify_art(&s);
    }
}
#[test]
fn switching_resets_the_population_and_removes_old_broods() {
    let mut s = Scene::new(3822);
    s.select(None);
    walk(&mut s, 0.4);
    for k in Species::ALL {
        assert_eq!(s.population_of(k), 2);
    }
    verify_art(&s);
    walk(&mut s, 4.9);
    s.select(Some(Species::Fly));
    walk(&mut s, 0.2);
    assert_eq!(
        (s.count, s.layers(), s.population_of(Species::Fly)),
        (3, 3, 3)
    );
    assert!(!s.can_expire());
}

#[test]
fn adding_another_species_preserves_survivors_and_does_not_cross_breed() {
    let mut s = Scene::new(7713);
    s.set_count(1);
    walk(&mut s, 0.2);
    s.add_one(Species::Spider);
    assert!(!s.can_pair());
    walk(&mut s, 12.0);
    assert_eq!(s.count, 2);
    s.add_one(Species::Spider);
    assert!(s.can_pair());
    s.pair_now();
    walk(&mut s, 12.0);
    assert_eq!(s.population_of(Species::Spider), 5);
    assert_eq!(s.population_of(Species::Roach), 1);
    s.set_limit(6);
    s.add_one(Species::Ant);
    assert_eq!(s.count, 6);
}
#[test]
fn lone_roach_dies_then_fades_and_never_respawns() {
    let mut s = Scene::new(51);
    s.set_count(1);
    walk(&mut s, 95.);
    assert_eq!(s.count, 0);
    walk(&mut s, 20.);
    assert_eq!(s.layers(), 0);
    s.set_count(3);
    walk(&mut s, 0.3);
    assert_eq!(s.layers(), 3);
}
#[test]
fn carcass_is_static_during_pause_and_can_be_cleared() {
    let mut s = Scene::new(41);
    s.set_breeding(false);
    s.scavenging = false;
    walk(&mut s, 0.1);
    s.expire_one();
    walk(&mut s, 0.35);
    verify_art(&s);
    assert_eq!((s.count, s.remains_count()), (2, 1));
    s.paused = true;
    walk(&mut s, 20.);
    assert_eq!(s.remains_count(), 1);
    s.paused = false;
    walk(&mut s, 12.);
    assert_eq!(s.remains_count(), 1);
    s.clear_remains();
    assert_eq!(s.layers(), 2);
    s.expire_one();
    walk(&mut s, 16.2);
    assert_eq!((s.count, s.remains_count()), (1, 0));
}
#[test]
fn scavengers_finish_meals_before_the_expiry_timer() {
    let mut s = Scene::new(50);
    s.set_count(8);
    s.set_breeding(false);
    walk(&mut s, 0.3);
    s.expire_one();
    walk(&mut s, 2.5);
    assert_eq!(s.remains_count(), 1);
    assert_eq!(s.stage(), "同类取食");
    walk(&mut s, 8.);
    assert_eq!((s.remains_count(), s.count), (0, 7));
}
#[test]
fn mixed_population_survives_long_running_simulation() {
    let mut s = Scene::new(42);
    s.select(None);
    let mut observed = false;
    for second in 0..360 {
        walk(&mut s, 1.);
        assert!(s.count <= 24);
        assert_eq!(
            s.count,
            Species::ALL.iter().map(|k| s.population_of(*k)).sum()
        );
        if s.remains_count() > 0 {
            observed = true;
        }
        if second % 80 == 0 {
            verify_art(&s);
        }
    }
    assert!(observed);
}
