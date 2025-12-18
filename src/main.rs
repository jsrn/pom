use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write, Read};
use std::process::Command;
use std::thread;
use std::time::Duration;
use std::time::SystemTime;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

// ANSI escape codes
const CLEAR_SCREEN: &str = "\x1B[2J";
const HIDE_CURSOR: &str = "\x1B[?25l";
const SHOW_CURSOR: &str = "\x1B[?25h";

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <description>", args[0]);
        eprintln!("Example: {} \"Working on project X\"", args[0]);
        std::process::exit(1);
    }
    
    let description = &args[1];
    let seconds: u64 = 25 * 60; // 25 minutes hard-coded
    let start_time = SystemTime::now();
    
    countdown(seconds, Some(description), start_time);
}

fn countdown(seconds: u64, description: Option<&str>, start_time: SystemTime) {
    // Hide cursor and clear screen
    print!("{}{}", HIDE_CURSOR, CLEAR_SCREEN);
    io::stdout().flush().unwrap();
    
    // Set terminal to raw mode for non-blocking input
    let _raw_mode = RawMode::enable();
    
    let (term_width, term_height) = get_terminal_size();
    let should_stop = Arc::new(AtomicBool::new(false));
    let should_stop_clone = should_stop.clone();
    
    // Spawn a thread to listen for 'E' key press
    thread::spawn(move || {
        let mut buffer = [0u8; 1];
        while !should_stop_clone.load(Ordering::Relaxed) {
            if io::stdin().read(&mut buffer).is_ok() {
                if buffer[0] == b'e' || buffer[0] == b'E' {
                    should_stop_clone.store(true, Ordering::Relaxed);
                    break;
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
    });
    
    let mut elapsed = 0u64;
    
    for i in (1..=seconds).rev() {
        if should_stop.load(Ordering::Relaxed) {
            elapsed = seconds - i;
            break;
        }
        
        // Move cursor to home position (1,1) instead of clearing screen
        print!("\x1B[H");
        
        // Display description if provided (above the timer)
        if let Some(desc) = description {
            let desc_row = (term_height / 2).saturating_sub(3);
            let desc_col = (term_width.saturating_sub(desc.len())) / 2;
            print!("\x1B[{};{}H{}", desc_row, desc_col, desc);
        }
        
        // Format time as MM:SS
        let minutes = i / 60;
        let secs = i % 60;
        let text = format!("{:02}:{:02}", minutes, secs);
        let row = term_height / 2;
        let col = (term_width.saturating_sub(text.len())) / 2;
        
        // Move cursor to center and print
        print!("\x1B[{};{}H{}", row, col, text);
        
        // Display "Press E to end" below timer
        let help_text = "Press E to end";
        let help_row = (term_height / 2) + 2;
        let help_col = (term_width.saturating_sub(help_text.len())) / 2;
        print!("\x1B[{};{}H{}", help_row, help_col, help_text);
        
        io::stdout().flush().unwrap();
        
        thread::sleep(Duration::from_secs(1));
        elapsed += 1;
    }
    
    // If timer completed naturally
    if !should_stop.load(Ordering::Relaxed) {
        elapsed = seconds;
    }
    
    // Move to home position
    print!("\x1B[H");
    
    // Show description one last time if provided
    if let Some(desc) = description {
        let desc_row = (term_height / 2).saturating_sub(2);
        let desc_col = (term_width.saturating_sub(desc.len())) / 2;
        print!("\x1B[{};{}H{}", desc_row, desc_col, desc);
    }
    
    let text = "✓ Complete!";
    let row = term_height / 2;
    let col = (term_width.saturating_sub(text.len())) / 2;
    print!("\x1B[{};{}H{}", row, col, text);
    io::stdout().flush().unwrap();
    
    // Show cursor again
    print!("{}", SHOW_CURSOR);
    io::stdout().flush().unwrap();
    
    // Log to file if description provided
    if let Some(desc) = description {
        log_pomodoro(desc, start_time, elapsed);
    }
    
    // Play chime sound
    play_chime();
    
    // Wait a moment before exiting
    thread::sleep(Duration::from_secs(2));
}

fn get_terminal_size() -> (usize, usize) {
    // Use tput command on macOS to get terminal dimensions
    let width = Command::new("tput")
        .arg("cols")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(80);
    
    let height = Command::new("tput")
        .arg("lines")
        .output()
        .ok()
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(24);
    
    (width, height)
}

fn play_chime() {
    match Command::new("say")
        .arg("-v")
        .arg("good news")
        .arg("yo")
        .spawn()
    {
        Ok(mut child) => {
            // Wait for the command to complete
            match child.wait() {
                Ok(_) => {},
                Err(e) => eprintln!("Error waiting for say command: {}", e),
            }
        }
        Err(e) => eprintln!("Error executing say command: {}", e),
    }
}

fn log_pomodoro(description: &str, start_time: SystemTime, elapsed_seconds: u64) {
    let datetime = format_datetime(start_time);
    let duration_minutes = elapsed_seconds / 60;
    let duration_secs = elapsed_seconds % 60;
    let duration_str = if duration_secs > 0 {
        format!("{}m {}s", duration_minutes, duration_secs)
    } else {
        format!("{}m", duration_minutes)
    };
    let log_entry = format!("{} - {} ({})\n", datetime, description, duration_str);
    
    match OpenOptions::new()
        .create(true)
        .append(true)
        .open("pomodoros.log")
    {
        Ok(mut file) => {
            if let Err(e) = file.write_all(log_entry.as_bytes()) {
                eprintln!("Error writing to pomodoros.log: {}", e);
            }
        }
        Err(e) => eprintln!("Error opening pomodoros.log: {}", e),
    }
}

fn format_datetime(time: SystemTime) -> String {
    // Use the date command on macOS to format the timestamp
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(duration) => {
            let timestamp = duration.as_secs().to_string();
            Command::new("date")
                .arg("-r")
                .arg(&timestamp)
                .arg("+%Y-%m-%d %H:%M:%S")
                .output()
                .ok()
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .map(|s| s.trim().to_string())
                .unwrap_or_else(|| "Unknown time".to_string())
        }
        Err(_) => "Unknown time".to_string(),
    }
}

// Helper struct to manage terminal raw mode
struct RawMode {
    was_enabled: bool,
}

impl RawMode {
    fn enable() -> Self {
        // Check if stdin is a terminal before attempting to change settings
        let is_tty = Command::new("test")
            .arg("-t")
            .arg("0")
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        
        if is_tty {
            // Enable raw mode using stty
            Command::new("stty")
                .arg("-icanon")
                .arg("-echo")
                .arg("min")
                .arg("0")
                .status()
                .ok();
            RawMode { was_enabled: true }
        } else {
            RawMode { was_enabled: false }
        }
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        if self.was_enabled {
            // Restore normal mode when dropped
            Command::new("stty")
                .arg("icanon")
                .arg("echo")
                .status()
                .ok();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_countdown_completes() {
        // Test with a very short countdown
        let start_time = SystemTime::now();
        countdown(1, None, start_time);
        assert!(true);
    }
}