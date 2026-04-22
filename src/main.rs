use std::io;

fn main() {
    println!("Welcome, Guess a number!");
    println!("Input any number to start the game!: ");
    let mut a = String::new();

    io::stdin()
        .read_line(&mut a) // no ';', only at the end of line
        .expect("Failed to write line!");

    println!("You guessed {a}");
}