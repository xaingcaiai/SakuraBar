use crate::renderer::Texture;
use serde::Deserialize;
use std::{fs, path::Path};
#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Counter {
    pub name: String,
    pub unit: String,
    pub count: u8,
    pub icons: String,
    pub motion: String,
    pub glow: f32,
    pub size: f32,
    pub dim_size: f32,
    pub accent: [u8; 3],
    pub spark: [u8; 3],
    pub layout: Option<[f32; 3]>,
    pub highlight: Option<[f32; 2]>,
}
impl Default for Counter {
    fn default() -> Self {
        Self {
            name: "樱花".into(),
            unit: "朵".into(),
            count: 6,
            icons: "sakura".into(),
            motion: "bloom".into(),
            glow: 1.,
            size: 32.,
            dim_size: 27.,
            accent: [255, 126, 167],
            spark: [255, 224, 96],
            layout: None,
            highlight: None,
        }
    }
}
#[derive(Deserialize, Clone)]
pub struct Manifest {
    #[serde(default)]
    pub counter: Counter,
    pub id: String,
    pub name: String,
    pub size: [u32; 2],
    pub hands: [[f32; 2]; 2],
    #[serde(default)]
    pub flowers: [f32; 3],
    pub color: [u8; 3],
    pub offset: [f32; 2],
}
#[derive(Deserialize, Clone)]
pub struct Timing {
    pub rise: f32,
    pub fall: f32,
    pub light: f32,
    pub dim: f32,
    pub stagger: f32,
    pub easing: String,
    pub exit_easing: String,
}
pub struct Pack {
    pub meta: Manifest,
    pub time: Timing,
    pub active: Texture,
    pub inactive: Texture,
    pub friend: Texture,
    pub lit: Texture,
    pub dim: Texture,
}
pub fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 48
        && s.bytes()
            .all(|v| v.is_ascii_alphanumeric() || v == b'_' || v == b'-')
}
pub const FILES: [&str; 6] = [
    "manifest.json",
    "animations/timing.json",
    "active.png",
    "inactive.png",
    "effects/friend.png",
    "preview.png",
];
impl Pack {
    pub fn load(home: &Path, id: &str) -> Option<Self> {
        if !valid_id(id) {
            return None;
        }
        let builtin = matches!(id, "original" | "silver_detective");
        let root = home.join("characters").join(id);
        let read = |name: &str| -> Option<Vec<u8>> {
            if builtin {
                return Some(crate::asset(&format!("characters/{id}/{name}")).to_vec());
            }
            let p = root.join(name);
            let m = p.symlink_metadata().ok()?;
            if !m.is_file()
                || m.len()
                    > if name.ends_with(".json") {
                        16384
                    } else {
                        4_194_304
                    }
                || !p
                    .canonicalize()
                    .ok()?
                    .starts_with(root.canonicalize().ok()?)
            {
                return None;
            }
            fs::read(p).ok()
        };
        let mut meta: Manifest = serde_json::from_slice(&read(FILES[0])?).ok()?;
        let time: Timing = serde_json::from_slice(&read(FILES[1])?).ok()?;
        let c = &meta.counter;
        if c.count != 6
            || c.name.is_empty()
            || c.name.chars().count() > 8
            || c.unit.chars().count() != 1
            || !(0.0..=2.).contains(&c.glow)
            || ![c.size, c.dim_size]
                .iter()
                .all(|v| (12.0..=40.0).contains(v))
            || !matches!(c.motion.as_str(), "bloom" | "quill")
            || !matches!(c.icons.as_str(), "sakura" | "local")
        {
            return None;
        }
        if let Some(layout) = c.layout {
            meta.flowers = layout
        }
        let glyph = |name: &str| -> Option<Texture> {
            if c.icons == "local" {
                Texture::decode(&read(&format!("counter/{name}.png"))?)
            } else {
                Texture::decode(crate::asset(&format!("flowers/{name}.png")))
            }
        };
        let (lit, dim) = (glyph("lit")?, glyph("dim")?);
        if meta.id != id
            || meta.name.chars().count() > 30
            || meta.size != [720, 384]
            || !(90.0..=128.).contains(&meta.hands[0][1])
            || meta.offset.iter().any(|v| v.abs() > 10.)
            || !(211.0..=250.).contains(&meta.flowers[0])
            || !(60.0..=112.).contains(&meta.flowers[1])
            || !(25.0..=32.).contains(&meta.flowers[2])
            || [time.light, time.dim, time.rise, time.fall]
                .iter()
                .any(|t| !(50.0..=2000.).contains(t))
            || !(0.0..=200.).contains(&time.stagger)
        {
            return None;
        }
        let active = Texture::decode(&read(FILES[2])?)?;
        let inactive = Texture::decode(&read(FILES[3])?)?;
        if active.dims() != meta.size || inactive.dims() != meta.size {
            return None;
        }
        Some(Self {
            lit,
            dim,
            meta,
            time,
            active,
            inactive,
            friend: Texture::decode(&read(FILES[4])?)?,
        })
    }
}
