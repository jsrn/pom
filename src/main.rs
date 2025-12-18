use std::env;
use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

// ANSI escape codes
const CLEAR_SCREEN: &str = "\x1B[2J";
const HIDE_CURSOR: &str = "\x1B[?25l";
const SHOW_CURSOR: &str = "\x1B[?25h";

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <seconds>", args[0]);
        eprintln!("Example: {} 10", args[0]);
        std::process::exit(1);
    }
    
    let seconds: u64 = match args[1].parse() {
        Ok(n) => n,
        Err(_) => {
            eprintln!("Error: Please provide a valid number of seconds");
            std::process::exit(1);
        }
    };
    
    countdown(seconds);
}

fn countdown(seconds: u64) {
    // Hide cursor and clear screen
    print!("{}{}", HIDE_CURSOR, CLEAR_SCREEN);
    io::stdout().flush().unwrap();
    
    let (term_width, term_height) = get_terminal_size();
    
    for i in (1..=seconds).rev() {
        // Clear screen
        print!("{}", CLEAR_SCREEN);
        
        // Calculate center position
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
    let text = "✓ Complete!";
    let row = term_height / 2;
    let col = (term_width.saturating_sub(text.len())) / 2;
    print!("\x1B[{};{}H{}", row, col, text);
    io::stdout().flush().unwrap();
    
    // Show cursor again
    print!("{}", SHOW_CURSOR);
    io::stdout().flush().unwrap();
    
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
                Ok(_) => println!("🔔 Chime played!"),
                Err(e) => eprintln!("Error waiting for say command: {}", e),
            }
        }
        Err(e) => eprintln!("Error executing say command: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_countdown_completes() {
        // Test with a very short countdown
        countdown(1);
        assert!(true);
    }
}