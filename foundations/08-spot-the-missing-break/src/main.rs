/*
Programmer: rustcratebycrate (Abhijith Warrier)

RUST SCRIPT TO DEMONSTRATE A MISSING BREAK

Print the win message and show why the guessing loop still asks again.
*/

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

        // End this version of the game if the guess cannot be parsed.
        let Ok(guess) = input.trim().parse::<u32>() else {
            println!("Enter a valid guess.");
            return;
        };

        if guess < secret {
            println!("Too low!");
        } else if guess > secret {
            println!("Too high!");
        } else {
            println!("You got it!");
        }
        // A wrong guess reaches here and starts the next turn.
    }
}
