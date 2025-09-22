use serde::Deserialize;
use std::fs;
use tokio::time::{sleep, Duration};
use tokio::task;
use std::process::Command;
use futures::future;

#[derive(Debug, Deserialize, Clone)]
struct Target {
    url: String, // Adresse (oder Website-URL oder IP/Domain für Ping)
    interval: u64, // Intervall in Sekunden prüfen
}

// Prüfen, ob der String eine HTTP/HTTPS-URL ist
fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

// Verfügbarkeit der Website per HTTP prüfen
async fn check_http(url: &str) -> bool {
    match reqwest::get(url).await {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

// Verfügbarkeit der Website per Ping prüfen (für IPs oder Domänen)
async fn check_ping(host: &str) -> bool {
    let host = host.to_string();

    // Ping in einem separaten Thread ausführen, um die asynchrone Schleife nicht zu blockieren.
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

// Startet eine endlose Überprüfung eines Targets
async fn run_checker(target: Target) {
    loop {
        let ok = if is_http_url(&target.url) {
            check_http(&target.url).await // HTTP prüfen
        } else {
            check_ping(&target.url).await // Ping prüfen
        };

        if ok {
            println!("[OK] {} is online", target.url);
        } else {
            eprintln!("[ERROR] {} seems to be offline", target.url);
        }

        // Vor der nächsten Prüfung warten
        sleep(Duration::from_secs(target.interval)).await;
    }
}
#[tokio::main]
async fn main() {
    // Konfiguration aus der Datei config.json lesen
    let data = fs::read_to_string("config.json").expect("Failed to read config.json");

    // JSON analysieren
    let cfg: serde_json::Value = serde_json::from_str(&data).expect("Invalid config file");

    // Liste der Ziele abrufen
    let targets: Vec<Target> = serde_json::from_value(cfg["targets"].clone()).expect("Invalid targets");

    // Führt die Überprüfung für jede Website parallel aus
    let mut handles = vec![];
    for target in targets {
        handles.push(tokio::spawn(run_checker(target)));
    }

    // Auf alle Aufgaben warten (im Wesentlichen unendlich)
    future::join_all(handles).await;
}