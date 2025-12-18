use std::env;
use std::io::{self, Write};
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_countdown_completes() {
        // Test with a very short countdown
        countdown(1);
        // If we get here without panicking, the test passes
        assert!(true);
    }
}
