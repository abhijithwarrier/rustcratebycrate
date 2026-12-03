/*
Programmer: rustcratebycrate (Abhijith Warrier)

RUST SCRIPT TO CALCULATE A CAFÉ BILL AND PRINT A RECEIPT

Read a latte quantity, calculate the total in whole cents, and print the bill.
*/

use std::io;

const UNIT_CENTS: u64 = 350;

fn main() {
    println!("How many lattes?");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");

    // Parse the trimmed line as a whole-number quantity.
    let parsed = input.trim().parse::<u32>();
    let Ok(quantity) = parsed else {
        println!("Enter a valid latte count.");
        return;
    };

    // Widen the quantity so every u32 cup count can be multiplied safely.
    let cups = u64::from(quantity);
    let total_cents = cups * UNIT_CENTS;

    // Split the total into dollars and leftover cents, then pad the cents.
    let dollars = total_cents / 100;
    let cents = total_cents % 100;
    let amount = format!("${dollars}.{cents:02}");

    println!("CAFÉ TILL");
    println!("{quantity} × Latte    {amount}");
    println!("TOTAL        {amount}");
}