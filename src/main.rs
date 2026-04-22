use std::io;
use std::cmp::Ordering;
use rand::Rng; // random value

fn main() {
    println!("Welcome, Guess a number!");
    println!("Input any number to start the game!: ");

    let random_value= rand::thread_rng()
        .gen_range(1..=100);

    loop {
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess) // no ';', only at the end of line
            .expect("Failed to write line!");

        // if input != num, error!
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Wrong datatype!");
                continue;
            },
        };

        if guess > 100 {
            println!("Max guess = 100 (random value <= 100)!");
            continue;
        }

        match guess.cmp(&random_value) {
            Ordering::Equal => println!("You win!"),
            Ordering::Greater => println!("To big!"),
            Ordering::Less => println!("To small!"),
        }
        println!("You guessed {guess}");
    }
}