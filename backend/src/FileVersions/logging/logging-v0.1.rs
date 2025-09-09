use std::fs::OpenOptions;
use std::io::Write;
use chrono::Local;

pub fn log_error(message: &str) {
    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("error_log.txt")
    {
        let _ = writeln!(file, "[{}] {}", timestamp, message);
    }

    // Optional: still log to stderr
    eprintln!("[{}] {}", timestamp, message);
}
