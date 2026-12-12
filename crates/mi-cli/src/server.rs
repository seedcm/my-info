//! 中文：只读 HTTP/1.1 JSON API 与仪表盘服务。
//!
//! A small, read-only HTTP/1.1 server for the JSON API and dashboard.
//!
//! Design constraints:
//! * loopback by default, token required for non-loopback binds;
//! * fixed request/response limits, rate limiting and bounded concurrency;
//! * no request bodies, no shell, no file paths derived from requests;
//! * strict security and CORS headers;
//! * short-lived cache to keep polling cheap.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use mi_core::items;
use mi_core::model::{Report, severity};
use mi_core::{Engine, Level, Privacy, PrivacyMode, Request as CollectRequest, Sections, Targets};

use crate::app::{AppError, Result};

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const STYLE_CSS: &str = include_str!("../web/style.css");
const FAVICON: &str = include_str!("../web/favicon.svg");

const MAX_HEADER_BYTES: usize = 16 * 1024;
const MAX_CONNECTIONS: usize = 8;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub bind: IpAddr,
    pub port: u16,
    pub token: Option<String>,
    pub allow_origin: Option<String>,
    pub privacy: PrivacyMode,
    pub reveal: bool,
    pub cache_ttl_ms: u64,
    pub rate_limit_per_min: u32,
    pub cpu_sample_ms: u64,
    pub device_limit: usize,
    pub targets: Targets,
    pub quiet: bool,
    pub verbose: bool,
}

#[derive(Debug, Clone)]
pub struct ReadyInfo {
    pub url: String,
    pub token: Option<String>,
    pub generated_token: bool,
}

struct State {
    options: ServeOptions,
    token: Option<String>,
    cache: Mutex<Cache>,
    rate: Mutex<HashMap<IpAddr, RateWindow>>,
}

#[derive(Default)]
struct Cache {
    entries: HashMap<String, (Instant, Report)>,
}

struct RateWindow {
    start: Instant,
    count: u32,
}

/// Start the server and call `on_ready` once the socket is bound.
pub fn run<F>(options: ServeOptions, on_ready: F) -> Result<()>
where
    F: FnOnce(&ReadyInfo),
{
    let loopback = options.bind.is_loopback();
    let supplied_token = options
        .token
        .as_deref()
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    if !loopback {
        if let Some(token) = &supplied_token {
            if token.len() < 16 {
                return Err(AppError::usage(
                    "a token for a non-loopback bind must be at least 16 characters",
                ));
            }
        }
    }
    let (token, generated_token) = if let Some(token) = supplied_token {
        (Some(token), false)
    } else if loopback {
        (None, false)
    } else {
        (Some(generate_token()?), true)
    };

    let listener =
        TcpListener::bind(SocketAddr::new(options.bind, options.port)).map_err(|error| {
            AppError::runtime(format!(
                "cannot bind {}:{}: {error}",
                options.bind, options.port
            ))
        })?;
    let local = listener
        .local_addr()
        .map_err(|error| AppError::runtime(format!("cannot read listener address: {error}")))?;
    let url = base_url(local.ip(), local.port());

    if !options.quiet {
        if local.ip().is_unspecified() {
            println!(
                "my-info {} listening on {local} (local URL {url})",
                env!("CARGO_PKG_VERSION")
            );
        } else {
            println!("my-info {} listening on {url}", env!("CARGO_PKG_VERSION"));
        }
        println!("API: {url}api/v1/report");
        println!("Docs: {url}api/v1");
        println!(
            "Privacy: {}{}",
            match options.privacy {
                PrivacyMode::Standard => "standard",
                PrivacyMode::Strict => "strict",
            },
            if options.reveal {
                " (identifiers revealed)"
            } else {
                ""
            }
        );
        if token.is_some() {
            if generated_token {
                println!(
                    "Auth: token required; generated token (shown once): {}",
                    token.as_deref().unwrap_or("")
                );
            } else {
                println!("Auth: token required (X-API-Token header or token query parameter)");
            }
        } else {
            println!("Auth: loopback only, no token");
        }
        println!("Press Ctrl+C to stop.");
    }

    let state = Arc::new(State {
        options,
        token,
        cache: Mutex::new(Cache::default()),
        rate: Mutex::new(HashMap::new()),
    });
    let ready = ReadyInfo {
        url,
        token: state.token.clone(),
        generated_token,
    };
    on_ready(&ready);

    let active = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming() {
        let stream = match stream {
            Ok(stream) => stream,
            Err(_) => {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
        };
        let current = active.fetch_add(1, Ordering::SeqCst);
        if current >= MAX_CONNECTIONS {
            active.fetch_sub(1, Ordering::SeqCst);
            reject_busy(stream);
            continue;
        }
        let state = Arc::clone(&state);
        let active_thread = Arc::clone(&active);
        std::thread::spawn(move || {
            let _ = catch_unwind(AssertUnwindSafe(|| handle_connection(stream, &state)));
            active_thread.fetch_sub(1, Ordering::SeqCst);
        });
    }
    Ok(())
}

fn base_url(ip: IpAddr, port: u16) -> String {
    let host = if ip.is_unspecified() {
        if ip.is_ipv4() {
            "127.0.0.1".to_string()
        } else {
            "::1".to_string()
        }
    } else {
        ip.to_string()
    };
    if host.contains(':') {
        format!("http://[{host}]:{port}/")
    } else {
        format!("http://{host}:{port}/")
    }
}

fn generate_token() -> Result<String> {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).map_err(|error| {
        AppError::runtime(format!(
            "cannot obtain randomness for the API token: {error}; supply --token or MI_API_TOKEN"
        ))
    })?;
    Ok(hex(&bytes))
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from_digit((byte >> 4) as u32, 16).unwrap_or('0'));
        output.push(char::from_digit((byte & 0x0f) as u32, 16).unwrap_or('0'));
    }
    output
}

