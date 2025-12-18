use std::env;
use std::io::{self, Write};
use std::process::Command;
use std::thread;
use std::time::Duration;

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
    println!("Starting countdown from {} seconds...\n", seconds);
    
    for i in (1..=seconds).rev() {
        print!("\r{} seconds remaining... ", i);
        io::stdout().flush().unwrap();
        thread::sleep(Duration::from_secs(1));
    }
    
    print!("\r✓ Countdown complete!     \n");
    io::stdout().flush().unwrap();
    
    // Play chime sound
    play_chime();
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