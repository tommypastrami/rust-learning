use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    let secret_number = rand::rng().random_range(1..=100);
    println!("Guess the number!");

    loop {
        //println!("The secret number is: {}", secret_number);
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Guess Higher!"),
            Ordering::Greater => println!("Guess Lower"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
