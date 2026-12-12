//! End-to-end tests for the mi binary.

use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::Value;

fn mi() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mi"));
    command.env("NO_COLOR", "1");
    command.env("MI_CONFIG", "");
    command
}

fn run(args: &[&str]) -> Output {
    mi().args(args).output().expect("failed to run mi")
}

fn run_json(args: &[&str]) -> Value {
    let output = run(args);
    assert!(
        output.status.success(),
        "mi {args:?} failed: {}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "invalid JSON from mi {args:?}: {error}\n{}",
            String::from_utf8_lossy(&output.stdout)
        )
    })
}

fn temp_path(name: &str) -> PathBuf {
    let unique = format!(
        "mi-test-{}-{}-{name}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    std::env::temp_dir().join(unique)
}

#[test]
fn version_and_help_work_without_config() {
    let output = run(&["version"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("my-info"));
    assert!(text.contains("mi.report/v1"));

    let output = run(&["help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Usage"));
    assert!(text.contains("MAIN parameters"));
}

#[test]
fn bilingual_help_and_items_are_available() {
    let output = run(&["help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Sub-items") || text.contains("子项"));
    assert!(text.contains("app"));
    assert!(text.contains("explain"));

    let output = run(&["cpu", "usage", "--lang", "zh", "--no-config"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("使用率"));
    assert!(!text.contains("Load average"));

    let value = run_json(&["cpu", "usage", "-j", "--no-config"]);
    assert_eq!(value["items"], serde_json::json!(["cpu.usage"]));
    assert!(value["cpu"].is_object());
}

#[test]
fn app_targets_and_lock_are_parsed() {
    let pid = std::process::id().to_string();
    let output = run(&["app", "--pid", &pid, "--lang", "en", "--no-config"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let output = run(&["app", "cpu", "-lock2"]);
    assert_eq!(output.status.code(), Some(2));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("interactive terminal"));

    let output = run(&["app", "--process", "firefox", "cpu", "-lock2", "--help"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("app.cpu"));
    assert!(text.contains("process=firefox"));
    assert!(text.contains("lock"));
}

#[test]
fn problems_expose_inspection_paths() {
    let output = run(&["problem", "-d", "--lang", "en", "--no-config"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Inspect") || text.contains("No problems detected"));
    if text.contains("Inspect") {
        assert!(text.contains("mi explain"));
    }

    let output = run(&["explain", "pci.no_driver"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("lspci"));
    assert!(text.contains("mi problem"));
}

#[test]
fn question_mark_shows_combination_help() {
    let output = run(&["cpu", "usage", "?"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("cpu.usage"));
    assert!(text.contains("Resolved combination"));
}

#[cfg(target_os = "linux")]
#[test]
fn device_pci_item_filters_json_rows() {
    let value = run_json(&["device", "pci", "-j", "--no-config"]);
    let devices = value["devices"].as_array().unwrap();
    assert!(!devices.is_empty());
    assert!(devices.iter().all(|device| device["bus"] == "pci"));
}

#[test]
fn full_report_is_valid_json() {
    let value = run_json(&["all", "-j", "--no-config"]);
    assert_eq!(value["schema"], "mi.report/v1");
    assert_eq!(value["schema_version"], 1);
    assert!(
        value["generated_at"]
            .as_str()
            .is_some_and(|text| text.ends_with('Z'))
    );
    assert!(value["platform"]["family"].is_string());
    assert_eq!(value["level"], "normal");
    let sections = value["sections"].as_array().unwrap();
    assert!(sections.iter().any(|section| section == "system"));
    assert!(sections.iter().any(|section| section == "problem"));
    assert!(sections.iter().any(|section| section == "device"));
    assert!(sections.iter().any(|section| section == "app"));
    assert_eq!(sections.len(), 14);
}

#[test]
fn default_index_lists_numbered_groups() {
    let output = run(&["--no-config"]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    for code in ["01", "0101", "02", "08", "16", "17", "20"] {
        assert!(text.contains(code), "missing {code} in index");
    }
    assert!(text.contains("系统 / System"));
    assert!(text.contains("主机名 / Hostname"));
}

#[test]
fn default_index_is_available_as_json() {
    let value = run_json(&["-j", "--no-config"]);
    assert_eq!(value["schema"], "mi.menu/v1");
    assert!(
        value["nodes"]
            .as_array()
            .is_some_and(|nodes| nodes.iter().any(|node| node["code"] == "0101"))
    );
}

#[test]
fn menu_codes_select_immediate_data() {
    let system = run_json(&["01", "-j", "--no-config"]);
    assert_eq!(system["sections"], serde_json::json!(["system"]));
    assert!(system["system"]["hostname"].is_string());

    let hostname = run(&["0101", "-n", "--no-config"]);
    assert!(hostname.status.success());
    let text = String::from_utf8_lossy(&hostname.stdout);
    assert!(text.contains("主机名") || text.contains("Hostname"));
    assert!(!text.contains("操作系统"));
}

#[test]
fn explicit_summary_is_curated() {
    let value = run_json(&["summary", "-j", "--no-config"]);
    assert_eq!(value["level"], "brief");
    let sections = value["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 9);
    assert!(!sections.iter().any(|section| section == "device"));
}

#[test]
fn monitor_requires_a_target() {
    let output = run(&["monitor", "--no-config"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn monitor_reports_target_process_tree() {
    let pid = std::process::id();
    let pid_text = pid.to_string();
    let value = run_json(&[
        "monitor",
        "--pid",
        &pid_text,
        "--no-children",
        "-j",
        "--lang",
        "en",
        "--no-config",
    ]);
    assert!(
        value["monitor"]["roots"]
            .as_array()
            .is_some_and(|roots| roots.iter().any(|root| root.as_u64() == Some(pid as u64)))
    );
    assert_eq!(value["monitor"]["children"], "none");
    assert!(value["processes"].as_array().is_some_and(|processes| {
        processes.iter().any(|process| {
            process["pid"].as_u64() == Some(pid as u64) && process["depth"].as_u64() == Some(0)
        })
    }));

    let output = run(&[
        "monitor",
        "--pid",
        &pid_text,
        "--no-children",
        "--lang",
        "en",
        "--no-config",
    ]);
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("Target monitor"));
    assert!(text.contains("Process tree"));
}

#[test]
fn cpu_json_only_contains_cpu() {
    let value = run_json(&["cpu", "j", "--no-config"]);
    assert!(value["cpu"].is_object());
    assert!(value["system"].is_null());
    assert_eq!(value["sections"], serde_json::json!(["cpu"]));
    assert!(
        value["cpu"]["logical_cores"]
            .as_u64()
            .is_some_and(|cores| cores >= 1)
    );
}

#[test]
fn sections_option_and_device_json() {
    let value = run_json(&["--sections", "cpu,memory", "-j", "--no-config"]);
    assert!(value["cpu"].is_object());
    assert!(value["memory"].is_object());
    assert!(value["system"].is_null());

    let value = run_json(&["device", "j", "--no-config"]);
    let devices = value["devices"].as_array().cloned().unwrap_or_default();
    for device in &devices {
        assert!(device["id"].is_string());
        assert!(device["bus"].is_string());
        assert!(device["status"].is_string());
    }
}

#[test]
fn problems_have_severities() {
    let value = run_json(&["problem", "j", "--no-config"]);
    let problems = value["problems"].as_array().cloned().unwrap_or_default();
    for problem in &problems {
        assert!(problem["code"].is_string());
        assert!(matches!(
            problem["severity"].as_str(),
            Some("info" | "warning" | "critical")
        ));
    }
}

#[test]
fn export_infers_json_from_extension() {
    let path = temp_path("report.json");
    let output = run(&["export", "--no-config", "-q", "-o", path.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = std::fs::read_to_string(&path).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["schema"], "mi.report/v1");
    assert!(value["sections"].is_array());
    let _ = std::fs::remove_file(path);
}

#[test]
fn config_init_and_show() {
    let path = temp_path("config.json");
    let output = run(&["config", "--init", "--config", path.to_str().unwrap()]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = std::fs::read_to_string(&path).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["privacy"], "standard");
    assert!(value.get("token").is_none());

    let output = run(&["config", "-j", "--config", path.to_str().unwrap()]);
    assert!(output.status.success());
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["server"]["token"], "<unset>");
    assert_eq!(value["privacy"], "standard");

    let _ = std::fs::remove_file(path);
}

#[test]
fn caps_json_lists_sections() {
    let value = run_json(&["caps", "-j", "--no-config"]);
    assert!(value["platform"]["backend"].is_string());
    assert!(
        value["sections"]
            .as_array()
            .is_some_and(|sections| !sections.is_empty())
    );
    assert!(
        value["features"]
            .as_array()
            .is_some_and(|features| features.iter().any(|feature| feature == "json"))
    );
}

#[test]
fn invalid_usage_exits_two() {
    let output = run(&["definitely-not-a-command"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!output.stderr.is_empty());
}
