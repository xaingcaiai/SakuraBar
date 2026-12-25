use sakurabar::{
    anchor, animation::Scene, config::Config, pack::Pack, position, renderer::Renderer,
};
use std::{
    cell::RefCell,
    fs,
    mem::{size_of, zeroed},
    path::PathBuf,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        Media::{timeBeginPeriod, timeEndPeriod},
        System::{LibraryLoader::GetModuleHandleW, Threading::*},
        UI::{
            Accessibility::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
            WindowsAndMessaging::*,
        },
    },
};
mod menu;
mod shell;
mod surface;
mod vector;
mod wheel;
const TRAY: u32 = WM_APP + 8;
const CONTROL: u32 = WM_APP + 9;
#[derive(Default)]
struct Events {
    cmd: Vec<(usize, isize)>,
    dirty: bool,
    refresh: bool,
    track: bool,
    down: bool,
    up: bool,
    menu: bool,
    radial: bool,
    quit: bool,
    taskbar: u32,
}
thread_local! {static EVENTS:RefCell<Events>=RefCell::default();}
unsafe extern "system" fn hook(
    _: HWINEVENTHOOK,
    event: u32,
    h: HWND,
    id: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if id != 0 || h.is_null() {
        return;
    }
    if event == EVENT_OBJECT_LOCATIONCHANGE {
        if shell::bar(h) {
            EVENTS.with_borrow_mut(|e| e.track = true)
        }
    } else {
        EVENTS.with_borrow_mut(|e| {
            e.dirty = true;
            if shell::bar(h) {
                e.refresh = true
            }
        })
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_MOUSEACTIVATE {
        return MA_NOACTIVATE as _;
    }
    if msg == WM_QUERYENDSESSION {
        return 1;
    }
    let handled = EVENTS.with_borrow_mut(|e| {
        match msg {
            WM_CLOSE | WM_ENDSESSION => e.quit = true,
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE | WM_POWERBROADCAST => {
                e.refresh = true
            }
            WM_LBUTTONDOWN => e.down = true,
            WM_LBUTTONUP | WM_CAPTURECHANGED => e.up = true,
            WM_RBUTTONUP => e.radial = true,
            TRAY => match lp as u32 {
                WM_RBUTTONUP => e.menu = true,
                WM_LBUTTONUP => e.cmd.push((1, 0)),
                _ => {}
            },
            CONTROL => e.cmd.push((wp, lp)),
            _ if msg == e.taskbar && msg != 0 => e.refresh = true,
            _ => return false,
        }
        true
    });
    if handled {
        0
    } else {
        DefWindowProcW(h, msg, wp, lp)
    }
}
fn data_home() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("SakuraBar")
}
unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let desktop_test = std::env::args()
        .nth(1)
        .is_some_and(|s| s == "--desktop-test");
    let isolated = desktop_test && std::env::args().nth(2).is_some_and(|v| v == "--cycle");
    let diag = desktop_test || std::env::args().nth(1).is_some_and(|s| s == "--diagnose");
    let mutex = CreateMutexW(
        null(),
        0,
        if diag {
            w!("Local\\SakuraBar.Test")
        } else {
            w!("Local\\SakuraBar.Overlay")
        },
    );
    if mutex.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
        return;
    }
    let home = if diag {
        std::env::current_dir().unwrap().join("diagnostics")
    } else {
        data_home()
    };
    let mut cfg = if diag {
        Config::default()
    } else {
        Config::load(&home)
    };
    let _ = fs::create_dir_all(home.join("characters"));
    let mut pack =
        Pack::load(&home, &cfg.skin).unwrap_or_else(|| Pack::load(&home, "original").unwrap());
    let mut wc: WNDCLASSW = zeroed();
    wc.lpfnWndProc = Some(proc);
    wc.hInstance = GetModuleHandleW(null());
    wc.lpszClassName = w!("SakuraBar.Overlay");
    wc.hCursor = LoadCursorW(null_mut(), IDC_HAND);
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let h = surface::create(WS_EX_TRANSPARENT);
    let hit = surface::create(0);
    if h.is_null() || hit.is_null() {
        return;
    }
    let taskbar = RegisterWindowMessageW(w!("TaskbarCreated"));
    EVENTS.with_borrow_mut(|e| e.taskbar = taskbar);
    let icon = menu::icon();
    let mut tray_ok = menu::tray(h, NIM_ADD, icon);
    let hooks = [
        (EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_DESTROY),
        (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    ]
    .map(|(a, b)| {
        SetWinEventHook(
            a,
            b,
            null_mut(),
            Some(hook),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    });
    let mut screens = shell::screens();
    if screens.is_empty() {
        return;
    }
    let mut scene = Scene::default();
    let mut render = Renderer::new(&pack, 0.5);
    let mut surf = surface::Surface::new(render.canvas.w, render.canvas.h);
    let start = Instant::now();
    let mut last = start;
    let mut sample = start;
    let mut rescan = start;
    let mut recount = start;
    let mut next_frame = start;
    let mut drag = None;
    let mut show = false;
    let mut tmp_hide = false;
    let mut fast_until = start;
    let mut last_pos = (i32::MIN, i32::MIN);
    let mut last_size = 0.;
    let mut prev_reveal = -1.;
    let mut expanded = true;
    let mut n = 0;
    let mut dirty = true;
    let mut redraw = true;
    let mut mask = true;
    let mut awake = false;
    let mut active_timer = false;
    let mut fullscreen = false;
    let mut preview: Option<(usize, Instant)> = None;
    let mut radial: Option<wheel::Wheel> = None;
    let mut frames = 0u64;
    let mut painted = true;
    let mut phase = usize::MAX;
    let mut hbar = 48;
    let mut visible_height = 48;
    let mut stat = String::new();
    let _ = cfg.save(&home);
    loop {
        let mut msg = zeroed();
        let mut direct = Vec::new();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            if let Some(w) = radial.as_mut() {
                if msg.hwnd == w.hwnd {
                    w.event(&msg, &cfg, &mut direct);
                    continue;
                }
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let mut e = EVENTS.with_borrow_mut(|ev| {
            std::mem::replace(
                ev,
                Events {
                    taskbar,
                    ..Default::default()
                },
            )
        });
        let now = Instant::now();
        let age = now.duration_since(start).as_secs_f32();
        if desktop_test && age > 180.0 {
            break;
        }
        if diag && !desktop_test {
            let p = if age < 1. {
                0
            } else if age < 11. {
                1
            } else if age < 21. {
                2
            } else if age < 31. {
                3
            } else {
                4
            };
            if p != phase {
                stat.push_str(&format!("t={age:.3} frames={frames} tray={tray_ok} layered={painted} icon={} hooks={} apps={} bar={} visible={} size={}x{} xy={:?} live_tray={}\n",!icon.is_null(),hooks.iter().filter(|v|!v.is_null()).count(),shell::count(false),hbar,visible_height,render.canvas.w,render.canvas.h,last_pos,!screens[0].tray.is_null()));
                let _ = fs::write(home.join("report.txt"), &stat);
                phase = p;
                cfg.idle = p >= 2;
                cfg.eco = p == 3;
                cfg.mode = 3;
                cfg.manual = if p == 1 { 3 } else { 6 };
                cfg.full = false;
                cfg.follow = p == 0;
                redraw = true;
                dirty = true;
                if p == 3 {
                    e.cmd.push((11, 0))
                }
                if p == 4 {
                    e.quit = true
                }
            }
        }
        if e.quit {
            break;
        }
        e.cmd.extend(direct);
        if e.radial {
            if cfg.classic {
                e.menu = true;
            } else if let Some(w) = radial.as_mut() {
                w.toggle()
            } else if show {
                let screen = screens
                    .iter()
                    .find(|s| s.name == cfg.screen)
                    .unwrap_or(&screens[0]);
                let center = last_pos.0 + (render.canvas.s * 121.) as i32;
                let top = last_pos
                    .1
                    .min(screen.rect.bottom - hbar - render.canvas.hand);
                radial = wheel::Wheel::new(&home, screen, center, top);
                if radial.is_none() {
                    e.menu = true
                }
            }
        }
        if e.menu {
            radial = None;
            let id = menu::popup(hit, &cfg, tmp_hide, &screens, n, &pack.meta.counter);
            e.cmd.push((id, 0))
        }
        if show && e.down && !cfg.locked && !cfg.pass {
            let mut pt = zeroed();
            GetCursorPos(&mut pt);
            SetCapture(hit);
            drag = Some(pt.x - last_pos.0)
        }
        if e.up {
            if drag.take().is_some() {
                ReleaseCapture();
                let _ = cfg.save(&home);
            }
        }
        let mut stop = false;
        for (cmd, val) in e.cmd {
            let flag = val != 0;
            match cmd {
                1..=8 => {
                    let _ = cfg.save(&home);
                    menu::panel(&home, h, cmd, menu::startup());
                    continue;
                }
                10 | 11 | 89 | 90 => {
                    let name = if cmd == 90 {
                        radial
                            .as_mut()
                            .and_then(|w| w.selection.take())
                            .unwrap_or_default()
                    } else if cmd == 89 {
                        fs::read_to_string(home.join("selected.txt")).unwrap_or_default()
                    } else if cmd == 10 {
                        "original".into()
                    } else {
                        "silver_detective".into()
                    };
                    if let Some(p) = Pack::load(&home, name.trim()) {
                        cfg.skin = name.trim().into();
                        pack = p;
                        last_size = 0.;
                        scene = Scene::default()
                    } else {
                        MessageBoxW(
                            null_mut(),
                            w!("请核对角色包尺寸、文件格式和动画参数。"),
                            w!("无法加载角色"),
                            MB_ICONWARNING,
                        );
                    }
                }
                20..=23 => cfg.mode = (cmd - 20) as u8,
                30..=36 => {
                    cfg.mode = 3;
                    cfg.manual = (cmd - 30) as u8
                }
                40 => cfg.follow = !cfg.follow,
                41..=44 => cfg.hide = (cmd - 41) as u8,
                50 => cfg.locked = !cfg.locked,
                51 => cfg.pass = !cfg.pass,
                52 if !diag => menu::autorun(!menu::startup()),
                53 => cfg.eco = !cfg.eco,
                54 => tmp_hide = !tmp_hide,
                55 => {
                    cfg.positions.remove(&cfg.screen);
                    if cfg.screen.is_empty() {
                        cfg.positions.remove(&screens[0].name);
                    }
                }
                56 => {
                    MessageBoxW(
                        null_mut(),
                        w!("当前版本 1.1.0。尚未配置发布地址，未发起网络请求。"),
                        w!("检查更新"),
                        MB_ICONINFORMATION,
                    );
                    continue;
                }
                60 => cfg.scale = val as u16,
                61 => cfg.opacity = val as u8,
                62 => cfg.speed = val as u16,
                63 => cfg.idle = flag,
                64 => cfg.effects = flag,
                65 => cfg.full = flag,
                66 => cfg.eco = flag,
                67 => cfg.pass = flag,
                68 => cfg.locked = flag,
                69 => cfg.follow = flag,
                70 if !diag => menu::autorun(flag),
                71 => cfg.manual = val as u8,
                72 => cfg.mode = val as u8,
                73 => cfg.hide = val as u8,
                74 => cfg.classic = flag,
                75 => {
                    cfg.effects = val != 2;
                    cfg.light_fx = val == 1;
                }
                76 => cfg.light_fx = flag,
                80..=84 => {
                    preview = Some((cmd, now));
                    tmp_hide = false;
                }
                99 => stop = true,
                200..=299 => {
                    if let Some(s) = screens.get(cmd - 200) {
                        cfg.screen = s.name.clone();
                        prev_reveal = -1.;
                    }
                }
                350..=550 => cfg.scale = (cmd - 300) as u16,
                _ => continue,
            }
            if let Some(w) = radial.as_mut() {
                w.refresh();
                if cfg.classic || cfg.pass || tmp_hide {
                    w.closing = true;
                }
            }
            if !(80..=84).contains(&cmd) {
                preview = None;
                cfg.clamp_all();
                let _ = cfg.save(&home);
            }
            redraw = true;
            mask = true;
            dirty = true;
            sample = now;
            recount = now;
            next_frame = now;
        }
        if stop {
            break;
        }
        if e.track {
            fast_until = now + Duration::from_millis(500);
            sample = now
        }
        if e.refresh || now >= rescan {
            let next = shell::screens();
            if !next.is_empty() {
                screens = next
            }
            if e.refresh || !tray_ok {
                tray_ok = menu::tray(h, NIM_MODIFY, icon) || menu::tray(h, NIM_ADD, icon);
            }
            if e.refresh {
                redraw = true;
                mask = true;
                last_pos = (i32::MIN, i32::MIN)
            }
            dirty = true;
            sample = now;
            rescan = now + Duration::from_secs(4);
        }
        if e.dirty {
            if !dirty {
                recount = now + Duration::from_millis(60)
            }
            dirty = true
        }
        let screen = screens
            .iter()
            .find(|s| s.name == cfg.screen)
            .unwrap_or(&screens[0]);
        if dirty && now >= recount {
            n = if cfg.mode == 3 {
                cfg.manual as usize
            } else {
                shell::count(cfg.mode == 1)
            };
            if desktop_test {
                let _ = fs::write(
                    home.join("counts.txt"),
                    format!("{} {} {}", cfg.mode, n, shell::count(true)),
                );
            }
            fullscreen = cfg.full && screen.fullscreen();
            dirty = false;
        }
        let r = screen.rect;
        if now >= sample {
            (hbar, visible_height) = screen.edge();
            let mut pt = zeroed();
            GetCursorPos(&mut pt);
            if pt.y >= r.bottom - 4 && pt.y <= r.bottom && visible_height < hbar {
                fast_until = now + Duration::from_millis(300)
            }
            sample = now + Duration::from_millis(if now < fast_until { 4 } else { 85 });
        }
        let mut reveal = if cfg.follow {
            visible_height as f32 / hbar as f32
        } else {
            1.
        };
        if reveal < 0.065 {
            reveal = 0.
        }
        if reveal != prev_reveal {
            expanded = reveal > prev_reveal && reveal > 0.;
            prev_reveal = reveal;
            fast_until = now + Duration::from_millis(450)
        }
        let mut count = n;
        let mut visible = expanded;
        if let Some((cmd, when)) = preview {
            let t = now.saturating_duration_since(when).as_millis();
            if t > 2600 {
                preview = None
            } else {
                count = match cmd {
                    80 => 0,
                    81 => 6,
                    82 => {
                        if t < 580 {
                            5
                        } else {
                            6
                        }
                    }
                    83 => {
                        if t < 850 {
                            6
                        } else {
                            5
                        }
                    }
                    _ => 6,
                };
                visible = true;
                if cmd == 84 {
                    reveal = if t < 750 {
                        1.
                    } else if t < 1800 {
                        (1. - (t - 750) as f32 / 367.).max(0.)
                    } else {
                        ((t - 1800) as f32 / 200.).min(1.)
                    };
                    visible = t < 750 || t >= 1800
                }
            }
        }
        scene.target(count, visible, &pack.time);
        let scale = ((hbar as f32).clamp(32. * screen.dpi, 64. * screen.dpi) / 116.
            * cfg.scale as f32
            / 100.)
            .min((r.right - r.left) as f32 / 430.)
            .min(4.);
        if scale != last_size {
            render = Renderer::new(&pack, scale);
            surf = surface::Surface::new(render.canvas.w, render.canvas.h);
            last_size = scale;
            redraw = true;
            mask = true;
        }
        let w = render.canvas.w as i32;
        let hand = render.canvas.hand;
        if let Some(dx) = drag {
            let mut pt = zeroed();
            GetCursorPos(&mut pt);
            let range = (r.right - r.left - w).max(1);
            cfg.positions.insert(
                screen.name.clone(),
                ((pt.x - dx - r.left) as f64 / range as f64).clamp(0., 1.),
            );
        }
        let x = position(
            r.left,
            r.right - r.left,
            w,
            *cfg.positions.get(&screen.name).unwrap_or(&0.211),
        );
        let y = if cfg.follow && cfg.hide == 0 && preview.is_none() {
            r.bottom - visible_height - hand
        } else {
            anchor(r.bottom, hbar, reveal, cfg.hide, hand)
        };
        let live = !tmp_hide && !fullscreen && !(cfg.hide == 2 && reveal <= 0.);
        let idle = cfg.idle && cfg.effects && !cfg.light_fx && scene.shown > 0 && live;
        let fast = radial.is_some()
            || live
                && (scene.moving()
                    || idle
                    || drag.is_some()
                    || now < fast_until
                    || preview.is_some());
        if fast != active_timer {
            if fast {
                timeBeginPeriod(1);
            } else {
                timeEndPeriod(1);
            }
            active_timer = fast
        }
        if !live {
            if show {
                surface::place(hit, 0, 0, false);
                surface::place(h, 0, 0, false);
                show = false;
            }
            scene.tick(10000., &pack.time);
            last = now;
        } else {
            if !show {
                redraw = true;
                mask = true
            }
            let changed = last_pos != (x, y);
            if redraw || ((scene.moving() || idle) && now >= next_frame) {
                let dt = now.saturating_duration_since(last).as_secs_f32() * 1000.;
                scene.tick(dt.min(40.) * cfg.speed as f32 / 100., &pack.time);
                last = now;
                render.render_quality(&pack, &scene, cfg.idle, cfg.effects, cfg.light_fx);
                painted = surf.paint(
                    h,
                    x,
                    y,
                    &render.canvas.pixels,
                    (cfg.opacity as u16 * 255 / 100) as u8,
                );
                frames += 1;
                let step = Duration::from_nanos(if cfg.eco { 33333333 } else { 16666667 });
                next_frame = if now > next_frame + step {
                    now + step
                } else {
                    next_frame + step
                };
                if awake != (scene.hero.value > 0.5) {
                    awake = !awake;
                    mask = true
                }
            } else if !scene.moving() && !idle {
                last = now
            }
            if mask {
                if !cfg.pass {
                    surf.paint(hit, x, y, &render.hit_mask(awake), 255);
                }
                surface::place(hit, x, y, !cfg.pass);
            }
            if !show || changed || mask || e.refresh {
                surface::place(h, x, y, true);
                if !cfg.pass {
                    surface::place(hit, x, y, true);
                }
            }
            show = true;
            mask = false;
            redraw = false;
            last_pos = (x, y);
        }
        let mut until = sample.min(rescan);
        if let Some(w) = radial.as_mut() {
            if fullscreen || tmp_hide {
                w.closing = true;
            }
            w.anchored(y);
            w.tick(now, &cfg, &pack, n, hit, isolated);
            if w.done() {
                radial = None
            } else {
                until = until.min(now + Duration::from_millis(if cfg.eco { 30 } else { 15 }));
            }
        }
        if dirty {
            until = until.min(recount)
        }
        if live && (scene.moving() || idle) {
            until = until.min(next_frame)
        }
        if drag.is_some() || preview.is_some() {
            until = until.min(now + Duration::from_millis(12))
        }
        let ms = until
            .saturating_duration_since(Instant::now())
            .as_millis()
            .min(100) as u32;
        MsgWaitForMultipleObjectsEx(0, null(), ms.max(1), QS_ALLINPUT, MWMO_INPUTAVAILABLE);
    }
    let _ = cfg.save(&home);
    if active_timer {
        timeEndPeriod(1);
    }
    for hk in hooks {
        if !hk.is_null() {
            UnhookWinEvent(hk);
        }
    }
    drop(radial);
    vector::shutdown();
    menu::tray(h, NIM_DELETE, icon);
    DestroyIcon(icon);
    DestroyWindow(hit);
    DestroyWindow(h);
    CloseHandle(mutex);
}
pub fn main() {
    unsafe { run() }
}
