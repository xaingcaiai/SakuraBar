use super::*;
use windows_sys::Win32::System::Registry::*;
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const KEY: *const u16 = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
pub unsafe fn startup() -> bool {
    RegGetValueW(
        HKEY_CURRENT_USER,
        KEY,
        w!("SakuraBar"),
        RRF_RT_REG_SZ,
        null_mut(),
        null_mut(),
        null_mut(),
    ) == 0
}
pub unsafe fn autorun(enable: bool) {
    let mut key = null_mut();
    if RegCreateKeyExW(
        HKEY_CURRENT_USER,
        KEY,
        0,
        null(),
        0,
        KEY_SET_VALUE,
        null(),
        &mut key,
        null_mut(),
    ) != 0
    {
        return;
    }
    if enable {
        let value = wide(&format!(
            "\"{}\"",
            std::env::current_exe().unwrap().display()
        ));
        RegSetValueExW(
            key,
            w!("SakuraBar"),
            0,
            REG_SZ,
            value.as_ptr().cast(),
            (value.len() * 2) as u32,
        );
    } else {
        RegDeleteValueW(key, w!("SakuraBar"));
    }
    RegCloseKey(key);
}
pub unsafe fn tray(h: HWND, op: u32, icon: HICON) -> bool {
    let mut d: NOTIFYICONDATAW = zeroed();
    d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
    d.hWnd = h;
    d.uID = 1;
    d.uFlags = NIF_TIP | NIF_ICON | NIF_MESSAGE;
    d.uCallbackMessage = TRAY;
    d.hIcon = icon;
    let tip = wide("SakuraBar  ·  樱花任务栏");
    d.szTip[..tip.len()].copy_from_slice(&tip);
    Shell_NotifyIconW(op, &d) != 0
}
pub unsafe fn icon() -> HICON {
    let bytes = sakurabar::asset("flowers/lit.png");
    CreateIconFromResourceEx(bytes.as_ptr(), bytes.len() as u32, 1, 0x30000, 32, 32, 0)
}
unsafe fn item(m: HMENU, id: usize, s: &str, yes: bool) {
    AppendMenuW(
        m,
        if yes { MF_CHECKED } else { MF_STRING },
        id,
        wide(s).as_ptr(),
    );
}
unsafe fn sep(m: HMENU) {
    AppendMenuW(m, MF_SEPARATOR, 0, null());
}
unsafe fn sub(m: HMENU, s: &str) -> HMENU {
    let p = CreatePopupMenu();
    AppendMenuW(m, MF_POPUP, p as usize, wide(s).as_ptr());
    p
}
pub unsafe fn popup(
    h: HWND,
    c: &Config,
    hidden: bool,
    screens: &[shell::Display],
    n: usize,
    counter: &sakurabar::pack::Counter,
) -> usize {
    let m = CreatePopupMenu();
    item(
        m,
        1,
        &format!(
            "{}设置…     ·     {} {}",
            counter.name,
            n.min(6),
            counter.unit
        ),
        false,
    );
    SetMenuDefaultItem(m, 1, 0);
    sep(m);
    let p = sub(m, "角色模型");
    item(p, 10, "樱桃猫", c.skin == "original");
    item(p, 11, "银羽侦探", c.skin == "silver_detective");
    item(p, 1, "导入与管理…", false);
    item(m, 2, "外观与尺寸…", false);
    item(m, 3, "动画与特效…", false);
    let p = sub(m, &format!("{}计数", counter.name));
    for (i, title) in [
        "运行应用（合并）",
        "独立窗口",
        "任务栏图标（近似）",
        "手动模拟",
    ]
    .iter()
    .enumerate()
    {
        item(p, 20 + i, title, c.mode == i as u8)
    }
    sep(p);
    for i in 0..=6 {
        item(
            p,
            30 + i,
            &format!("模拟  {i} {}", counter.unit),
            c.mode == 3 && c.manual == i as u8,
        )
    }
    item(m, 40, "跟随任务栏", c.follow);
    let p = sub(m, "收起时");
    for (i, s) in ["保留暗色角色", "只露脑袋", "完全隐藏", "保持展开位置"]
        .iter()
        .enumerate()
    {
        item(p, 41 + i, s, c.hide == i as u8)
    }
    let p = sub(m, "显示器");
    for (i, s) in screens.iter().enumerate() {
        item(
            p,
            200 + i,
            &s.name,
            s.name == c.screen || c.screen.is_empty() && i == 0,
        )
    }
    let p = sub(m, "调整大小");
    for n in [50, 75, 100, 125, 150, 175, 200, 225, 250] {
        item(p, 300 + n, &format!("{n}%"), c.scale == n as u16)
    }
    sep(m);
    item(m, 50, "锁定位置", c.locked);
    item(m, 51, "完全鼠标穿透", c.pass);
    item(m, 52, "开机自启动", startup());
    item(m, 53, "节能模式", c.eco);
    item(
        m,
        54,
        if hidden {
            "恢复显示"
        } else {
            "暂时隐藏"
        },
        hidden,
    );
    item(m, 55, "恢复默认位置", false);
    sep(m);
    item(m, 56, "检查更新", false);
    item(m, 8, "关于 SakuraBar", false);
    item(m, 99, "退出 SakuraBar", false);
    let mut pt = zeroed();
    GetCursorPos(&mut pt);
    SetForegroundWindow(h);
    let id = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
        pt.x,
        pt.y,
        0,
        h,
        null(),
    ) as usize;
    PostMessageW(h, WM_NULL, 0, 0);
    DestroyMenu(m);
    id
}
pub fn panel(dir: &std::path::Path, h: HWND, page: usize, auto: bool) {
    let cache = dir.join("ui-1.1.1");
    let target = cache.join("SakuraBar.Panel.exe");
    for (key, bytes) in sakurabar::DATA {
        if key.ends_with("active.png")
            || key.ends_with("manifest.json")
            || key.contains("/counter/")
            || key.starts_with("flowers/")
        {
            let p = cache.join(key);
            let _ = fs::create_dir_all(p.parent().unwrap());
            let _ = fs::write(p, bytes);
        }
    }
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/Panel.exe"));
    if fs::read(&target).ok().as_deref() != Some(&bytes[..]) && fs::write(&target, bytes).is_err() {
        return;
    }
    let _ = std::process::Command::new(target)
        .current_dir(&cache)
        .arg(dir)
        .arg((h as usize).to_string())
        .arg(page.to_string())
        .arg(auto.to_string())
        .spawn();
}
