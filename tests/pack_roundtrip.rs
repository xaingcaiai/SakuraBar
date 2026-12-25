use sakurabar::{
    asset,
    config::Config,
    pack::{Pack, FILES},
};
use std::{fs, time::SystemTime};
#[test]
fn local_art_and_persistence() {
    let root = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "sakurabar-tests-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let target = root.join("characters/plum");
    for key in FILES {
        let dest = target.join(key);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        let source = asset(&format!("characters/original/{key}"));
        if key == "manifest.json" {
            let mut j: serde_json::Value = serde_json::from_slice(source).unwrap();
            j["id"] = "plum".into();
            fs::write(dest, serde_json::to_vec(&j).unwrap()).unwrap();
        } else {
            fs::write(dest, source).unwrap();
        }
    }
    let p = Pack::load(&root, "plum").unwrap();
    assert_eq!(p.meta.id, "plum");
    assert_eq!(p.inactive.dims(), [720, 384]);
    let mut cfg = Config::default();
    cfg.skin = "plum".into();
    cfg.positions.insert("screen2".into(), 0.332);
    cfg.save(&root).unwrap();
    cfg.scale = 126;
    cfg.save(&root).unwrap();
    let c = Config::load(&root);
    assert_eq!(c.scale, 126);
    assert_eq!(c.skin, "plum");
    assert_eq!(c.positions["screen2"], 0.332);
    fs::write(root.join("config.json"), "{").unwrap();
    assert_eq!(Config::load(&root).skin, "plum");
    assert!(root.join("config.invalid.json").exists());
    fs::write(target.join("active.png"), b"invalid bytes").unwrap();
    assert!(Pack::load(&root, "plum").is_none());
    // Load a third-party quill pack from disk without matching a built-in ID.
    let mut meta: serde_json::Value =
        serde_json::from_slice(asset("characters/silver_detective/manifest.json")).unwrap();
    meta["id"] = "plum".into();
    meta["counter"]["name"] = "流羽".into();
    let manifest = target.join("manifest.json");
    fs::write(&manifest, serde_json::to_vec(&meta).unwrap()).unwrap();
    fs::write(
        target.join("active.png"),
        asset("characters/silver_detective/active.png"),
    )
    .unwrap();
    assert!(Pack::load(&root, "plum").is_none());
    fs::create_dir(target.join("counter")).unwrap();
    for k in ["dim", "lit"] {
        fs::write(
            target.join(format!("counter/{k}.png")),
            asset(&format!("characters/silver_detective/counter/{k}.png")),
        )
        .unwrap();
    }
    let local = Pack::load(&root, "plum").unwrap();
    assert_eq!(local.meta.counter.name, "流羽");
    assert_eq!(local.meta.counter.motion, "quill");
    let silver = Pack::load(&root, "silver_detective").unwrap();
    assert_eq!(local.lit.pixels(), silver.lit.pixels());
    for (field, bad) in [
        ("motion", serde_json::json!("unknown")),
        ("count", serde_json::json!(7)),
        ("icons", serde_json::json!("../local")),
        ("size", serde_json::json!(2000)),
    ] {
        let mut copy = meta.clone();
        copy["counter"][field] = bad;
        fs::write(&manifest, serde_json::to_vec(&copy).unwrap()).unwrap();
        assert!(Pack::load(&root, "plum").is_none());
    }
    for k in ["dim", "lit"] {
        fs::remove_file(target.join(format!("counter/{k}.png"))).unwrap();
    }
    fs::remove_dir(target.join("counter")).unwrap();
    for name in FILES {
        fs::remove_file(target.join(name)).unwrap()
    }
    for name in ["config.json", "backup.json", "config.invalid.json"] {
        fs::remove_file(root.join(name)).unwrap()
    }
    for dir in [
        "characters/plum/animations",
        "characters/plum/effects",
        "characters/plum",
        "characters",
        "",
    ] {
        fs::remove_dir(root.join(dir)).unwrap()
    }
}
