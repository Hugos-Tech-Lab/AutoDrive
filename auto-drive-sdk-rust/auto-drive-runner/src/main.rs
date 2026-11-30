use auto_drive_cli::{RunnerConfig, run, tokio};
use std::process;

#[tokio::main]
async fn main() {
    let config = RunnerConfig::from_env_args();

    if let Err(e) = run(config).await {
        eprintln!("\x1b[31m[ERROR]\x1b[0m {e}");
        process::exit(1);
    }
}
