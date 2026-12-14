//! Quick-settings backends: volume, display brightness, Wi-Fi / Bluetooth radios and
//! network status. All calls here can be slow, so they run on a background thread.

use windows::core::BOOL;
use windows::Devices::Radios::{Radio, RadioKind, RadioState};
use windows::Win32::Devices::Display::{
    DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR,
    GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness, PHYSICAL_MONITOR,
};
use windows::Win32::Foundation::POINT;
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
use windows::Win32::NetworkManagement::IpHelper::{GetAdaptersAddresses, GAA_FLAG_INCLUDE_GATEWAYS, IP_ADAPTER_ADDRESSES_LH};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::Networking::WinSock::AF_UNSPEC;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

pub fn com_init_mta() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

fn endpoint_volume() -> Option<IAudioEndpointVolume> {
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok()
    }
}

/// (level 0..1, muted). None if there's no output device.
pub fn volume() -> Option<(f32, bool)> {
    let v = endpoint_volume()?;
    unsafe {
        let level = v.GetMasterVolumeLevelScalar().ok()?;
        let muted = v.GetMute().map(|b: BOOL| b.as_bool()).unwrap_or(false);
        Some((level, muted))
    }
}

pub fn set_volume(level: f32) {
    if let Some(v) = endpoint_volume() {
        unsafe {
            let _ = v.SetMasterVolumeLevelScalar(level.clamp(0.0, 1.0), std::ptr::null());
            if level > 0.0 {
                let _ = v.SetMute(false, std::ptr::null());
            }
        }
    }
}

pub fn set_mute(muted: bool) {
    if let Some(v) = endpoint_volume() {
        unsafe {
            let _ = v.SetMute(muted, std::ptr::null());
        }
    }
}

fn with_primary_monitor<R>(f: impl FnOnce(windows::Win32::Foundation::HANDLE) -> Option<R>) -> Option<R> {
    unsafe {
        let hm = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut n = 0u32;
        GetNumberOfPhysicalMonitorsFromHMONITOR(hm, &mut n).ok()?;
        if n == 0 {
            return None;
        }
        let mut mons = vec![PHYSICAL_MONITOR::default(); n as usize];
        GetPhysicalMonitorsFromHMONITOR(hm, &mut mons).ok()?;
        let r = f(mons[0].hPhysicalMonitor);
        let _ = DestroyPhysicalMonitors(&mons);
        r
    }
}

/// Brightness 0..1 of the primary display over DDC/CI. None if the monitor doesn't support it.
pub fn brightness() -> Option<f32> {
    with_primary_monitor(|h| unsafe {
        let (mut min, mut cur, mut max) = (0u32, 0u32, 0u32);
        if GetMonitorBrightness(h, &mut min, &mut cur, &mut max) == 0 || max <= min {
            return None;
        }
        Some((cur - min) as f32 / (max - min) as f32)
    })
}

pub fn set_brightness(level: f32) {
    let _ = with_primary_monitor(|h| unsafe {
        let (mut min, mut cur, mut max) = (0u32, 0u32, 100u32);
        if GetMonitorBrightness(h, &mut min, &mut cur, &mut max) == 0 {
            return None;
        }
        let v = min + ((max - min) as f32 * level.clamp(0.0, 1.0)).round() as u32;
        (SetMonitorBrightness(h, v) != 0).then_some(())
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadioKindSimple {
    WiFi,
    Bluetooth,
}

fn radios() -> Vec<Radio> {
    let mut out = Vec::new();
    let _ = Radio::RequestAccessAsync().and_then(|op| op.join());
    if let Ok(list) = Radio::GetRadiosAsync().and_then(|op| op.join()) {
        let n = list.Size().unwrap_or(0);
        for i in 0..n {
            if let Ok(r) = list.GetAt(i) {
                out.push(r);
            }
        }
    }
    out
}

fn kind_of(r: &Radio) -> Option<RadioKindSimple> {
    match r.Kind().ok()? {
        k if k == RadioKind::WiFi => Some(RadioKindSimple::WiFi),
        k if k == RadioKind::Bluetooth => Some(RadioKindSimple::Bluetooth),
        _ => None,
    }
}

/// On/off for the Wi-Fi and Bluetooth radios (None = that radio doesn't exist).
pub fn radio_states() -> (Option<bool>, Option<bool>) {
    let (mut wifi, mut bt) = (None, None);
    for r in radios() {
        let on = r.State().map(|s| s == RadioState::On).unwrap_or(false);
        match kind_of(&r) {
            Some(RadioKindSimple::WiFi) => wifi = Some(wifi.unwrap_or(false) || on),
            Some(RadioKindSimple::Bluetooth) => bt = Some(bt.unwrap_or(false) || on),
            None => {}
        }
    }
    (wifi, bt)
}

pub fn set_radio(kind: RadioKindSimple, on: bool) {
    for r in radios() {
        if kind_of(&r) == Some(kind) {
            let state = if on { RadioState::On } else { RadioState::Off };
            let _ = r.SetStateAsync(state).and_then(|op| op.join());
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Network {
    #[default]
    Disconnected,
    Wired(String),
    WiFi(String),
}

/// The adapter carrying the default route (one with a gateway), wired or wireless.
pub fn network() -> Network {
    const IF_TYPE_ETHERNET: u32 = 6;
    const IF_TYPE_WIFI: u32 = 71;
    unsafe {
        let mut size = 16 * 1024u32;
        let mut buf = vec![0u8; size as usize];
        let mut r = GetAdaptersAddresses(AF_UNSPEC.0 as u32, GAA_FLAG_INCLUDE_GATEWAYS, None, Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        if r == 111 {
            // ERROR_BUFFER_OVERFLOW
            buf = vec![0u8; size as usize];
            r = GetAdaptersAddresses(AF_UNSPEC.0 as u32, GAA_FLAG_INCLUDE_GATEWAYS, None, Some(buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH), &mut size);
        }
        if r != 0 {
            return Network::Disconnected;
        }
        let mut best = Network::Disconnected;
        let mut p = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;
        while !p.is_null() {
            let a = &*p;
            if a.OperStatus == IfOperStatusUp && !a.FirstGatewayAddress.is_null() {
                let name = a.FriendlyName.to_string().unwrap_or_default();
                match a.IfType {
                    IF_TYPE_ETHERNET if best == Network::Disconnected => best = Network::Wired(name),
                    IF_TYPE_WIFI => best = Network::WiFi(name),
                    _ => {}
                }
            }
            p = a.Next;
        }
        best
    }
}
