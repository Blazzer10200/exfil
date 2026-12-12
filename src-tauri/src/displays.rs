//! Which monitors EXFIL colours, and which of them Windows is running in HDR.
//!
//! Monitors are read with `QueryDisplayConfig` (read-only): the GDI name
//! (`\\.\DISPLAYn`, the same name gamma DCs and NVAPI display names use), the
//! EDID friendly name, a stable id (the monitor device path) and the HDR state.
//!
//! The user's choice lives in `PresetStore.monitors` (empty = every monitor)
//! and is mirrored into `TARGETS` so the gamma pulse and the vibrance writes
//! can check it without touching the store lock. A preset never silently does
//! nothing: when none of the chosen monitors is connected, every monitor gets
//! the colour, exactly like before this module existed.
//!
//! HDR: a GDI gamma ramp is an SDR tool, so HDR monitors always get a linear
//! (neutral) ramp. Vibrance still applies to them.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard};

use windows::Win32::Devices::Display::{
    DisplayConfigGetDeviceInfo, DisplayConfigSetDeviceInfo, GetDisplayConfigBufferSizes,
    QueryDisplayConfig, DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_DEVICE_INFO_TYPE,
    DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_MODE_INFO,
    DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
    DISPLAYCONFIG_TARGET_DEVICE_NAME, QDC_ONLY_ACTIVE_PATHS,
};
use windows::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, LUID};

/// One active monitor.
#[derive(serde::Serialize, Clone, Debug, PartialEq)]
pub struct Monitor {
    /// Stable id: the monitor device path (EDID ids + connector instance).
    pub id: String,
    /// EDID friendly name, e.g. "Q27GAZD". Falls back to the GDI name.
    pub name: String,
    /// `\\.\DISPLAYn`, upper-cased.
    pub gdi: String,
    /// Windows' main display.
    pub primary: bool,
    /// Windows HDR is on for this monitor right now.
    pub hdr: bool,
    /// The monitor can do HDR.
    pub hdr_capable: bool,
    /// Left edge on the desktop, for showing monitors left to right.
    pub x: i32,
}

/// Monitor ids the user picked; empty = every monitor.
static TARGETS: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn targets() -> MutexGuard<'static, Vec<String>> {
    TARGETS.lock().unwrap_or_else(|e| e.into_inner())
}

/// Replace the chosen monitor ids (empty = every monitor).
pub fn set_targets(ids: Vec<String>) {
    *targets() = ids;
}

/// Per-monitor white balance: (monitor id, red/green/blue multipliers in
/// 0.5..=1.0). Applied on the GPU ramp of that monitor only, on top of
/// whatever ramp it gets, so the monitor's own colour settings aren't needed.
/// Not applied in HDR. Cleared at exit so the monitor goes back to native.
static WHITE: Mutex<Vec<(String, [f64; 3])>> = Mutex::new(Vec::new());

fn white() -> MutexGuard<'static, Vec<(String, [f64; 3])>> {
    WHITE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Replace every monitor's white balance.
pub fn set_white(list: Vec<(String, [f64; 3])>) {
    *white() = list;
}

/// What each monitor should get right now.
pub struct Plan {
    /// White balance by GDI name, for monitors that have one.
    white: Vec<(String, [f64; 3])>,
    /// Every monitor the snapshot saw (GDI names).
    known: HashSet<String>,
    /// Monitors that get the preset's colour.
    colored: HashSet<String>,
    /// Monitors in HDR.
    hdr: HashSet<String>,
    /// The user chose no monitors (= every monitor gets colour).
    all: bool,
}

impl Plan {
    /// Should this output get the preset's colour? An output the snapshot
    /// could not name gets it only when every monitor gets colour, so a
    /// monitor the user left out is never coloured by a lookup failure.
    pub fn colors(&self, gdi: &str) -> bool {
        let gdi = gdi.to_ascii_uppercase();
        if self.known.contains(&gdi) {
            self.colored.contains(&gdi)
        } else {
            self.all
        }
    }

    /// Same, for an output whose name could not be read at all.
    pub fn colors_unnamed(&self) -> bool {
        self.all
    }

    /// Safe to write with this plan? A failed snapshot (mid mode change)
    /// can't tell the chosen monitors apart, so with a choice made, writes
    /// wait for the next tick instead of touching every monitor.
    pub fn usable(&self) -> bool {
        self.all || !self.known.is_empty()
    }