fn reject_busy(mut stream: TcpStream) {
    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
    let body = b"server busy\n";
    let _ = write_response(
        &mut stream,
        503,
        "Service Unavailable",
        "text/plain; charset=utf-8",
        body,
        &[],
        false,
    );
}

fn handle_connection(mut stream: TcpStream, state: &State) {
    let peer = stream
        .peer_addr()
        .map(|address| address.ip())
        .unwrap_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED));
    let _ = stream.set_read_timeout(Some(REQUEST_TIMEOUT));
    let _ = stream.set_write_timeout(Some(WRITE_TIMEOUT));

    let request = match read_request(&mut stream) {
        Ok(Some(request)) => request,
        Ok(None) => return,
        Err((status, message)) => {
            let body = api_error(&message);
            let _ = write_response(
                &mut stream,
                status,
                status_text(status),
                "application/json; charset=utf-8",
                body.as_bytes(),
                &[],
                false,
            );
            return;
        }
    };

    if !host_allowed(&request.host, state.options.bind) {
        let body = api_error("invalid Host header");
        let _ = write_response(
            &mut stream,
            421,
            "Misdirected Request",
            "application/json; charset=utf-8",
            body.as_bytes(),
            &[],
            request.head,
        );
        return;
    }

    if request.method == "OPTIONS" {
        let extra = cors_headers(&request, state);
        let _ = write_response(
            &mut stream,
            204,
            "No Content",
            "text/plain; charset=utf-8",
            b"",
            &extra,
            request.head,
        );
        return;
    }

    if !matches!(request.method.as_str(), "GET" | "HEAD") {
        let body = api_error("only GET, HEAD and OPTIONS are supported");
        let extra = cors_headers(&request, state);
        let headers = merge_headers(&extra, &[("Allow", "GET, HEAD, OPTIONS")]);
        let _ = write_response(
            &mut stream,
            405,
            "Method Not Allowed",
            "application/json; charset=utf-8",
            body.as_bytes(),
            &headers,
            request.head,
        );
        return;
    }

    let origin = request.headers.get("origin").cloned();
    if let Some(origin) = &origin {
        if !origin_allowed(origin, &request.host, state) {
            let body = api_error("origin is not allowed");
            let _ = write_response(
                &mut stream,
                403,
                "Forbidden",
                "application/json; charset=utf-8",
                body.as_bytes(),
                &[],
                request.head,
            );
            return;
        }
    }
    let extra = cors_headers(&request, state);

    if request.path.starts_with("/api/") && !rate_allowed(state, peer) {
        let body = api_error("rate limit exceeded");
        let headers = merge_headers(&extra, &[("Retry-After", "60")]);
        let _ = write_response(
            &mut stream,
            429,
            "Too Many Requests",
            "application/json; charset=utf-8",
            body.as_bytes(),
            &headers,
            request.head,
        );
        return;
    }

    if requires_auth(&request.path) && !authorized(&request, state) {
        let body = api_error("missing or invalid API token");
        let headers = merge_headers(&extra, &[("WWW-Authenticate", "Token")]);
        let _ = write_response(
            &mut stream,
            401,
            "Unauthorized",
            "application/json; charset=utf-8",
            body.as_bytes(),
            &headers,
            request.head,
        );
        return;
    }

    match dispatch(&request, state) {
        Ok(response) => {
            if state.options.verbose {
                println!(
                    "{} {} {}",
                    request.method,
                    sanitized_path(&request.path),
                    response.status
                );
            }
            let mut headers = extra;
            headers.extend(response.headers);
            let _ = write_response(
                &mut stream,
                response.status,
                status_text(response.status),
                &response.content_type,
                response.body.as_bytes(),
                &headers,
                request.head,
            );
        }
        Err(error) => {
            let body = api_error(&error.message);
            let _ = write_response(
                &mut stream,
                error.status,
                status_text(error.status),
                "application/json; charset=utf-8",
                body.as_bytes(),
                &extra,
                request.head,
            );
        }
    }
}

