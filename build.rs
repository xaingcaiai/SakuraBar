use std::{env, fs, path::Path};
fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=settings");
    let out = env::var("OUT_DIR").unwrap();
    let mut code = String::from("pub static DATA: &[(&str,&[u8])] = &[\n");
    fn walk(dir: &Path, code: &mut String) {
        for f in fs::read_dir(dir).unwrap().flatten() {
            let p = f.path();
            if p.ends_with("source") || p.ends_with("icons") {
                continue;
            }
            if p.is_dir() {
                walk(&p, code)
            } else {
                let rel = p
                    .strip_prefix("assets")
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/");
                code.push_str(&format!(
                    "({:?}, include_bytes!({:?})),\n",
                    rel,
                    p.canonicalize().unwrap()
                ));
            }
        }
    }
    walk(Path::new("assets"), &mut code);
    code.push_str("];");
    fs::write(format!("{out}/data.rs"), code).unwrap();
    #[cfg(windows)]
    {
        let fx = format!(
            r"{}\Microsoft.NET\Framework64\v4.0.30319",
            env::var("WINDIR").unwrap()
        );
        let dest = format!(r"{}\Panel.exe", out);
        if Path::new("settings/Panel.cs").exists() {
            assert!(std::process::Command::new(format!(r"{}\csc.exe",fx)).args(["/nologo","/target:winexe","/optimize+","/codepage:65001",&format!(r"/lib:{}\WPF",fx),"/r:WindowsBase.dll,PresentationCore.dll,PresentationFramework.dll,System.Xaml.dll,System.Web.Extensions.dll,System.Net.Http.dll,System.Windows.Forms.dll",&format!("/out:{}",dest),r"settings\Panel.cs"]).status().unwrap().success());
        } else {
            fs::write(dest, []).unwrap();
        }
    }
}