    /// Is Windows HDR on for this output?
    pub fn hdr(&self, gdi: &str) -> bool {
        self.hdr.contains(&gdi.to_ascii_uppercase())
    }

    /// This output's white balance, if the user set one.
    pub fn white(&self, gdi: &str) -> Option<[f64; 3]> {
        let gdi = gdi.to_ascii_uppercase();
        self.white.iter().find(|(g, _)| *g == gdi).map(|(_, m)| *m)
    }
}

/// Bumped whenever the monitor layout changes (plug, unplug, a monitor waking
/// from sleep, HDR on/off). The driver puts a reconnected output back on its
/// default vibrance, so `lib.rs` re-applies the active preset when this moves.
static LAYOUT_GEN: AtomicU64 = AtomicU64::new(0);
static LAST_LAYOUT: Mutex<String> = Mutex::new(String::new());

/// Current layout generation (see `LAYOUT_GEN`).
pub fn layout_generation() -> u64 {
    LAYOUT_GEN.load(Ordering::SeqCst)
}

fn note_layout(monitors: &[Monitor]) {
    if monitors.is_empty() {
        return; // a failed snapshot is not a layout change
    }
    let sig: String = monitors
        .iter()
        .map(|m| format!("{}|{}|{};", m.gdi, m.id, m.hdr))
        .collect();
    let mut last = LAST_LAYOUT.lock().unwrap_or_else(|e| e.into_inner());
    if *last != sig {
        *last = sig;
        LAYOUT_GEN.fetch_add(1, Ordering::SeqCst);
    }
}

/// Snapshot the monitors and work out who gets colour. Called by every gamma
/// write, so the 1 s pulse also keeps `LAYOUT_GEN` current.
pub fn plan() -> Plan {
    let monitors = active().unwrap_or_default();
    note_layout(&monitors);
    let (colored, all) = {
        let t = targets();
        (colored(&t, &monitors), t.is_empty())
    };
    let white = {
        let list = white();
        monitors
            .iter()
            .filter_map(|m| {
                list.iter()
                    .find(|(id, _)| *id == m.id)
                    .map(|(_, w)| (m.gdi.clone(), *w))
            })
            .collect()
    };
    Plan {
        white,
        known: monitors.iter().map(|m| m.gdi.clone()).collect(),
        colored,
        hdr: monitors
            .iter()
            .filter(|m| m.hdr)
            .map(|m| m.gdi.clone())
            .collect(),
        all,
    }
}

/// GDI names that get colour. Nothing chosen, or none of the chosen monitors
/// connected, means every monitor.
fn colored(targets: &[String], monitors: &[Monitor]) -> HashSet<String> {
    let picked: HashSet<String> = monitors
        .iter()
        .filter(|m| targets.contains(&m.id))
        .map(|m| m.gdi.clone())
        .collect();
    if picked.is_empty() {
        monitors.iter().map(|m| m.gdi.clone()).collect()
    } else {
        picked
    }
}

/// Is this monitor coloured under the current choice? For the settings list.
pub fn is_colored(m: &Monitor, monitors: &[Monitor]) -> bool {
    colored(&targets(), monitors).contains(&m.gdi)
}

/// UTF-16 buffer up to its first NUL.
fn wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

fn header<T>(
    kind: DISPLAYCONFIG_DEVICE_INFO_TYPE,
    adapter: LUID,
    id: u32,
) -> DISPLAYCONFIG_DEVICE_INFO_HEADER {
    DISPLAYCONFIG_DEVICE_INFO_HEADER {
        r#type: kind,
        size: std::mem::size_of::<T>() as u32,
        adapterId: adapter,
        id,
    }
}

/// `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO_2` (Windows 11 24H2+). Not in the
/// `windows` crate yet; layout from wingdi.h.
#[repr(C)]
struct AdvancedColorInfo2 {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    /// Bit 0 advancedColorSupported, bit 4 highDynamicRangeSupported.
    value: u32,
    color_encoding: i32,
    bits_per_color_channel: u32,
    /// DISPLAYCONFIG_ADVANCED_COLOR_MODE: 0 SDR, 1 WCG, 2 HDR.
    active_color_mode: i32,
}

const GET_ADVANCED_COLOR_INFO_2: DISPLAYCONFIG_DEVICE_INFO_TYPE =
    DISPLAYCONFIG_DEVICE_INFO_TYPE(15);
