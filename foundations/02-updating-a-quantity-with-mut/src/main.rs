/*
Programmer: rustcratebycrate (Abhijith Warrier)

RUST SCRIPT TO UPDATE A CAFÉ ORDER QUANTITY

Starts with one cup, adds one more using a mutable variable,
and prints the quantity before and after the update.
*/

fn main() {
    // Use mut because another cup can be added to this order.
    let mut quantity = 1;
    println!("Cups: {quantity}");

    // Read the current count, add one, and store the new count.
    quantity += 1;
    println!("Cups: {quantity}");
}
