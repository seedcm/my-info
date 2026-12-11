//! Monitors and connectors, including EDID parsing.

use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{DisplayInfo, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;
#[cfg(target_os = "android")]
use super::inventory;

pub struct DisplayCollector;

impl Collector for DisplayCollector {
    fn id(&self) -> &'static str {
        "linux.display"
    }

    fn sections(&self) -> Sections {
        Sections::DISPLAY
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.displays = (*displays(ctx)).clone();
        Ok(())
    }
}

/// Cached display inventory.
pub fn displays(ctx: &Context) -> Arc<Vec<DisplayInfo>> {
    ctx.cached("linux.displays", || build_displays(ctx))
}

#[derive(Clone, Debug, Default)]
pub struct EdidInfo {
    pub manufacturer: Option<String>,
    pub product: Option<u16>,
    pub serial: Option<String>,
    pub week: Option<u8>,
    pub year: Option<u16>,
    pub width_cm: Option<f64>,
    pub height_cm: Option<f64>,
    pub name: Option<String>,
    pub resolution: Option<String>,
    pub refresh_hz: Option<f64>,
}

fn build_displays(ctx: &Context) -> Vec<DisplayInfo> {
    let mut displays = Vec::new();
    for path in util::list_dir(ctx.path("/sys/class/drm")) {
        let Some(connector) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !connector.starts_with("card") || !connector.contains('-') {
            continue;
        }
        let base = format!("/sys/class/drm/{connector}");
        let status = ctx
            .read(&format!("{base}/status"))
            .unwrap_or_else(|| "unknown".to_string());
        let enabled = ctx.read(&format!("{base}/enabled")).as_deref() == Some("enabled");
        let edid = util::read_binary_limited(ctx.path(&format!("{base}/edid")), 512)
            .and_then(|bytes| parse_edid(&bytes));
        let modes = ctx.read(&format!("{base}/modes"));
        let first_mode = modes
            .as_deref()
            .and_then(|modes| modes.lines().next())
            .map(str::to_string);
        let (manufacturer, model, serial, year, week, width_cm, height_cm, resolution, refresh_hz) =
            match &edid {
                Some(edid) => (
                    edid.manufacturer.clone(),
                    edid.name
                        .clone()
                        .or_else(|| edid.product.map(|product| format!("{product:04x}"))),
                    edid.serial.clone(),
                    edid.year,
                    edid.week,
                    edid.width_cm,
                    edid.height_cm,
                    edid.resolution.clone().or(first_mode),
                    edid.refresh_hz,
                ),
                None => (None, None, None, None, None, None, None, first_mode, None),
            };
        displays.push(DisplayInfo {
            connector: connector.to_string(),
            status,
            enabled,
            manufacturer,
            model,
            serial: serial.map(|value| ctx.privacy.serial(value)),
            year,
            week,
            width_cm,
            height_cm,
            resolution,
            refresh_hz,
        });
    }
    #[cfg(target_os = "android")]
    if displays.is_empty() {
        displays = android_display(ctx);
    }
    displays.sort_by(|left, right| left.connector.cmp(&right.connector));
    displays
}

/// Parse the base EDID block. Returns `None` when the header is invalid.
pub fn parse_edid(bytes: &[u8]) -> Option<EdidInfo> {
    if bytes.len() < 128 || bytes[..8] != [0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00] {
        return None;
    }
    let manufacturer = decode_manufacturer(bytes[8], bytes[9]);
    let product = Some(u16::from_le_bytes([bytes[10], bytes[11]]));
    let numeric_serial = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    let week = (bytes[16] != 0).then_some(bytes[16]);
    let year = (bytes[17] != 0).then_some(1990 + bytes[17] as u16);
    let width_cm = (bytes[21] != 0).then_some(bytes[21] as f64);
    let height_cm = (bytes[22] != 0).then_some(bytes[22] as f64);

    let mut name = None;
    let mut serial_string = None;
    for descriptor in bytes[54..126].chunks_exact(18) {
        if descriptor[..3] != [0, 0, 0] {
            continue;
        }
        let tag = descriptor[3];
        if tag == 0xfc || tag == 0xff {
            let text = descriptor[5..18]
                .iter()
                .copied()
                .take_while(|byte| *byte != 0x0a && *byte != 0x00)
                .collect::<Vec<u8>>();
            let text = String::from_utf8_lossy(&text).trim().to_string();
            if text.is_empty() {
                continue;
            }
            if tag == 0xfc {
                name = Some(text);
            } else {
                serial_string = Some(text);
            }
        }
    }

    let timing = parse_detailed_timing(&bytes[54..72]);
    let serial =
        serial_string.or_else(|| (numeric_serial != 0).then(|| numeric_serial.to_string()));

    Some(EdidInfo {
        manufacturer,
        product,
        serial,
        week,
        year,
        width_cm,
        height_cm,
        name,
        resolution: timing
            .as_ref()
            .map(|timing| format!("{}x{}", timing.0, timing.1)),
        refresh_hz: timing.map(|timing| timing.2),
    })
}

