use std::env;
use std::process::Command;
use std::thread;
use std::time::Duration;

fn is_http_url(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

fn check_http(url: &str) -> bool {
    match reqwest::blocking::get(url) {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

fn check_ping(host: &str) -> bool {
    let output = if cfg!(target_os = "windows") {
        Command::new("ping")
            .args(["-n", "1", host])
            .output()
    } else {
        Command::new("ping")
            .args(["-c", "1", host])
            .output()
    };

    match output {
        Ok(o) => o.status.success(),
        Err(_) => false,
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        eprintln!("Usage: {} <url> <interval_seconds>", args[0]);
        std::process::exit(1);
    }

    let url = &args[1];
    let interval: u64 = args[2].parse().expect("Interval must be a number");

    println!("Starting uptime checker for: {} (every {}s)", url, interval);

    loop {
        let ok = if is_http_url(url) {
            check_http(url)
        } else {
            check_ping(url)
        };

        if ok {
            println!("[OK] {} is online", url);
        } else {
            eprintln!("[ERROR] {} seems to be offline", url);
        }

        thread::sleep(Duration::from_secs(interval));
    }
}
