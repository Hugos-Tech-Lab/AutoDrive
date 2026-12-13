use futures_util::StreamExt;
use reqwest::multipart;
use serde_json::Value;
use std::env;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::Arc;
use std::time::SystemTime;
pub use tokio;
use tokio::sync::Mutex;

// ANSI color codes
const RESET: &str = "\x1b[0m";
const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";
const GRAY: &str = "\x1b[90m";

pub const DEFAULT_BASE_URL: &str = "https://cloud-autodrive.hugostechlab.com/autoscript";
pub const LOCAL_BASE_URL: &str = "http://localhost:3030/autoscript";

/// Configuration options for running a WASM module on the AutoDrive cloud runner.
pub struct RunnerConfig {
    pub base_url: String,
    pub wasm_path: Option<PathBuf>,
    pub args: Vec<String>,
    pub auth_token: Option<String>,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            wasm_path: None,
            args: Vec::new(),
            auth_token: None,
        }
    }
}

impl RunnerConfig {
    /// Parses CLI arguments directly from `std::env::args()` (matching Cargo's runner invocation).
    pub fn from_env_args() -> Self {
        let mut args: Vec<String> = env::args().skip(1).collect();
        dbg!(&args);

        let mut base_url = DEFAULT_BASE_URL.to_string();
        if let Some(pos) = args.iter().position(|arg| arg == "--local") {
            base_url = LOCAL_BASE_URL.to_string();
            args.remove(pos);
        }

        let mut wasm_path = None;
        if let Some(first) = args.first() {
            let potential_path = PathBuf::from(first.replace('\\', "/"));
            if potential_path.is_file() {
                wasm_path = Some(potential_path);
                args.remove(0);
            }
        }

        Self {
            base_url,
            wasm_path,
            args,
            ..Default::default()
        }
    }
}

/// Uploads and executes the WASM file on the cloud runner, streaming logs to stdout.
pub async fn run(config: RunnerConfig) -> Result<(), Box<dyn Error>> {
    let base_url = config.base_url.trim_end_matches('/');
    println!("{GREEN}[INFO]{RESET} Endpoint: {base_url}");

    // --- Authentication Requirement ---
    let auth_token = match config.auth_token.or_else(load_auth_token) {
        Some(token) => token,
        None => {
            let current_dir = env::current_dir().unwrap_or_default().display().to_string();
            let exe_dir = env::current_exe()
                .unwrap_or_default()
                .parent()
                .unwrap_or(Path::new(""))
                .display()
                .to_string();

            eprintln!("{RED}[ERROR]{RESET} Authentication token could not be loaded.\n");
            eprintln!("Please provide a valid .env file to authenticate.");
            eprintln!("----------------------------------------------------");
            eprintln!("1. Create a file named exactly '.env' in one of these locations:");
            eprintln!("   - Current directory : {current_dir}");
            eprintln!("   - Executable dir    : {exe_dir}\n");
            eprintln!("2. Add your token to the file like this:");
            eprintln!("   AUTH_TOKEN=your_secure_token_here");
            eprintln!("----------------------------------------------------");
            return Err("Missing AUTH_TOKEN".into());
        }
    };

    println!("{GREEN}[INFO]{RESET} Authentication token loaded successfully.");

    // --- Resolve WASM Path ---
    let wasm_file = match config.wasm_path.or_else(find_latest_wasm) {
        Some(path) if path.exists() => path,
        _ => return Err("WASM file not found".into()),
    };

    let args_string = config.args.join(" ");

    println!("{GREEN}[INFO]{RESET} Running: {}", wasm_file.display());
    if !args_string.is_empty() {
        println!("{GREEN}[INFO]{RESET} Arguments passed: {args_string}");
    }
    println!("{GREEN}[INFO]{RESET} Sending run wasm request to the cloud...");

    // Shared state for the run_uuid (so the cancellation task can access it)
    let run_uuid: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    // --- Setup Cancellation Handler (Ctrl+C) ---
    let cancel_handle =
        setup_ctrl_c_handler(run_uuid.clone(), auth_token.clone(), base_url.to_string());

    // --- Read File and Prepare Request ---
    let wasm_bytes = fs::read(&wasm_file)?;
    let file_name = wasm_file
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();

    let file_part = multipart::Part::bytes(wasm_bytes)
        .file_name(file_name)
        .mime_str("application/wasm")?;

    let form = multipart::Form::new()
        .part("file", file_part)
        .text("args", args_string);

    let client = reqwest::Client::new();
    let response = client
        .post(format!("{base_url}/enqueue"))
        .header("Authorization", format!("Bearer {auth_token}"))
        .multipart(form)
        .send()
        .await?;

    if !response.status().is_success() {
        cancel_handle.abort();
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Server error HTTP {status}: {body}").into());
    }

    // --- Process Server-Sent Events (SSE) Stream ---
    let mut stream = response.bytes_stream();
    let mut buffer = String::new();

    while let Some(chunk) = stream.next().await {
        match chunk {
            Ok(bytes) => {
                buffer.push_str(&String::from_utf8_lossy(&bytes));

                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].to_string();
                    buffer = buffer[pos + 1..].to_string();
                    let line = line.trim_end_matches('\r');

                    process_sse_line(line, &run_uuid).await;
                }
            }
            Err(e) => {
                cancel_handle.abort();
                return Err(format!("Stream error: {e}").into());
            }
        }
    }

    cancel_handle.abort();
    Ok(())
}

