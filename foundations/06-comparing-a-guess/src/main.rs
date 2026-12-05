/*
Programmer: rustcratebycrate (Abhijith Warrier)

RUST SCRIPT TO COMPARE A GUESS WITH A SECRET NUMBER

Read one guess and print whether it is too low, too high, or correct.
*/

use std::io;

fn main() {
    // Use a fixed secret while learning how the comparisons work.
    let secret = 42;

    println!("Enter your guess:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");

    // Convert the trimmed text to an unsigned whole number.
    let parsed = input.trim().parse::<u32>();
    let Ok(guess) = parsed else {
        println!("Enter a valid guess.");
        return;
    };

    // Run the first branch that matches this guess.
    if guess < secret {
        println!("Too low!");
    } else if guess > secret {
        println!("Too high!");
    } else {
        println!("You got it!");
    }
}