fn decode_manufacturer(high: u8, low: u8) -> Option<String> {
    let value = u16::from_be_bytes([high, low]);
    let letters = [
        ((value >> 10) & 0x1f) as u8,
        ((value >> 5) & 0x1f) as u8,
        (value & 0x1f) as u8,
    ];
    if letters.iter().any(|letter| *letter == 0 || *letter > 26) {
        return None;
    }
    Some(
        letters
            .iter()
            .map(|letter| (b'A' + letter - 1) as char)
            .collect(),
    )
}

fn parse_detailed_timing(bytes: &[u8]) -> Option<(u32, u32, f64)> {
    if bytes.len() < 18 {
        return None;
    }
    let pixel_clock = u16::from_le_bytes([bytes[0], bytes[1]]) as u32 * 10_000;
    if pixel_clock == 0 {
        return None;
    }
    let hactive = bytes[2] as u32 | ((bytes[4] as u32 & 0xf0) << 4);
    let hblank = bytes[3] as u32 | ((bytes[4] as u32 & 0x0f) << 8);
    let vactive = bytes[5] as u32 | ((bytes[7] as u32 & 0xf0) << 4);
    let vblank = bytes[6] as u32 | ((bytes[7] as u32 & 0x0f) << 8);
    let htotal = hactive + hblank;
    let vtotal = vactive + vblank;
    if htotal == 0 || vtotal == 0 {
        return None;
    }
    let refresh = pixel_clock as f64 / (htotal as f64 * vtotal as f64);
    Some((hactive, vactive, (refresh * 100.0).round() / 100.0))
}

#[cfg(target_os = "android")]
fn android_display(ctx: &Context) -> Vec<DisplayInfo> {
    let props = inventory::android_properties(ctx);
    let model = props.get("ro.product.model").cloned();
    let manufacturer = props.get("ro.product.manufacturer").cloned();
    let mut resolution = None;
    if let Some(output) = inventory::run_command("wm", &["size"]) {
        for line in output.lines() {
            if let Some((_, value)) = line.split_once(':') {
                let value = value.trim();
                if value.contains('x') {
                    resolution = Some(value.to_string());
                }
            }
        }
    }
    vec![DisplayInfo {
        connector: "internal".to_string(),
        status: "connected".to_string(),
        enabled: true,
        manufacturer,
        model,
        resolution,
        ..DisplayInfo::default()
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_edid() -> Vec<u8> {
        let mut edid = vec![0u8; 128];
        edid[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        edid[8] = 0x10;
        edid[9] = 0xac; // DEL
        edid[10] = 0x34;
        edid[11] = 0x12;
        edid[16] = 1;
        edid[17] = 34; // 2024
        edid[21] = 52;
        edid[22] = 32;

        let mut timing = [0u8; 18];
        timing[0] = 0x02;
        timing[1] = 0x3a; // 148.5 MHz
        timing[2] = (1920 & 0xff) as u8;
        timing[3] = (280 & 0xff) as u8;
        timing[4] = (((1920 >> 8) as u8) << 4) | ((280 >> 8) as u8);
        timing[5] = (1080 & 0xff) as u8;
        timing[6] = (45 & 0xff) as u8;
        timing[7] = (((1080 >> 8) as u8) << 4) | ((45 >> 8) as u8);
        edid[54..72].copy_from_slice(&timing);

        let name = b"Test Monitor";
        let mut descriptor = [0u8; 18];
        descriptor[3] = 0xfc;
        descriptor[5..5 + name.len()].copy_from_slice(name);
        descriptor[5 + name.len()] = 0x0a;
        edid[72..90].copy_from_slice(&descriptor);
        edid
    }

    #[test]
    fn parses_edid_base_block() {
        let edid = parse_edid(&sample_edid()).unwrap();
        assert_eq!(edid.manufacturer.as_deref(), Some("DEL"));
        assert_eq!(edid.product, Some(0x1234));
        assert_eq!(edid.name.as_deref(), Some("Test Monitor"));
        assert_eq!(edid.year, Some(2024));
        assert_eq!(edid.week, Some(1));
        assert_eq!(edid.width_cm, Some(52.0));
        assert_eq!(edid.height_cm, Some(32.0));
        assert_eq!(edid.resolution.as_deref(), Some("1920x1080"));
        let refresh = edid.refresh_hz.unwrap();
        assert!((refresh - 60.0).abs() < 0.5, "refresh was {refresh}");
    }

    #[test]
    fn rejects_invalid_edid() {
        assert!(parse_edid(&[0u8; 128]).is_none());
        assert!(parse_edid(&[0u8; 64]).is_none());
    }
}
