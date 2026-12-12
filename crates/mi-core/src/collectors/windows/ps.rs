//! Fixed, read-only PowerShell/CIM query shared by all Windows collectors.
//!
//! The script is compiled into the binary, encoded as UTF-16LE + base64 and
//! passed with `-EncodedCommand`. No user-provided text is interpolated, no
//! shell is used and the process has a hard timeout.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use serde_json::Value;

use crate::context::Context;
use crate::time;
use crate::util;

const SCRIPT: &str = r##"
$ErrorActionPreference = 'SilentlyContinue'
$ProgressPreference = 'SilentlyContinue'
$out = [ordered]@{}
$out.os = Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber,OSArchitecture,LastBootUpTime,TotalVisibleMemorySize,FreePhysicalMemory,TotalVirtualMemorySize,FreeVirtualMemory
$out.computer = Get-CimInstance Win32_ComputerSystem | Select-Object Manufacturer,Model,TotalPhysicalMemory,NumberOfLogicalProcessors,NumberOfProcessors,SystemFamily,HypervisorPresent,PCSystemType
$out.bios = Get-CimInstance Win32_BIOS | Select-Object Manufacturer,SMBIOSBIOSVersion,ReleaseDate,SerialNumber
$out.board = Get-CimInstance Win32_BaseBoard | Select-Object Manufacturer,Product,Version,SerialNumber
$out.enclosure = Get-CimInstance Win32_SystemEnclosure | Select-Object ChassisTypes
$pe = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control' -Name PEFirmwareType).PEFirmwareType
if ($null -ne $pe) { $out.firmware_type = [int]$pe } elseif (Test-Path 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State') { $out.firmware_type = 2 }
$out.timezone = (Get-TimeZone).Id
$out.processors = @(Get-CimInstance Win32_Processor | Select-Object Name,Manufacturer,NumberOfCores,NumberOfLogicalProcessors,MaxClockSpeed,CurrentClockSpeed,L2CacheSize,L3CacheSize,SocketDesignation,VirtualizationFirmwareEnabled,VMMonitorModeExtensions)
$out.memory_modules = @(Get-CimInstance Win32_PhysicalMemory | Select-Object Capacity,Speed,ConfiguredClockSpeed,Manufacturer,PartNumber,SerialNumber,DeviceLocator,FormFactor,SMBIOSMemoryType)
$out.pagefiles = @(Get-CimInstance Win32_PageFileUsage | Select-Object Name,AllocatedBaseSize,CurrentUsage)
$out.video = @(Get-CimInstance Win32_VideoController | Select-Object Name,AdapterRAM,DriverVersion,DriverDate,VideoProcessor,Status,PNPDeviceID,CurrentHorizontalResolution,CurrentVerticalResolution,CurrentRefreshRate,AdapterCompatibility,ConfigManagerErrorCode)
$out.monitors = @(Get-CimInstance Win32_DesktopMonitor | Select-Object Name,ScreenWidth,ScreenHeight,MonitorManufacturer,MonitorType,PNPDeviceID,Status)
$out.disk_drives = @(Get-CimInstance Win32_DiskDrive | Select-Object Index,Model,Size,MediaType,InterfaceType,SerialNumber,Status,PNPDeviceID,Partitions,FirmwareRevision)
$out.partitions = @(Get-CimInstance Win32_DiskPartition | Select-Object DiskIndex,Index,Size,Type,Bootable,DeviceID)
$out.logical_disks = @(Get-CimInstance Win32_LogicalDisk | Select-Object DeviceID,VolumeName,FileSystem,Size,FreeSpace,DriveType)
$out.logical_map = @(Get-CimInstance Win32_LogicalDiskToPartition | ForEach-Object {
  $part = [regex]::Match($_.Antecedent, 'Disk #(\d+), Partition #(\d+)')
  $drive = [regex]::Match($_.Dependent, 'DeviceID="([A-Z]:)"')
  if ($part.Success -and $drive.Success) {
    [pscustomobject]@{ DiskIndex = [int]$part.Groups[1].Value; PartitionIndex = [int]$part.Groups[2].Value; Drive = $drive.Groups[1].Value }
  }
})
$out.physical_disks = @(Get-PhysicalDisk | Select-Object DeviceId,FriendlyName,MediaType,BusType,HealthStatus,OperationalStatus,Size,SerialNumber)
$out.network_adapters = @(Get-CimInstance Win32_NetworkAdapter | Select-Object Name,MACAddress,NetEnabled,Speed,AdapterType,PNPDeviceID,InterfaceIndex,NetConnectionID,PhysicalAdapter,NetConnectionStatus)
$out.network_configs = @(Get-CimInstance Win32_NetworkAdapterConfiguration | Select-Object InterfaceIndex,IPAddress,IPSubnet,DefaultIPGateway,DHCPEnabled)
$out.batteries = @(Get-CimInstance Win32_Battery | Select-Object Name,EstimatedChargeRemaining,BatteryStatus,DesignVoltage,Chemistry,DeviceID,Status,EstimatedRunTime)
$out.thermal_zones = @(Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature | Select-Object InstanceName,CurrentTemperature)
$out.pnp_devices = @(Get-CimInstance Win32_PnPEntity | Select-Object Name,Manufacturer,DeviceID,PNPClass,Status,ConfigManagerErrorCode,Service)
$parentMap = @{}
Get-CimInstance Win32_Process | ForEach-Object { $parentMap[[int]$_.ProcessId] = [int]$_.ParentProcessId }
$out.processes = @(Get-Process | Select-Object Id,ProcessName,CPU,WorkingSet64,PrivateMemorySize64,StartTime,MainWindowTitle,Responding,Path,@{Name='ThreadCount';Expression={$_.Threads.Count}},@{Name='ParentProcessId';Expression={$parentMap[[int]$_.Id]}})
$out.signed_drivers = @(Get-CimInstance Win32_PnPSignedDriver | Select-Object DeviceName,DriverVersion,DriverProviderName,DriverDate,InfName,DeviceClass,DeviceID)
$out.system_drivers = @(Get-CimInstance Win32_SystemDriver | Where-Object State -eq 'Running' | Select-Object Name,State,StartMode)
$out.perf = Get-CimInstance -ClassName Win32_PerfFormattedData_PerfOS_Processor -Filter "Name='_Total'" | Select-Object Name,PercentProcessorTime
$out | ConvertTo-Json -Depth 6 -Compress
"##;

#[derive(Debug, Clone)]
pub struct Snapshot {
    pub data: Value,
    pub error: Option<String>,
}

/// Cached CIM snapshot for the current report.
pub fn snapshot(ctx: &Context) -> Arc<Snapshot> {
    ctx.cached("windows.ps", load)
}

fn load() -> Snapshot {
    match query() {
        Ok(value) => Snapshot {
            data: value,
            error: None,
        },
        Err(error) => Snapshot {
            data: Value::Null,
            error: Some(error),
        },
    }
}

fn query() -> Result<Value, String> {
    static ENCODED: OnceLock<String> = OnceLock::new();
    let encoded = ENCODED.get_or_init(|| {
        let utf16: Vec<u8> = SCRIPT.encode_utf16().flat_map(u16::to_le_bytes).collect();
        util::base64_encode(&utf16)
    });

    let mut last_error = String::from("PowerShell is not available");
    for program in ["powershell.exe", "pwsh.exe", "powershell", "pwsh"] {
        let mut child = match Command::new(program)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-WindowStyle",
                "Hidden",
                "-EncodedCommand",
                encoded,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => child,
            Err(error) => {
                last_error = format!("{program}: {error}");
                continue;
            }
        };

        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            return Err("PowerShell stdout pipe is unavailable".to_string());
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = Vec::new();
            let _ = stdout.take(16 * 1024 * 1024).read_to_end(&mut buffer);
            let _ = sender.send(buffer);
        });

        match receiver.recv_timeout(Duration::from_secs(25)) {
            Ok(buffer) => {
                let status = child.wait().map_err(|error| error.to_string())?;
                if !status.success() {
                    last_error = format!("{program} exited with {status}");
                    continue;
                }
                let text = String::from_utf8_lossy(&buffer);
                let text = text.trim_start_matches('\u{feff}').trim();
                if text.is_empty() {
                    last_error = format!("{program} returned no output");
                    continue;
                }
                let value: Value = serde_json::from_str(text)
                    .map_err(|error| format!("{program} returned invalid JSON: {error}"))?;
                if !value.is_object() {
                    return Err("PowerShell returned an unexpected JSON value".to_string());
                }
                return Ok(value);
            }
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                last_error = format!("{program} timed out after 25 seconds");
            }
        }
    }
    Err(last_error)
}

