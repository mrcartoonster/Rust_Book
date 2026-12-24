use std::io;

fn main() {
    println!("Guess the number!");

    println!("Please input your guess."); // Asking for input

    let mut guess = String::new();  // Creating the mutable value of guess.

    io::stdin()
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
