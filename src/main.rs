use std::env;
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;
use std::time::SystemTime;

// ANSI escape codes
const CLEAR_SCREEN: &str = "\x1B[2J";
const HIDE_CURSOR: &str = "\x1B[?25l";
const SHOW_CURSOR: &str = "\x1B[?25h";

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <seconds> [description]", args[0]);
        eprintln!("Example: {} 10", args[0]);
        eprintln!("Example: {} 1500 \"Working on project X\"", args[0]);
        std::process::exit(1);
    }
    
    let seconds: u64 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: Please provide a valid number of seconds");
            std::process::exit(1);
        }
    };
    
    let description = args.get(2).map(|s| s.as_str());
    let start_time = SystemTime::now();
    
    countdown(seconds, description, start_time);
}

fn countdown(seconds: u64, description: Option<&str>, start_time: SystemTime) {
    // Hide cursor and clear screen
    print!("{}{}", HIDE_CURSOR, CLEAR_SCREEN);
    io::stdout().flush().unwrap();
    
    let (term_width, term_height) = get_terminal_size();
    
    for i in (1..=seconds).rev() {
        // Clear screen
        print!("{}", CLEAR_SCREEN);
        
        // Display description if provided (above the timer)
        if let Some(desc) = description {
            let desc_row = (term_height / 2).saturating_sub(2);
            let desc_col = (term_width.saturating_sub(desc.len())) / 2;
            print!("\x1B[{};{}H{}", desc_row, desc_col, desc);
        }
        
        // Calculate center position for timer
        let text = format!("{}", i);
        let row = term_height / 2;
        let col = (term_width.saturating_sub(text.len())) / 2;
        
        // Move cursor to center and print
        print!("\x1B[{};{}H{}", row, col, text);
        io::stdout().flush().unwrap();
        
        thread::sleep(Duration::from_secs(1));
    }
    
    // Display completion message
    print!("{}", CLEAR_SCREEN);
    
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
        log_pomodoro(desc, start_time);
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
                Err(e) => eprintln!("Error waiting for say command: {}", e),
            }
        }
        Err(e) => eprintln!("Error executing say command: {}", e),
    }
}

fn log_pomodoro(description: &str, start_time: SystemTime) {
    let datetime = format_datetime(start_time);
    let log_entry = format!("{} - {}\n", datetime, description);
    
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