pub fn object<'a>(data: &'a Value, key: &str) -> Option<&'a Value> {
    data.get(key).filter(|value| value.is_object())
}

pub fn array<'a>(data: &'a Value, key: &str) -> Vec<&'a Value> {
    match data.get(key) {
        Some(Value::Array(items)) => items.iter().collect(),
        Some(value) if value.is_object() => vec![value],
        _ => Vec::new(),
    }
}

pub fn string(object: &Value, key: &str) -> Option<String> {
    object
        .get(key)
        .and_then(value_string)
        .filter(|value| !value.is_empty())
}

fn value_string(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_string(),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        _ => return None,
    };
    if text.is_empty() { None } else { Some(text) }
}

pub fn u64(object: &Value, key: &str) -> Option<u64> {
    object.get(key).and_then(value_u64)
}

pub fn f64(object: &Value, key: &str) -> Option<f64> {
    object.get(key).and_then(value_f64)
}

pub fn boolean(object: &Value, key: &str) -> Option<bool> {
    match object.get(key)? {
        Value::Bool(value) => Some(*value),
        Value::Number(number) => Some(number.as_u64().unwrap_or(0) != 0),
        Value::String(text) => match text.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Some(true),
            "false" | "no" | "0" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

pub fn value_u64(value: &Value) -> Option<u64> {
    match value {
        Value::Number(number) => number
            .as_u64()
            .or_else(|| number.as_f64().map(|value| value.max(0.0) as u64)),
        Value::String(text) => text.trim().parse::<u64>().ok(),
        Value::Bool(value) => Some(u64::from(*value)),
        _ => None,
    }
}

pub fn value_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        Value::String(text) => text.trim().parse::<f64>().ok(),
        _ => None,
    }
}

