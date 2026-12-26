use std::io;


fn main() {
    /*let mut score = 0;
    println!("Score = {score}");
    score = score + 10;
    println!("Updated Score = {score}");
    

    let mut s = String::new();
    println!("String length is {}", s.len());

    s.push_str("hi");
    println!("The updated string length is {}", s.len());

    s.clear();
    println!("The updated string length after clearing is {}", s.len());

    let mut guess = String::new();
    
    io::stdin().read_line(&mut guess).expect("Failed to read line");
*/

//Topic 3/4 coding assignment
    /*println!("What is your name? ");
    let mut name = String::new();
    
    let first = io::stdin().read_line(&mut name)

    .expect("Failed to read line");

    println!("Hello, {}{}, {}", name, first, name.len());

    let second = io::stdin().read_line( &mut name)
    .expect("Failed to read line");

    println!("Second: {}, len: {}", second, name.len());
    */

    //Guessing game
    println!("Guess the number!");
    println!("Please input your first guess: ");

    let mut guess1 = String::new();
    io::stdin().read_line(&mut guess1)
    .expect("Failed to read line");

    println!("Second guess? ");
    let mut guess2 = String::new();
    io::stdin().read_line(&mut guess2)
    .expect("Failed to read line");

    println!("You guessed: {} first, and {} second", guess1, guess2);


}
