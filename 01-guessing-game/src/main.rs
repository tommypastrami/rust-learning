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
    let mut counter = 0;

    let low = read_number("Lowest number: ");
    let high = read_number("Highest number:");

    if low>= high{
        println!("The lowest number must be less than the highest.");
        return;
    }

    let secret_number = rand::rng().random_range(low..=high);

    loop {
        //println!("The secret number is: {}", secret_number);
        
        let guess = read_number("Please input your guess.");
        
        if guess < low || guess > high
        {  
            println!("Guess a number from {} to {}!", low, high);
            continue;
        }

        counter += 1;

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
    println!("You took {} attempts", counter);
}
