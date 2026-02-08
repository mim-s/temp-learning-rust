// this is like an example of the book

use std::io;
use std::io::Write;
use std::process;

fn print_mind(min: u64, max: u64, low: u64, high: u64) {
    print!("(-'s mind: ");
    print!("{}", "-".repeat((low - min) as usize));
    print!("{}", "=".repeat((high - low + 1) as usize));
    println!("{})", "-".repeat((max - high) as usize));
}
fn print_flush(text: &str) {
    print!("{text}");
    io::stdout().flush().unwrap();
}
fn my_readline(prompt: &str) -> String {
    print_flush(prompt);
    let mut inp = String::new();
    match io::stdin().read_line(&mut inp) {
        Ok(0) => process::exit(0),
        Err(_) => process::exit(1),
        _ => inp,
    }
}
fn read_yn(prompt: &str) -> bool {
    loop {
        match my_readline(prompt).trim().to_ascii_lowercase().as_str() {
            "y" => return true,
            "n" => return false,
            _ => eprintln!("Only y or n."),
        }
    }
}
fn read_u64(prompt: &str, min: u64) -> u64 {
    loop {
        match my_readline(prompt).trim().parse::<u64>() {
            Ok(num) if num >= min => return num,
            _ => eprintln!(
                "Enter a {} integer.",
                if min == 0 { "non-negative" } else { "positive" }
            ),
        }
    }
}
fn main() {
    clearscreen::clear().unwrap();
    let (min, max, target) = loop {
        let min = read_u64("Enter the min: ", 0);
        let max = read_u64("Enter the max: ", 1);
        if max > min {
            break (min, max, rand::random_range(min..=max));
        }
        println!("Max should be greater than min.");
    };
    let mut counter = read_u64("Enter the attempts count: ", 1);
    let wants_mind = read_yn("Print -'s mind? (y/n) ");
    clearscreen::clear().unwrap();

    let mut low = min;
    let mut high = max;
    let temp_word = if counter > 1 { "chances" } else { "chance" };
    println!("+ I'm thinking of a number between {min} to {max}.");
    println!("+ You have {counter} {temp_word} to guess it.");

    loop {
        println!("- Okay. It's between {low} to {high} then.");
        if wants_mind {
            print_mind(min, max, low, high);
        }
        let middle = low.midpoint(high);
        if low == high {
            println!("- So it's obviously {middle}.");
        } else {
            println!("- I guess it's {middle}.");
        }

        if middle == target {
            println!("+ Yes. You won. Congrats.");
            println!("- Cool.");
            break;
        }

        counter -= 1;
        if counter == 0 {
            println!("+ Wrong.");
            println!("- So I lost.");
            println!("+ Yes you did. Shame. It was {target}.");
            println!("- I'm sad.");
            break;
        }
        let temp_word = if counter > 1 { "attempts" } else { "attempt" };
        if middle < target {
            low = middle + 1;
            println!("+ Wrong. It's bigger. {counter} {temp_word} left.");
        } else {
            high = middle - 1;
            println!("+ Wrong. It's smaller. {counter} {temp_word} left.");
        }
    }
}