/// Convert a WMI/JSON date value to ISO-8601 UTC.
pub fn date(object: &Value, key: &str) -> Option<String> {
    object.get(key).and_then(date_value)
}

pub fn date_value(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => date_text(text),
        Value::Number(number) => number.as_i64().and_then(millis_to_iso),
        _ => None,
    }
}

fn date_text(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(millis) = json_date_millis(text) {
        return millis_to_iso(millis);
    }
    if text.len() >= 14 && text.as_bytes()[..14].iter().all(u8::is_ascii_digit) {
        let year = text[0..4].parse().ok()?;
        let month = text[4..6].parse().ok()?;
        let day = text[6..8].parse().ok()?;
        let hour = text[8..10].parse().ok()?;
        let minute = text[10..12].parse().ok()?;
        let second = text[12..14].parse().ok()?;
        return time::iso8601_from_parts(year, month, day, hour, minute, second);
    }
    if text.contains('T') {
        return Some(text.to_string());
    }
    None
}

/// Convert a WMI/JSON date value to seconds since the Unix epoch.
pub fn date_epoch(value: &Value) -> Option<i64> {
    match value {
        Value::String(text) => {
            let text = text.trim();
            if let Some(millis) = json_date_millis(text) {
                return Some(millis.div_euclid(1000));
            }
            if text.len() >= 19 && text.as_bytes()[4] == b'-' {
                let year = text[0..4].parse().ok()?;
                let month = text[5..7].parse().ok()?;
                let day = text[8..10].parse().ok()?;
                let hour = text[11..13].parse().ok()?;
                let minute = text[14..16].parse().ok()?;
                let second = text[17..19].parse().ok()?;
                return time::unix_from_parts(year, month, day, hour, minute, second);
            }
            if text.len() >= 14 && text.as_bytes()[..14].iter().all(u8::is_ascii_digit) {
                let year = text[0..4].parse().ok()?;
                let month = text[4..6].parse().ok()?;
                let day = text[6..8].parse().ok()?;
                let hour = text[8..10].parse().ok()?;
                let minute = text[10..12].parse().ok()?;
                let second = text[12..14].parse().ok()?;
                return time::unix_from_parts(year, month, day, hour, minute, second);
            }
            None
        }
        Value::Number(number) => Some(number.as_i64()?.div_euclid(1000)),
        _ => None,
    }
}

fn json_date_millis(text: &str) -> Option<i64> {
    let inner = text.strip_prefix("/Date(")?.strip_suffix(")/")?;
    inner.trim_end_matches(['+', '-']).parse::<i64>().ok()
}

fn millis_to_iso(millis: i64) -> Option<String> {
    let millis = u64::try_from(millis).ok()?;
    let time = std::time::UNIX_EPOCH.checked_add(Duration::from_millis(millis))?;
    Some(time::iso8601(time))
}

/// String or string-array value.
pub fn strings(object: &Value, key: &str) -> Vec<String> {
    match object.get(key) {
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(value_string)
            .filter(|value| !value.is_empty())
            .collect(),
        Some(value) => value_string(value).into_iter().collect(),
        None => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wmi_dates() {
        let value = Value::String("/Date(1704067200000)/".to_string());
        assert_eq!(date_value(&value).as_deref(), Some("2024-01-01T00:00:00Z"));
        assert_eq!(date_epoch(&value), Some(1_704_067_200));

        let value = Value::String("20240101000000.000000+000".to_string());
        assert_eq!(date_value(&value).as_deref(), Some("2024-01-01T00:00:00Z"));
    }

    #[test]
    fn reads_json_values() {
        let value = serde_json::json!({
            "name": "Example",
            "count": "42",
            "flag": true,
            "ips": ["192.0.2.10", "2001:db8::1"]
        });
        assert_eq!(string(&value, "name").as_deref(), Some("Example"));
        assert_eq!(u64(&value, "count"), Some(42));
        assert_eq!(boolean(&value, "flag"), Some(true));
        assert_eq!(strings(&value, "ips").len(), 2);
    }
}