fn sanitized_path(path: &str) -> String {
    path.split('?')
        .next()
        .unwrap_or(path)
        .chars()
        .filter(|ch| !ch.is_control())
        .take(200)
        .collect()
}

#[derive(Debug)]
struct Request {
    method: String,
    path: String,
    query: HashMap<String, String>,
    headers: HashMap<String, String>,
    host: String,
    head: bool,
}

fn read_request(stream: &mut TcpStream) -> std::result::Result<Option<Request>, (u16, String)> {
    let mut buffer = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    let mut head_end = None;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(count) => {
                buffer.extend_from_slice(&chunk[..count]);
                if buffer.len() > MAX_HEADER_BYTES {
                    return Err((431, "request headers are too large".to_string()));
                }
                if let Some(position) = find_header_end(&buffer) {
                    head_end = Some(position);
                    break;
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Err((408, "request timed out".to_string()));
            }
            Err(_) => return Ok(None),
        }
    }
    let Some(head_end) = head_end else {
        if buffer.is_empty() {
            return Ok(None);
        }
        return Err((400, "incomplete request".to_string()));
    };
    let head = std::str::from_utf8(&buffer[..head_end])
        .map_err(|_| (400, "request is not valid UTF-8".to_string()))?;
    let mut lines = head.split("\r\n");
    let request_line = lines
        .next()
        .ok_or_else(|| (400, "missing request line".to_string()))?;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("").to_ascii_uppercase();
    let target = parts.next().unwrap_or("");
    let version = parts.next().unwrap_or("");
    if method.is_empty() || target.is_empty() || !version.starts_with("HTTP/") {
        return Err((400, "malformed request line".to_string()));
    }
    if target.len() > 2048 {
        return Err((414, "request target is too long".to_string()));
    }
    if target.contains('\r') || target.contains('\n') {
        return Err((400, "malformed request target".to_string()));
    }

    let mut headers = HashMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            return Err((400, "malformed header".to_string()));
        };
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        if name.is_empty() || value.len() > 2048 {
            return Err((400, "invalid header".to_string()));
        }
        headers.insert(name, value);
    }
    let host = headers
        .get("host")
        .cloned()
        .ok_or_else(|| (400, "missing Host header".to_string()))?;
    let (path, query) = split_target(target);
    let head = method == "HEAD";
    Ok(Some(Request {
        method,
        path,
        query,
        headers,
        host,
        head,
    }))
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

fn split_target(target: &str) -> (String, HashMap<String, String>) {
    let (path, query) = match target.split_once('?') {
        Some((path, query)) => (path, query),
        None => (target, ""),
    };
    let path = percent_decode(path);
    let mut values = HashMap::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (key, value) = match pair.split_once('=') {
            Some((key, value)) => (key, value),
            None => (pair, ""),
        };
        let key = percent_decode(key);
        let value = percent_decode(value);
        if !key.is_empty() {
            values.insert(key, value);
        }
    }
    (path, values)
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' if index + 2 < bytes.len() => {
                let high = hex_value(bytes[index + 1]);
                let low = hex_value(bytes[index + 2]);
                if let (Some(high), Some(low)) = (high, low) {
                    output.push((high << 4) | low);
                    index += 3;
                    continue;
                }
                output.push(bytes[index]);
                index += 1;
            }
            b'+' => {
                output.push(b' ');
                index += 1;
            }
            byte => {
                output.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&output).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn host_allowed(host: &str, bind: IpAddr) -> bool {
    if !bind.is_loopback() {
        return true;
    }
    let name = if let Some(rest) = host.strip_prefix('[') {
        rest.split(']').next().unwrap_or(rest)
    } else {
        host.split(':').next().unwrap_or(host)
    };
    matches!(name, "localhost" | "127.0.0.1" | "::1")
}

