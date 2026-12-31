use rand::prelude::*;
use std::cmp::Ordering;
use std::io;


fn read_number(prompt: &str) -> u32{
    loop {
        println!("{}", prompt);

        let mut input = String::new();

        io::stdin().read_line(&mut input)
        .expect("Failed to read this line");

        match input.trim().parse(){
            Ok(num) => return num,
            Err(_) => println!("Type a whole number")
        }

    }
}

fn main() {
    println!("Guess the number!");

    let low = read_number("Lowest number:");
    let high = read_number("Highest number:");

    if low >= high {
        println!("The lowest number must be less than the highest.");
        return;
    }

    loop {
        let secret_number = rand::rng().random_range(low..=high);
        let mut attempts = 0;

        loop {
            let guess = read_number("Please input your guess.");

            if guess < low || guess > high {
                println!("Guess a number from {low} to {high}.");
                continue;
            }

            attempts += 1;

            println!("You guessed: {guess}");

            match guess.cmp(&secret_number) {
                Ordering::Less => println!("Too small!"),
                Ordering::Greater => println!("Too big!"),
                Ordering::Equal => {
                    println!("You win! Attempts: {attempts}");
                    break;
                }
            }
        }

        println!("Play again? (y/n)");

        let mut answer = String::new();

        io::stdin()
            .read_line(&mut answer)
            .expect("Failed to read line");

        if answer.trim() != "y" {
            break;
        }
    }
}