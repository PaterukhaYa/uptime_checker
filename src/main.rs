use serde::Deserialize;
use std::fs;
use tokio::time::{sleep, Duration};
use tokio::task;
use std::process::Command;
use futures::future;

#[derive(Debug, Deserialize, Clone)]
struct Target {
    url: String,
    interval: u64,
}

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

async fn check_http(url: &str) -> bool {
    match reqwest::get(url).await {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

async fn check_ping(host: &str) -> bool {
    let host = host.to_string();
    task::spawn_blocking(move || {
        let output = if cfg!(target_os = "windows") {
            Command::new("ping")
                .args(["-n", "1", &host])
                .output()
        } else {
            Command::new("ping")
                .args(["-c", "1", &host])
                .output()
        };

    match output {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
})
.await
.unwrap_or(false)
}
async fn run_checker(target: Target) {
    loop {
        let ok = if is_http_url(&target.url) {
            check_http(&target.url).await
        } else {
            check_ping(&target.url).await
        };

        if ok {
            println!("[OK] {} is online", target.url);
        } else {
            eprintln!("[ERROR] {} seems to be offline", target.url);
        }

        sleep(Duration::from_secs(target.interval)).await;
    }
}
#[tokio::main]
async fn main() {
    // Читаем конфиг
    let data = fs::read_to_string("config.json").expect("Failed to read config.json");
    let cfg: serde_json::Value = serde_json::from_str(&data).expect("Invalid config file");
    let targets: Vec<Target> = serde_json::from_value(cfg["targets"].clone()).expect("Invalid targets");

    // Запускаем проверку для каждого сайта параллельно
    let mut handles = vec![];
    for target in targets {
        handles.push(tokio::spawn(run_checker(target)));
    }

    // Ждём все задачи (фактически вечный цикл)
    future::join_all(handles).await;
}