fn origin_allowed(origin: &str, host: &str, state: &State) -> bool {
    let same = format!("http://{host}");
    if origin == same {
        return true;
    }
    state.options.allow_origin.as_deref() == Some(origin)
}

fn cors_headers(request: &Request, state: &State) -> Vec<(&'static str, String)> {
    let Some(origin) = request.headers.get("origin") else {
        return Vec::new();
    };
    if state.options.allow_origin.as_deref() != Some(origin.as_str()) {
        return Vec::new();
    }
    vec![
        ("Access-Control-Allow-Origin", origin.clone()),
        ("Vary", "Origin".to_string()),
        (
            "Access-Control-Allow-Methods",
            "GET, HEAD, OPTIONS".to_string(),
        ),
        (
            "Access-Control-Allow-Headers",
            "X-API-Token, Content-Type".to_string(),
        ),
        ("Access-Control-Max-Age", "600".to_string()),
    ]
}

fn merge_headers(
    base: &[(&'static str, String)],
    extra: &[(&'static str, &'static str)],
) -> Vec<(&'static str, String)> {
    let mut headers = base.to_vec();
    for (name, value) in extra {
        headers.push((name, value.to_string()));
    }
    headers
}

fn requires_auth(path: &str) -> bool {
    path.starts_with("/api/")
}

fn authorized(request: &Request, state: &State) -> bool {
    let Some(expected) = &state.token else {
        return true;
    };
    if let Some(value) = request.headers.get("x-api-token") {
        if constant_time_eq(value.as_bytes(), expected.as_bytes()) {
            return true;
        }
    }
    if let Some(value) = request.query.get("token") {
        if constant_time_eq(value.as_bytes(), expected.as_bytes()) {
            return true;
        }
    }
    false
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (left, right) in left.iter().zip(right) {
        difference |= left ^ right;
    }
    difference == 0
}

fn rate_allowed(state: &State, peer: IpAddr) -> bool {
    let limit = state.options.rate_limit_per_min;
    if limit == 0 {
        return true;
    }
    let mut rates = state
        .rate
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if rates.len() > 4096 {
        rates.retain(|_, window| window.start.elapsed() < Duration::from_secs(120));
    }
    let window = rates.entry(peer).or_insert(RateWindow {
        start: Instant::now(),
        count: 0,
    });
    if window.start.elapsed() >= Duration::from_secs(60) {
        window.start = Instant::now();
        window.count = 0;
    }
    if window.count >= limit {
        return false;
    }
    window.count += 1;
    true
}

struct Response {
    status: u16,
    content_type: String,
    body: String,
    headers: Vec<(&'static str, String)>,
}

struct HttpError {
    status: u16,
    message: String,
}

impl HttpError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: 400,
            message: message.into(),
        }
    }

    fn not_found() -> Self {
        Self {
            status: 404,
            message: "not found".to_string(),
        }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self {
            status: 500,
            message: message.into(),
        }
    }
}