const ADVANCED_COLOR_MODE_HDR: i32 = 2;

/// (HDR on, HDR capable) for one target. Uses the 24H2 query when the OS has
/// it, because the older one also reports "advanced colour" for an SDR
/// monitor with Auto color management on.
fn hdr_state(adapter: LUID, target: u32) -> (bool, bool) {
    let mut v2 = AdvancedColorInfo2 {
        header: header::<AdvancedColorInfo2>(GET_ADVANCED_COLOR_INFO_2, adapter, target),
        value: 0,
        color_encoding: 0,
        bits_per_color_channel: 0,
        active_color_mode: 0,
    };
    if unsafe { DisplayConfigGetDeviceInfo(&mut v2.header) } == 0 {
        return (
            v2.active_color_mode == ADVANCED_COLOR_MODE_HDR,
            v2.value & (1 << 4) != 0,
        );
    }
    let mut v1 = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
        header: header::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(
            DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
            adapter,
            target,
        ),
        ..Default::default()
    };
    if unsafe { DisplayConfigGetDeviceInfo(&mut v1.header) } != 0 {
        return (false, false);
    }
    // Bits: 0 supported, 1 enabled, 2 wide colour enforced (SDR + ACM).
    let bits = unsafe { v1.Anonymous.value };
    let supported = bits & 1 != 0;
    let on = bits & 0b10 != 0 && bits & 0b100 == 0;
    (on, supported)
}

/// `DISPLAYCONFIG_SET_HDR_STATE` (type 16, 24H2+) and the older
/// `DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE` (type 10) share this layout:
/// header + a u32 whose bit 0 switches HDR on.
#[repr(C)]
struct SetHdr {
    header: DISPLAYCONFIG_DEVICE_INFO_HEADER,
    value: u32,
}

/// Turn Windows HDR on or off for one monitor (by `Monitor::id`), the same
/// switch as Settings → Display → Use HDR for that monitor only. Windows'
/// own Win+Alt+B flips every HDR monitor at once.
pub fn set_hdr(id: &str, on: bool) -> Result<(), String> {
    let (paths, _) = query()?;
    for p in &paths {
        let tgt = &p.targetInfo;
        let mut tname = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                tgt.adapterId,
                tgt.id,
            ),
            ..Default::default()
        };
        if unsafe { DisplayConfigGetDeviceInfo(&mut tname.header) } != 0
            || wide(&tname.monitorDevicePath) != id
        {
            continue;
        }
        for kind in [16, 10] {
            let set = SetHdr {
                header: header::<SetHdr>(
                    DISPLAYCONFIG_DEVICE_INFO_TYPE(kind),
                    tgt.adapterId,
                    tgt.id,
                ),
                value: on as u32,
            };
            if unsafe { DisplayConfigSetDeviceInfo(&set.header) } == 0 {
                return Ok(());
            }
        }
        return Err("Windows refused to switch HDR on this monitor".into());
    }
    Err("that monitor is not connected".into())
}

/// Every active monitor, left to right. Read-only.
pub fn active() -> Result<Vec<Monitor>, String> {
    let (paths, modes) = query()?;
    let mut out = Vec::new();
    for p in &paths {
        let src = &p.sourceInfo;
        let tgt = &p.targetInfo;

        let mut sname = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                src.adapterId,
                src.id,
            ),
            ..Default::default()
        };
        if unsafe { DisplayConfigGetDeviceInfo(&mut sname.header) } != 0 {
            continue;
        }
        let gdi = wide(&sname.viewGdiDeviceName).to_ascii_uppercase();

        let mut tname = DISPLAYCONFIG_TARGET_DEVICE_NAME {
            header: header::<DISPLAYCONFIG_TARGET_DEVICE_NAME>(
                DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
                tgt.adapterId,
                tgt.id,
            ),
            ..Default::default()
        };
        let (name, id) = if unsafe { DisplayConfigGetDeviceInfo(&mut tname.header) } == 0 {
            (
                wide(&tname.monitorFriendlyDeviceName),
                wide(&tname.monitorDevicePath),
            )
        } else {
            (String::new(), String::new())
        };

        // The source mode carries the desktop position; (0, 0) is the main display.
        let pos = unsafe { src.Anonymous.modeInfoIdx } as usize;
        let (x, y) = modes
            .get(pos)
            .filter(|m| m.infoType == DISPLAYCONFIG_MODE_INFO_TYPE_SOURCE)
            .map(|m| {
                let at = unsafe { m.Anonymous.sourceMode.position };
                (at.x, at.y)
            })
            .unwrap_or((i32::MAX, i32::MAX));

        let (hdr, hdr_capable) = hdr_state(tgt.adapterId, tgt.id);
        out.push(Monitor {
            id: if id.is_empty() { gdi.clone() } else { id },
            name: if name.is_empty() { gdi.clone() } else { name },
            gdi,
            primary: (x, y) == (0, 0),
            hdr,
            hdr_capable,
            x,
        });
    }
    out.sort_by_key(|m| m.x);
    Ok(out)
}

