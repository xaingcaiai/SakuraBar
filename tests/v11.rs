use sakurabar::{
    animation::Scene,
    asset,
    config::Config,
    pack::{Manifest, Pack},
    renderer::Renderer,
};
use std::path::Path;
#[test]
fn old_manifest_and_config() {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(asset("characters/original/manifest.json")).unwrap();
    manifest.as_object_mut().unwrap().remove("counter");
    let old: Manifest = serde_json::from_value(manifest).unwrap();
    assert_eq!(old.counter.unit, "朵");
    assert_eq!(old.counter.icons, "sakura");
    let mut settings:Config=serde_json::from_str(r#"{"schema":1,"skin":"plum","scale":123,"pass":true,"positions":{"DISPLAY2":0.72},"unknown":true}"#).unwrap();
    settings.clamp_all();
    assert_eq!(settings.schema, 2);
    assert_eq!(settings.positions["DISPLAY2"], 0.72);
    assert_eq!(settings.skin, "plum");
    assert!(
        settings.pass
            && settings.future["unknown"] == true
            && !settings.classic
            && !settings.light_fx
    );
}
#[test]
fn pack_counter_types_and_hidden() {
    for (id, name, unit) in [
        ("original", "樱花", "朵"),
        ("silver_detective", "羽毛", "枚"),
    ] {
        let p = Pack::load(Path::new("."), id).unwrap();
        let c = &p.meta.counter;
        assert_eq!((&c.name[..], &c.unit[..]), (name, unit));
        assert_eq!(c.count, 6);
        assert_ne!(p.dim.pixels(), p.lit.pixels());
        let mut s = Scene::default();
        let mut r = Renderer::new(&p, 1.);
        s.target(5, true, &p.time);
        s.tick(1000., &p.time);
        r.render(&p, &s, false, true);
        let partial = r.canvas.pixels.clone();
        s.target(6, true, &p.time);
        s.tick(92., &p.time);
        r.render(&p, &s, false, true);
        assert_ne!(r.canvas.pixels, partial);
        assert!(s.hero.value > 0. && s.hero.value < 1.);
        s.tick(800., &p.time);
        r.render(&p, &s, false, true);
        assert!(s.petals.iter().all(|q| q.value == 1.));
        s.target(5, true, &p.time);
        s.tick(200., &p.time);
        assert!(s.petals[..5].iter().all(|q| q.value == 1.));
        assert_eq!(s.petals[5].value, 0.);
        s.tick(800., &p.time);
        r.render(&p, &s, false, true);
        assert_eq!(r.canvas.pixels, partial);
        s.target(6, false, &p.time);
        s.tick(900., &p.time);
        assert_eq!(s.actual, 6);
        assert_eq!(s.shown, 0);
        s.target(s.actual, true, &p.time);
        s.tick(1000., &p.time);
        assert_eq!(s.hero.value, 1.);
    }
}
#[test]
fn registered_silhouette() {
    let p = Pack::load(Path::new("."), "silver_detective").unwrap();
    let mut above = 0;
    let mut match_count = 0;
    for (a, b) in p.active.pixels().iter().zip(p.inactive.pixels()) {
        if a[3] > 165 {
            above += 1;
            if b[3] > 40 {
                match_count += 1
            }
        }
    }
    assert!(match_count as f64 / above as f64 > 0.98);
    // On the B-pose drawing the previous lower face probe is on the smile.
    let smile = (113 * 720 + 128) * 3;
    let pixel = p.inactive.pixels()[smile];
    assert!(pixel[3] > 180 && pixel[0] < 90 && pixel[1] < 90 && pixel[2] < 90);
    // Check the exposed skin on both cheeks, the bridge and below the mouth.
    for (x, y) in [(122, 107), (134, 102), (117, 108), (135, 108), (126, 118)] {
        let i = y * 3 * 720 + x * 3;
        assert!(p.active.pixels()[i][3] > 240);
        assert!((30..130).contains(&p.inactive.pixels()[i][3]));
    }
}