fn dispatch(request: &Request, state: &State) -> std::result::Result<Response, HttpError> {
    match request.path.as_str() {
        "/" | "/index.html" => Ok(static_response(INDEX_HTML, "text/html; charset=utf-8")),
        "/app.js" => Ok(static_response(APP_JS, "text/javascript; charset=utf-8")),
        "/style.css" => Ok(static_response(STYLE_CSS, "text/css; charset=utf-8")),
        "/favicon.svg" => Ok(static_response(FAVICON, "image/svg+xml")),
        "/healthz" => Ok(Response {
            status: 200,
            content_type: "text/plain; charset=utf-8".to_string(),
            body: "ok\n".to_string(),
            headers: vec![("Cache-Control", "no-store".to_string())],
        }),
        "/api/v1" => Ok(json_response(info_json(state))),
        "/api/v1/report" => {
            let sections = query_sections(request)?;
            let level = query_level(request)?;
            let targets = query_targets(request)?;
            let items = query_items(request, sections)?;
            let report = collect(state, sections, level, &targets, &items)?;
            let body = encode_report(&report, query_flag(request, "compact"))?;
            Ok(json_response(body))
        }
        "/api/v1/metrics" => {
            let report = collect(
                state,
                Sections::ALL,
                Level::Normal,
                &Targets::default(),
                &[],
            )?;
            Ok(Response {
                status: 200,
                content_type: "text/plain; version=0.0.4; charset=utf-8".to_string(),
                body: prometheus(&report),
                headers: vec![("Cache-Control", "no-store".to_string())],
            })
        }
        path if path.starts_with("/api/v1/") => {
            let name = &path["/api/v1/".len()..];
            if name.is_empty() || name.contains('/') {
                return Err(HttpError::not_found());
            }
            let sections = Sections::from_name(name).ok_or_else(HttpError::not_found)?;
            let level = query_level(request)?;
            let targets = query_targets(request)?;
            let items = query_items(request, sections)?;
            let report = collect(state, sections, level, &targets, &items)?;
            Ok(json_response(encode_report(
                &report,
                query_flag(request, "compact"),
            )?))
        }
        _ => Err(HttpError::not_found()),
    }
}

fn static_response(body: &'static str, content_type: &str) -> Response {
    Response {
        status: 200,
        content_type: content_type.to_string(),
        body: body.to_string(),
        headers: vec![("Cache-Control", "no-cache".to_string())],
    }
}

fn encode_report(report: &Report, compact: bool) -> std::result::Result<String, HttpError> {
    if compact {
        serde_json::to_string(report).map_err(|error| HttpError::internal(error.to_string()))
    } else {
        serde_json::to_string_pretty(report).map_err(|error| HttpError::internal(error.to_string()))
    }
}

fn json_response(body: String) -> Response {
    Response {
        status: 200,
        content_type: "application/json; charset=utf-8".to_string(),
        body,
        headers: vec![("Cache-Control", "no-store".to_string())],
    }
}

fn info_json(state: &State) -> String {
    serde_json::json!({
        "name": "my-info",
        "version": env!("CARGO_PKG_VERSION"),
        "schema": mi_core::model::SCHEMA_ID,
        "privacy": match state.options.privacy {
            PrivacyMode::Standard => "standard",
            PrivacyMode::Strict => "strict",
        },
        "revealed": state.options.reveal,
        "endpoints": [
            "/api/v1/report?sections=all&level=normal",
            "/api/v1/report?compact=1",
            "/api/v1/report?items=cpu.usage",
            "/api/v1/app?pid=1234",
            "/api/v1/system",
            "/api/v1/cpu",
            "/api/v1/memory",
            "/api/v1/gpu",
            "/api/v1/disk",
            "/api/v1/network",
            "/api/v1/display",
            "/api/v1/sensor",
            "/api/v1/battery",
            "/api/v1/device",
            "/api/v1/driver",
            "/api/v1/app",
            "/api/v1/problem",
            "/api/v1/health",
            "/api/v1/metrics",
            "/healthz"
        ]
    })
    .to_string()
}

fn query_sections(request: &Request) -> std::result::Result<Sections, HttpError> {
    match request.query.get("sections") {
        None => Ok(Sections::ALL),
        Some(value) if value.trim().is_empty() => Ok(Sections::ALL),
        Some(value) => Sections::parse_list(value).map_err(HttpError::bad_request),
    }
}

fn query_targets(request: &Request) -> std::result::Result<Targets, HttpError> {
    let mut targets = Targets::default();
    if let Some(value) = request.query.get("pid") {
        for part in value.split(',') {
            let pid = part
                .trim()
                .parse::<u32>()
                .map_err(|_| HttpError::bad_request(format!("invalid pid '{part}'")))?;
            if pid == 0 {
                return Err(HttpError::bad_request("pid must be greater than zero"));
            }
            targets.push_pid(pid);
        }
    }
    for (name, slot) in [
        ("process", &mut targets.processes),
        ("window", &mut targets.windows),
        ("application", &mut targets.applications),
    ] {
        if let Some(value) = request.query.get(name) {
            if value.trim().is_empty() {
                return Err(HttpError::bad_request(format!("empty {name}")));
            }
            slot.push(value.clone());
        }
    }
    Ok(targets)
}

