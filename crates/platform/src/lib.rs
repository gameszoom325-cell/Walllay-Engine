use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AttachmentStrategy {
    LegacyWorkerW,
    Win11_24H2ProgmanChild,
    DynamicFallback,
}

impl AttachmentStrategy {
    pub fn label(self) -> &'static str {
        match self {
            Self::LegacyWorkerW => "Legacy WorkerW Sibling (Win10 / Win11 ≤ 23H2)",
            Self::Win11_24H2ProgmanChild => "Progman Child Layer (Win11 24H2+)",
            Self::DynamicFallback => "Dynamic Compositor Fallback",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformStatus {
    pub os_name: String,
    pub is_on_battery: bool,
    pub fullscreen_app_active: bool,
    pub attachment_strategy: AttachmentStrategy,
    pub monitors: Vec<MonitorInfo>,
}

/// Enumerates physical displays using Win32 `EnumDisplayMonitors`.
#[cfg(windows)]
pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    use windows_sys::Win32::Foundation::{BOOL, LPARAM, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
    };

    unsafe extern "system" fn callback(
        hmon: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        data: LPARAM,
    ) -> BOOL {
        let list = &mut *(data as *mut Vec<MonitorInfo>);
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        if GetMonitorInfoW(hmon, &mut info as *mut _ as *mut _) != 0 {
            let r = info.monitorInfo.rcMonitor;
            let width = (r.right - r.left).max(1) as u32;
            let height = (r.bottom - r.top).max(1) as u32;
            let is_primary = (info.monitorInfo.dwFlags & 1) != 0;
            let idx = list.len() + 1;
            let dev_end = info
                .szDevice
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.szDevice.len());
            let dev_name = String::from_utf16_lossy(&info.szDevice[..dev_end]);
            list.push(MonitorInfo {
                id: format!("display-{}", idx),
                name: if is_primary {
                    format!("Display {} (Primary)", idx)
                } else {
                    format!("Display {}", idx)
                },
                x: r.left,
                y: r.top,
                width,
                height,
                is_primary,
            });
            tracing::trace!(device = %dev_name, width, height, is_primary, "Enumerated monitor");
        }
        1
    }

    let mut monitors: Vec<MonitorInfo> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(callback),
            &mut monitors as *mut _ as LPARAM,
        );
    }
    if monitors.is_empty() {
        monitors.push(MonitorInfo {
            id: "display-1".into(),
            name: "Display 1 (Primary)".into(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
        });
    }
    monitors
}

#[cfg(not(windows))]
pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    vec![MonitorInfo {
        id: "display-1".into(),
        name: "Display 1 (Primary)".into(),
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        is_primary: true,
    }]
}

/// Checks whether the system is currently running on battery power.
#[cfg(windows)]
pub fn is_on_battery() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    unsafe {
        let mut status: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut status) != 0 {
            // ACLineStatus == 0 means offline (battery)
            return status.ACLineStatus == 0;
        }
    }
    false
}

#[cfg(not(windows))]
pub fn is_on_battery() -> bool {
    false
}

/// Lightweight check for whether another application occupies the full primary monitor.
/// Never installs global hooks or injects into external processes.
#[cfg(windows)]
pub fn is_fullscreen_app_active(primary: Option<&MonitorInfo>) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowRect,
    };

    let Some(mon) = primary else {
        return false;
    };

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut cls = [0u16; 64];
        let len = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32);
        if len > 0 {
            let name = String::from_utf16_lossy(&cls[..len as usize]);
            if name == "Progman" || name == "WorkerW" || name == "Shell_TrayWnd" {
                return false;
            }
        }
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut rect) != 0 {
            let covers = rect.left <= mon.x
                && rect.top <= mon.y
                && rect.right >= mon.x + mon.width as i32
                && rect.bottom >= mon.y + mon.height as i32;
            return covers;
        }
    }
    false
}

#[cfg(not(windows))]
pub fn is_fullscreen_app_active(_primary: Option<&MonitorInfo>) -> bool {
    false
}

/// Probes the Explorer shell tree (`Progman` / `WorkerW` / `SHELLDLL_DefView`)
/// to select the safest desktop attachment strategy without mutating Explorer state.
#[cfg(windows)]
pub fn detect_attachment_strategy() -> AttachmentStrategy {
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowExW, FindWindowW};

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe {
        let progman_cls = to_wide("Progman");
        let progman = FindWindowW(progman_cls.as_ptr(), std::ptr::null());
        if progman.is_null() {
            return AttachmentStrategy::DynamicFallback;
        }

        let def_view_cls = to_wide("SHELLDLL_DefView");
        let direct_def_view = FindWindowExW(
            progman,
            std::ptr::null_mut(),
            def_view_cls.as_ptr(),
            std::ptr::null(),
        );

        let worker_cls = to_wide("WorkerW");
        let mut has_worker_sibling = false;
        let mut cur = FindWindowExW(
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            worker_cls.as_ptr(),
            std::ptr::null(),
        );
        while !cur.is_null() {
            let child_def = FindWindowExW(
                cur,
                std::ptr::null_mut(),
                def_view_cls.as_ptr(),
                std::ptr::null(),
            );
            if !child_def.is_null() {
                has_worker_sibling = true;
                break;
            }
            cur = FindWindowExW(
                std::ptr::null_mut(),
                cur,
                worker_cls.as_ptr(),
                std::ptr::null(),
            );
        }

        if has_worker_sibling {
            AttachmentStrategy::LegacyWorkerW
        } else if !direct_def_view.is_null() {
            AttachmentStrategy::Win11_24H2ProgmanChild
        } else {
            AttachmentStrategy::DynamicFallback
        }
    }
}

#[cfg(not(windows))]
pub fn detect_attachment_strategy() -> AttachmentStrategy {
    AttachmentStrategy::DynamicFallback
}

pub fn probe_platform() -> PlatformStatus {
    let monitors = enumerate_monitors();
    let primary = monitors.iter().find(|m| m.is_primary).or(monitors.first());
    let strategy = detect_attachment_strategy();
    PlatformStatus {
        os_name: std::env::consts::OS.to_string(),
        is_on_battery: is_on_battery(),
        fullscreen_app_active: is_fullscreen_app_active(primary),
        attachment_strategy: strategy,
        monitors,
    }
}

/// Sets the native Windows desktop wallpaper behind desktop icons cleanly
/// via `SystemParametersInfoW(SPI_SETDESKWALLPAPER)` (Win10 & Win11 24H2 safe).
#[cfg(windows)]
pub fn set_desktop_wallpaper(path: &std::path::Path) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER,
    };
    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide.as_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        ) != 0
    }
}

#[cfg(not(windows))]
pub fn set_desktop_wallpaper(_path: &std::path::Path) -> bool {
    false
}

/// Ensures Windows Explorer restart recovery message ID can be registered safely.
#[cfg(windows)]
pub fn taskbar_created_message_id() -> u32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
    let name: Vec<u16> = "TaskbarCreated".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { RegisterWindowMessageW(name.as_ptr()) }
}

#[cfg(not(windows))]
pub fn taskbar_created_message_id() -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_platform_returns_at_least_one_monitor() {
        let status = probe_platform();
        assert!(!status.monitors.is_empty());
        assert!(status.monitors[0].width > 0);
        assert!(status.monitors[0].height > 0);
    }
}
