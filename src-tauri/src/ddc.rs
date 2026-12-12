//! The monitor's own picture settings over DDC/CI (brightness, contrast, RGB
//! gain), for tuning a monitor by eye from Settings → Monitors.
//!
//! These are the same values the monitor's on-screen menu changes; they live in
//! the monitor, not in Windows or the GPU driver, so they survive EXFIL quitting
//! and Normal does not touch them. Only the five controls below can be written:
//! never send other VCP codes from here (some monitors store factory settings
//! behind them).

use std::sync::Mutex;

use windows::core::BOOL;
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, GetVCPFeatureAndVCPFeatureReply, SetVCPFeature,
    PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::{HANDLE, LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO, MONITORINFOEXW,
};

/// Pause between DDC/CI messages (the spec asks for 50 ms after a reply).
const DDC_GAP: std::time::Duration = std::time::Duration::from_millis(60);

/// DDC/CI is a slow serial link; one conversation at a time.
static BUS: Mutex<()> = Mutex::new(());

/// The controls EXFIL may read and write, by name → VCP code.
const CONTROLS: [(&str, u8); 5] = [
    ("brightness", 0x10),
    ("contrast", 0x12),
    ("red", 0x16),
    ("green", 0x18),
    ("blue", 0x1A),
];

#[derive(serde::Serialize, Clone, Debug)]
pub struct Control {
    pub name: &'static str,
    pub value: u32,
    pub max: u32,
}

unsafe extern "system" fn collect(h: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` is the `&mut Vec<HMONITOR>` passed by `monitors()` below,
    // alive for the whole EnumDisplayMonitors call.
    let list = unsafe { &mut *(data.0 as *mut Vec<HMONITOR>) };
    list.push(h);
    BOOL(1)
}

fn hmonitor(gdi: &str) -> Result<HMONITOR, String> {
    let mut list: Vec<HMONITOR> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(collect),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    for h in list {
        let mut info = MONITORINFOEXW {
            monitorInfo: MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFOEXW>() as u32,
                ..Default::default()
            },
            ..Default::default()
        };
        if !unsafe { GetMonitorInfoW(h, &mut info.monitorInfo) }.as_bool() {
            continue;
        }
        let end = info
            .szDevice
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(info.szDevice.len());
        let name = String::from_utf16_lossy(&info.szDevice[..end]);
        if name.eq_ignore_ascii_case(gdi) {
            return Ok(h);
        }
    }
    Err(format!("{gdi} is not connected"))
}

/// Run `f` with the monitor's DDC handle.
fn with_monitor<R>(gdi: &str, f: impl FnOnce(HANDLE) -> R) -> Result<R, String> {
    let _bus = BUS.lock().unwrap_or_else(|e| e.into_inner());
    let h = hmonitor(gdi)?;
    let mut n = 0u32;
    unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(h, &mut n) }
        .map_err(|e| format!("no DDC/CI handle for {gdi}: {e}"))?;
    if n == 0 {
        return Err(format!("no DDC/CI handle for {gdi}"));
    }
    let mut phys = vec![PHYSICAL_MONITOR::default(); n as usize];
    unsafe { GetPhysicalMonitorsFromHMONITOR(h, &mut phys) }
        .map_err(|e| format!("no DDC/CI handle for {gdi}: {e}"))?;
    let out = phys.first().map(|p| f(p.hPhysicalMonitor));
    unsafe {
        let _ = DestroyPhysicalMonitors(&phys);
    }
    out.ok_or_else(|| format!("no DDC/CI handle for {gdi}"))
}

fn read_code(h: HANDLE, code: u8) -> Option<(u32, u32)> {
    let (mut cur, mut max) = (0u32, 0u32);
    let ok = unsafe { GetVCPFeatureAndVCPFeatureReply(h, code, None, &mut cur, Some(&mut max)) };
    (ok != 0 && max > 0).then_some((cur, max))
}

/// The controls this monitor answers for, with their current values. A
/// monitor with DDC/CI switched off in its menu answers none.
pub fn read(gdi: &str) -> Result<Vec<Control>, String> {
    let controls = with_monitor(gdi, |h| {
        CONTROLS
            .iter()
            .filter_map(|&(name, code)| {
                std::thread::sleep(DDC_GAP);
                read_code(h, code).map(|(value, max)| Control { name, value, max })
            })
            .collect::<Vec<_>>()
    })?;
    if controls.is_empty() {
        return Err("the monitor doesn't answer DDC/CI (check DDC/CI is on in its menu)".into());
    }
    Ok(controls)
}

/// Set one control. Returns the value the monitor reports afterwards.
pub fn write(gdi: &str, control: &str, value: u32) -> Result<u32, String> {
    let code = CONTROLS
        .iter()
        .find(|(name, _)| *name == control)
        .map(|&(_, code)| code)
        .ok_or_else(|| format!("unknown control {control}"))?;
    with_monitor(gdi, |h| {
        let max = read_code(h, code)
            .map(|(_, m)| m)
            .ok_or("the monitor didn't answer")?;
        let v = value.min(max);
        // DDC/CI wants a pause between messages; back-to-back ones get dropped.
        std::thread::sleep(DDC_GAP);
        if unsafe { SetVCPFeature(h, code, v) } == 0 {
            return Err("the monitor refused the change".to_string());
        }
        std::thread::sleep(DDC_GAP);
        let now = read_code(h, code).map(|(c, _)| c).unwrap_or(v);
        // A monitor says "OK" and then ignores the value when a mode in its
        // own menu locks the setting. Say so instead of failing silently.
        if now != v {
            return Err(format!(
                "the monitor ignored it (still {now}): a mode in its own menu locks this setting. \
                 Check HDR Mode is Off and Color Gamut is Panel Native"
            ));
        }
        Ok(now)
    })?
}
