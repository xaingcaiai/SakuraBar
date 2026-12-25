use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub schema: u32,
    pub classic: bool,
    pub light_fx: bool,
    pub skin: String,
    pub scale: u16,
    pub opacity: u8,
    pub speed: u16,
    pub idle: bool,
    pub effects: bool,
    pub eco: bool,
    pub full: bool,
    pub locked: bool,
    pub pass: bool,
    pub mode: u8,
    pub manual: u8,
    pub hide: u8,
    pub follow: bool,
    pub screen: String,
    pub positions: BTreeMap<String, f64>,
    #[serde(flatten)]
    pub future: BTreeMap<String, serde_json::Value>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            schema: 2,
            classic: false,
            light_fx: false,
            skin: "original".into(),
            scale: 100,
            opacity: 100,
            speed: 100,
            idle: true,
            effects: true,
            eco: false,
            full: true,
            locked: false,
            pass: false,
            mode: 0,
            manual: 5,
            hide: 0,
            follow: true,
            screen: String::new(),
            positions: BTreeMap::new(),
            future: BTreeMap::new(),
        }
    }
}
impl Config {
    pub fn clamp_all(&mut self) {
        self.scale = self.scale.clamp(50, 250);
        self.opacity = self.opacity.clamp(15, 100);
        self.speed = self.speed.clamp(25, 300);
        self.manual = self.manual.min(6);
        self.mode = self.mode.min(3);
        self.hide = self.hide.min(3);
        self.schema = self.schema.max(2)
    }
    pub fn load(dir: &Path) -> Self {
        let p = dir.join("config.json");
        if let Ok(data) = fs::read(&p) {
            if let Ok(mut s) = serde_json::from_slice::<Self>(&data) {
                s.clamp_all();
                return s;
            }
            let _ = fs::copy(p, dir.join("config.invalid.json"));
        }
        fs::read(dir.join("backup.json"))
            .ok()
            .and_then(|x| serde_json::from_slice(&x).ok())
            .map(|mut s: Self| {
                s.clamp_all();
                s
            })
            .unwrap_or_default()
    }
    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let p = dir.join("config.json");
        let t = dir.join("settings.tmp");
        fs::write(&t, serde_json::to_vec_pretty(self)?)?;
        if p.exists() {
            let _ = fs::copy(&p, dir.join("backup.json"));
        }
        fs::rename(t, p)
    }
}