async fn process_sse_line(line: &str, run_uuid: &Arc<Mutex<Option<String>>>) {
    if line.starts_with("event:") || line.is_empty() {
        return;
    }

    if let Some(rest) = line.strip_prefix("data:") {
        let data = rest.trim_start();

        if data.contains("\"run_uuid\"") {
            if let Ok(parsed) = serde_json::from_str::<Value>(data) {
                if let Some(uuid) = parsed.get("run_uuid").and_then(|v| v.as_str()) {
                    let mut lock = run_uuid.lock().await;
                    *lock = Some(uuid.to_string());
                    println!("{GREEN}[INFO]{RESET} Assigned run UUID: {uuid}");
                    return;
                }
            }
        }

        let colored = if data.starts_with("[ERROR]") {
            data.replacen("[ERROR]", &format!("{RED}[ERROR]{RESET}"), 1)
        } else if data.starts_with("[WARN]") {
            data.replacen("[WARN]", &format!("{YELLOW}[WARN]{RESET}"), 1)
        } else if data.starts_with("[INFO]") {
            data.replacen("[INFO]", &format!("{GREEN}[INFO]{RESET}"), 1)
        } else if data.starts_with("[DEBUG]") {
            data.replacen("[DEBUG]", &format!("{GRAY}[DEBUG]{RESET}"), 1)
        } else {
            data.to_string()
        };

        println!("{colored}");
    } else {
        println!("{RED}[SERVER ERROR]{RESET} {line}");
    }
}

pub fn load_auth_token() -> Option<String> {
    let mut check_paths = vec![PathBuf::from(".env")];

    if let Ok(exe_path) = env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            check_paths.push(parent.join(".env"));
        }
    }

    for path in check_paths {
        if let Ok(content) = fs::read_to_string(&path) {
            for line in content.lines() {
                if let Some(raw_token) = line.strip_prefix("AUTH_TOKEN=") {
                    let token = raw_token.trim();
                    return Some(
                        token
                            .trim_matches(|c| c == '"' || c == '\'' || c == '\r')
                            .to_string(),
                    );
                }
            }
        }
    }
    None
}

pub fn find_latest_wasm() -> Option<PathBuf> {
    let search_dirs = [
        "target/wasm32-unknown-unknown/release",
        "target/wasm32-unknown-unknown/debug",
    ];

    let mut latest_path = None;
    let mut latest_time = SystemTime::UNIX_EPOCH;

    for dir in search_dirs {
        let path = Path::new(dir);
        if !path.exists() {
            continue;
        }

        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file() && p.extension().and_then(|s| s.to_str()) == Some("wasm") {
                    if let Ok(metadata) = entry.metadata() {
                        if let Ok(modified) = metadata.modified() {
                            if modified > latest_time {
                                latest_time = modified;
                                latest_path = Some(p);
                            }
                        }
                    }
                }
            }
        }
    }

    latest_path
}

fn setup_ctrl_c_handler(
    run_uuid: Arc<Mutex<Option<String>>>,
    auth_token: String,
    base_url: String,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let _ = tokio::signal::ctrl_c().await;
        println!("\n{YELLOW}[WARN]{RESET} Cancelling.");

        let client = reqwest::Client::new();
        let uuid = run_uuid.lock().await.clone();

        let req = client
            .post(format!("{base_url}/cancel"))
            .header("Authorization", format!("Bearer {auth_token}"));

        let res = if let Some(id) = uuid {
            println!("{GREEN}[INFO]{RESET} Sending cancel for run: {id}");
            req.json(&serde_json::json!({ "run_uuid": id }))
                .send()
                .await
        } else {
            println!("{GREEN}[INFO]{RESET} No run_uuid received yet, sending general cancel.");
            req.send().await
        };

        if let Err(e) = res {
            println!("{YELLOW}[WARN]{RESET} Warning: cancel request failed: {e}");
        } else if let Ok(r) = res {
            if !r.status().is_success() {
                println!(
                    "{YELLOW}[WARN]{RESET} Warning: cancel request returned status: {}",
                    r.status()
                );
            }
        }

        println!();
        process::exit(130);
    })
}