/// QueryDisplayConfig for the active paths, retrying if the layout changes
/// between the size query and the read.
fn query() -> Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>), String> {
    for _ in 0..3 {
        let (mut np, mut nm) = (0u32, 0u32);
        let st = unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut np, &mut nm) };
        if st != ERROR_SUCCESS {
            return Err(format!("GetDisplayConfigBufferSizes failed: {}", st.0));
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        let st = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut np,
                paths.as_mut_ptr(),
                &mut nm,
                modes.as_mut_ptr(),
                None,
            )
        };
        if st == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if st != ERROR_SUCCESS {
            return Err(format!("QueryDisplayConfig failed: {}", st.0));
        }
        paths.truncate(np as usize);
        modes.truncate(nm as usize);
        return Ok((paths, modes));
    }
    Err("display layout kept changing".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(id: &str, gdi: &str) -> Monitor {
        Monitor {
            id: id.into(),
            name: id.into(),
            gdi: gdi.into(),
            primary: false,
            hdr: false,
            hdr_capable: false,
            x: 0,
        }
    }

    fn set(names: &[&str]) -> HashSet<String> {
        names.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn nothing_chosen_colors_every_monitor() {
        let ms = [mon("a", "\\\\.\\DISPLAY1"), mon("b", "\\\\.\\DISPLAY2")];
        assert_eq!(
            colored(&[], &ms),
            set(&["\\\\.\\DISPLAY1", "\\\\.\\DISPLAY2"])
        );
    }

    #[test]
    fn a_choice_colors_only_those_monitors() {
        let ms = [mon("a", "\\\\.\\DISPLAY1"), mon("b", "\\\\.\\DISPLAY2")];
        assert_eq!(colored(&["b".into()], &ms), set(&["\\\\.\\DISPLAY2"]));
    }

    #[test]
    fn a_choice_with_nothing_connected_falls_back_to_every_monitor() {
        let ms = [mon("a", "\\\\.\\DISPLAY1"), mon("b", "\\\\.\\DISPLAY2")];
        assert_eq!(
            colored(&["gone".into()], &ms),
            set(&["\\\\.\\DISPLAY1", "\\\\.\\DISPLAY2"])
        );
    }

    #[test]
    fn a_choice_never_colors_an_unnamed_output() {
        let plan = Plan {
            white: vec![("\\\\.\\DISPLAY2".into(), [0.9, 0.95, 1.0])],
            known: set(&["\\\\.\\DISPLAY1", "\\\\.\\DISPLAY2"]),
            colored: set(&["\\\\.\\DISPLAY2"]),
            hdr: set(&["\\\\.\\DISPLAY2"]),
            all: false,
        };
        assert!(!plan.colors("\\\\.\\DISPLAY1"));
        assert!(plan.colors("\\\\.\\display2"));
        assert!(!plan.colors("\\\\.\\DISPLAY3"));
        assert!(!plan.colors_unnamed());
        assert!(plan.usable());
        assert!(plan.hdr("\\\\.\\DISPLAY2"));
        assert!(!plan.hdr("\\\\.\\DISPLAY1"));
        assert_eq!(plan.white("\\\\.\\display2"), Some([0.9, 0.95, 1.0]));
        assert_eq!(plan.white("\\\\.\\DISPLAY1"), None);
    }

    #[test]
    fn a_failed_snapshot_blocks_writes_only_when_a_choice_is_made() {
        let failed = |all| Plan {
            white: vec![],
            known: HashSet::new(),
            colored: HashSet::new(),
            hdr: HashSet::new(),
            all,
        };
        assert!(!failed(false).usable());
        assert!(failed(true).usable());
        // With no choice made, everything keeps getting colour, as before.
        assert!(failed(true).colors("\\\\.\\DISPLAY1"));
    }
}
