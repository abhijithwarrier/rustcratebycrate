// Programmer: rustcratebycrate (Abhijith Warrier)
// RUST SCRIPT TO RETRY AFTER AN INVALID GUESS
// Skip the comparison on a parse error and ask for another guess.

use std::io;

fn main() {
    let secret = 42;

    loop {
        println!("Enter your guess:");
        let mut input = String::new();
        let bytes_read = io::stdin()
            .read_line(&mut input)
            .expect("Could not read input");

        // Stop cleanly if the input stream closes.
        if bytes_read == 0 {
            break;
        }

        // A parse error skips the comparison and starts another turn.
        let parsed = input.trim().parse::<u32>();
        let Ok(guess) = parsed else {
            println!("Enter a valid guess.");
            continue;
        };

        if guess < secret {
            println!("Too low!");
        } else if guess > secret {
            println!("Too high!");
        } else {
            println!("You got it!");
            break;
        }
        // A wrong guess reaches here and starts the next turn.
    }
}
