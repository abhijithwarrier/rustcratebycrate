/*
Programmer: rustcratebycrate (Abhijith Warrier)

RUST SCRIPT TO READ A CUP COUNT FROM THE KEYBOARD

Read a line from the terminal and convert it into an unsigned cup count.
*/

use std::io;

fn main() {
    println!("How many cups?");

    // Read into a mutable string so Rust can store what the user typed.
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");

    // Trim the newline and any surrounding spaces before parsing.
    let cleaned = input.trim();
    let parsed = cleaned.parse::<u32>();

    // A failed conversion prints a message and exits the program.
    let Ok(quantity) = parsed else {
        println!("Enter a valid cup count.");
        return;
    };

    println!("Cups: {quantity}");
}