fn query_items(
    request: &Request,
    sections: Sections,
) -> std::result::Result<Vec<String>, HttpError> {
    let raw = request
        .query
        .get("items")
        .or_else(|| request.query.get("item"));
    let Some(raw) = raw else {
        return Ok(Vec::new());
    };
    if raw.trim().is_empty() {
        return Ok(Vec::new());
    }
    let values: Vec<String> = raw
        .split(',')
        .map(|value| value.trim().to_string())
        .collect();
    let resolved = items::resolve_many(&values, sections).map_err(HttpError::bad_request)?;
    Ok(resolved.into_iter().map(items::qualified).collect())
}

fn query_level(request: &Request) -> std::result::Result<Level, HttpError> {
    match request.query.get("level") {
        None => Ok(Level::Normal),
        Some(value) => Level::from_name(value)
            .ok_or_else(|| HttpError::bad_request(format!("unknown level '{value}'"))),
    }
}

fn query_flag(request: &Request, name: &str) -> bool {
    matches!(
        request.query.get(name).map(String::as_str),
        Some("1" | "true" | "yes")
    )
}

fn collect(
    state: &State,
    sections: Sections,
    level: Level,
    query_targets: &Targets,
    query_items: &[String],
) -> std::result::Result<Report, HttpError> {
    let mut targets = state.options.targets.clone();
    targets.merge(query_targets);
    let key = format!("{}:{}", sections.letters(), level.name());
    if targets.is_empty() && query_items.is_empty() && state.options.cache_ttl_ms > 0 {
        let cache = state
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((at, report)) = cache.entries.get(&key) {
            if at.elapsed() < Duration::from_millis(state.options.cache_ttl_ms) {
                let mut report = report.clone();
                report.level = level.name().to_string();
                report.sections = sections.names().into_iter().map(str::to_string).collect();
                return Ok(report);
            }
        }
    }

    let request = CollectRequest::new(sections)
        .with_level(level)
        .with_privacy(Privacy {
            mode: state.options.privacy,
            reveal: state.options.reveal,
        });
    let mut request = request;
    request.cpu_sample_ms = state.options.cpu_sample_ms;
    request.device_limit = state.options.device_limit;
    request.targets = targets.clone();
    request.items = query_items.to_vec();
    let mut report = Engine::collect(&request);
    report.level = level.name().to_string();
    report.sections = sections.names().into_iter().map(str::to_string).collect();

    if targets.is_empty() && query_items.is_empty() && state.options.cache_ttl_ms > 0 {
        let mut cache = state
            .cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if cache.entries.len() > 64 {
            cache.entries.clear();
        }
        cache.entries.insert(key, (Instant::now(), report.clone()));
    }
    Ok(report)
}

fn prometheus(report: &Report) -> String {
    let mut output = String::new();
    output.push_str("# HELP mi_up my-info is running\n# TYPE mi_up gauge\nmi_up 1\n");
    if let Some(cpu) = &report.cpu {
        output.push_str(&format!(
            "# TYPE mi_cpu_logical_cores gauge\nmi_cpu_logical_cores {}\n",
            cpu.logical_cores
        ));
        if let Some(usage) = cpu.usage_percent {
            output.push_str(&format!(
                "# TYPE mi_cpu_usage_percent gauge\nmi_cpu_usage_percent {usage:.2}\n"
            ));
        }
    }
    if let Some(memory) = &report.memory {
        output.push_str(&format!(
            "# TYPE mi_memory_total_bytes gauge\nmi_memory_total_bytes {}\n# TYPE mi_memory_available_bytes gauge\nmi_memory_available_bytes {}\n",
            memory.total_bytes, memory.available_bytes
        ));
    }
    for disk in &report.disks {
        for mount in &disk.mountpoints {
            let mount_label = escape_label(&mount.mount_point);
            if let Some(free) = mount.free_bytes {
                output.push_str(&format!(
                    "mi_disk_free_bytes{{disk=\"{}\",mount=\"{}\"}} {}\n",
                    escape_label(&disk.name),
                    mount_label,
                    free
                ));
            }
            if let Some(percent) = mount.percent_used {
                output.push_str(&format!(
                    "mi_disk_used_percent{{disk=\"{}\",mount=\"{}\"}} {:.2}\n",
                    escape_label(&disk.name),
                    mount_label,
                    percent
                ));
            }
        }
    }
    for battery in report
        .battery
        .iter()
        .flat_map(|battery| battery.devices.iter())
    {
        if let Some(capacity) = battery.capacity_percent {
            output.push_str(&format!(
                "mi_battery_percent{{device=\"{}\"}} {:.2}\n",
                escape_label(&battery.name),
                capacity
            ));
        }
    }
    let mut warnings = 0;
    let mut criticals = 0;
    for problem in &report.problems {
        match problem.severity.as_str() {
            severity::WARNING => warnings += 1,
            severity::CRITICAL => criticals += 1,
            _ => {}
        }
    }
    output.push_str(&format!(
        "# TYPE mi_problem_count gauge\nmi_problem_count{{severity=\"warning\"}} {warnings}\nmi_problem_count{{severity=\"critical\"}} {criticals}\n"
    ));
    if let Some(health) = &report.health {
        output.push_str(&format!(
            "mi_health_status{{status=\"{}\"}} 1\n",
            escape_label(&health.status)
        ));
    }
    for sensor in &report.sensors {
        if sensor.kind == "temperature" {
            output.push_str(&format!(
                "mi_temperature_celsius{{chip=\"{}\",sensor=\"{}\"}} {:.2}\n",
                escape_label(sensor.chip.as_deref().unwrap_or("")),
                escape_label(&sensor.name),
                sensor.value
            ));
        }
    }
    output
}

