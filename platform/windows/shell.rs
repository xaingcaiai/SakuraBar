use super::*;
use std::collections::HashSet;
use windows_sys::Win32::{Graphics::Dwm::*, Storage::Packaging::Appx::GetApplicationUserModelId};
pub unsafe fn class(h: HWND) -> String {
    let mut name = [0; 128];
    let n = GetClassNameW(h, name.as_mut_ptr(), 128);
    String::from_utf16_lossy(&name[..n as usize])
}
pub unsafe fn bar(h: HWND) -> bool {
    matches!(
        class(h).as_str(),
        "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
    )
}
struct Count {
    ids: HashSet<String>,
    n: usize,
    by_window: bool,
}
unsafe extern "system" fn count_one(h: HWND, arg: LPARAM) -> BOOL {
    if IsWindowVisible(h) == 0 || GetAncestor(h, GA_ROOT) != h {
        return 1;
    }
    let style = GetWindowLongW(h, GWL_EXSTYLE) as u32;
    if style & WS_EX_TOOLWINDOW != 0
        || style & WS_EX_APPWINDOW == 0
            && (!GetWindow(h, GW_OWNER).is_null() || style & WS_EX_NOACTIVATE != 0)
    {
        return 1;
    }
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid == GetCurrentProcessId() {
        return 1;
    }
    let mut cloak: u32 = 0;
    DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut cloak as *mut _ as _, 4);
    if cloak != 0 {
        return 1;
    }
    let cls = class(h);
    if matches!(
        cls.as_str(),
        "WorkerW"
            | "Progman"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "Windows.UI.Core.CoreWindow"
            | "DV2ControlHost"
            | "MultitaskingViewFrame"
            | "XamlExplorerHostIslandWindow"
            | "ForegroundStaging"
            | "TaskListThumbnailWnd"
    ) {
        return 1;
    }
    let g = &mut *(arg as *mut Count);
    let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
    let mut id = format!("pid{pid}");
    if !process.is_null() {
        let mut path = [0; 2048];
        let mut n = 2048;
        let ok = QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut n);
        if ok != 0 {
            id = String::from_utf16_lossy(&path[..n as usize]).to_lowercase()
        }
        let mut len = 2048;
        let has = GetApplicationUserModelId(process, &mut len, path.as_mut_ptr()) == 0;
        CloseHandle(process);
        if matches!(
            id.rsplit('\\').next().unwrap_or(""),
            "searchhost.exe"
                | "startmenuexperiencehost.exe"
                | "shellexperiencehost.exe"
                | "searchapp.exe"
                | "textinputhost.exe"
                | "sakurabar.exe"
                | "sakurabar.panel.exe"
                | "widgets.exe"
        ) {
            return 1;
        }
        if has {
            id = String::from_utf16_lossy(&path[..len as usize]);
        }
    }
    if g.by_window || g.ids.insert(id) {
        g.n += 1
    }
    1
}
pub unsafe fn count(by_window: bool) -> usize {
    let mut c = Count {
        ids: HashSet::new(),
        n: 0,
        by_window,
    };
    EnumWindows(Some(count_one), &mut c as *mut _ as _);
    c.n
}
#[derive(Clone)]
pub struct Display {
    pub name: String,
    pub rect: RECT,
    pub work: RECT,
    pub tray: HWND,
    pub dpi: f32,
    pub primary: bool,
}
unsafe extern "system" fn monitor(m: HMONITOR, _: HDC, _: *mut RECT, p: LPARAM) -> BOOL {
    let mut info: MONITORINFOEXW = zeroed();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(m, &mut info.monitorInfo) != 0 {
        let mut x = 96;
        let mut y = 96;
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let name = String::from_utf16_lossy(&info.szDevice)
            .trim_end_matches('\0')
            .to_string();
        (*(p as *mut Vec<Display>)).push(Display {
            name,
            rect: info.monitorInfo.rcMonitor,
            work: info.monitorInfo.rcWork,
            dpi: x as f32 / 96.,
            tray: null_mut(),
            primary: info.monitorInfo.dwFlags & 1 != 0,
        });
    }
    1
}
unsafe extern "system" fn find(h: HWND, p: LPARAM) -> BOOL {
    if bar(h) {
        let mut r = zeroed();
        GetWindowRect(h, &mut r);
        let screens = &mut *(p as *mut Vec<Display>);
        if let Some(s) = screens
            .iter_mut()
            .filter(|s| {
                s.rect.left < (r.left + r.right) / 2 && (r.left + r.right) / 2 < s.rect.right
            })
            .min_by_key(|s| {
                (s.rect.bottom - r.top)
                    .abs()
                    .min((s.rect.top - r.top).abs())
            })
        {
            s.tray = h
        }
    }
    1
}
pub unsafe fn screens() -> Vec<Display> {
    let mut list: Vec<Display> = vec![];
    let p = &mut list as *mut _ as isize;
    EnumDisplayMonitors(null_mut(), null(), Some(monitor), p);
    EnumWindows(Some(find), p);
    list.sort_by_key(|s| !s.primary);
    list
}
impl Display {
    pub unsafe fn edge(&self) -> (i32, i32) {
        let fallback = (48. * self.dpi).round() as i32;
        let mut r = zeroed();
        if !self.tray.is_null()
            && GetWindowRect(self.tray, &mut r) != 0
            && r.right - r.left > r.bottom - r.top
            && r.top > self.rect.top + (self.rect.bottom - self.rect.top) / 2
        {
            let h = (r.bottom - r.top).max(1);
            return (
                h,
                if IsWindowVisible(self.tray) == 0 {
                    0
                } else {
                    (self.rect.bottom - r.top).clamp(0, h)
                },
            );
        }
        let h = self.rect.bottom - self.work.bottom;
        (
            h.max(fallback),
            if h > 0 { h.max(fallback) } else { fallback },
        )
    }
    pub unsafe fn fullscreen(&self) -> bool {
        let h = GetForegroundWindow();
        if h.is_null()
            || matches!(
                class(h).as_str(),
                "WorkerW" | "Progman" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd"
            )
        {
            return false;
        }
        let mut r = zeroed();
        let m = self.rect;
        GetWindowRect(h, &mut r) != 0
            && r.left <= m.left
            && r.top <= m.top
            && r.right >= m.right
            && r.bottom >= m.bottom
            && GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == 0
    }
}