fn escape_label(value: &str) -> String {
    let value: String = value
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}

fn write_response(
    stream: &mut TcpStream,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
    extra: &[(&'static str, String)],
    head: bool,
) -> std::io::Result<()> {
    let mut header = String::new();
    header.push_str(&format!("HTTP/1.1 {status} {reason}\r\n"));
    header.push_str(&format!("Content-Type: {content_type}\r\n"));
    header.push_str(&format!("Content-Length: {}\r\n", body.len()));
    header.push_str("Connection: close\r\n");
    header.push_str("X-Content-Type-Options: nosniff\r\n");
    header.push_str("Referrer-Policy: no-referrer\r\n");
    header.push_str("X-Frame-Options: DENY\r\n");
    header.push_str("Permissions-Policy: geolocation=(), camera=(), microphone=()\r\n");
    header.push_str("Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'\r\n");
    header.push_str("Cross-Origin-Resource-Policy: same-origin\r\n");
    header.push_str("Cross-Origin-Opener-Policy: same-origin\r\n");
    for (name, value) in extra {
        header.push_str(name);
        header.push_str(": ");
        header.push_str(value);
        header.push_str("\r\n");
    }
    header.push_str("\r\n");
    stream.write_all(header.as_bytes())?;
    if !head {
        stream.write_all(body)?;
    }
    let _ = stream.flush();
    Ok(())
}

fn status_text(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        408 => "Request Timeout",
        414 => "URI Too Long",
        421 => "Misdirected Request",
        429 => "Too Many Requests",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Error",
    }
}

fn api_error(message: &str) -> String {
    serde_json::json!({ "error": message }).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv6Addr;

    #[test]
    fn decodes_percent_and_plus() {
        assert_eq!(percent_decode("a%20b+c"), "a b c");
        assert_eq!(percent_decode("%2Fapi"), "/api");
        assert_eq!(percent_decode("bad%"), "bad%");
    }

    #[test]
    fn parses_query() {
        let (path, query) = split_target("/api/v1/report?sections=cpu%2Cmemory&compact=1");
        assert_eq!(path, "/api/v1/report");
        assert_eq!(
            query.get("sections").map(String::as_str),
            Some("cpu,memory")
        );
        assert!(query.contains_key("compact"));
    }

    #[test]
    fn authenticates_in_constant_time() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secreu"));
        assert!(!constant_time_eq(b"secret", b"secret "));
    }

    #[test]
    fn loopback_hosts_only() {
        assert!(host_allowed(
            "127.0.0.1:8787",
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        ));
        assert!(host_allowed(
            "localhost:8787",
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        ));
        assert!(host_allowed("[::1]:8787", IpAddr::V6(Ipv6Addr::LOCALHOST)));
        assert!(!host_allowed(
            "evil.example:8787",
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        ));
        assert!(host_allowed(
            "anything:8787",
            IpAddr::V4(Ipv4Addr::UNSPECIFIED)
        ));
    }
}
