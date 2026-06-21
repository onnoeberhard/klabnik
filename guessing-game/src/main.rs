use std::cmp::Ordering::{Less, Greater, Equal};
use std::io;

fn main() {
    println!("Guess the number!");
    let num = rand::random_range(1..=100);

    loop {
        println!("Please input a guess between 1 and 100.");
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Failed to read line");
        let guess: u8 = match guess.trim().parse() {
            Ok(x) => x,
            Err(_) => continue
        };

        println!("You guessed: {guess}");
        match guess.cmp(&num) {
            Less => println!("Too small!"),
            Greater => println!("Too big!"),
            Equal => { println!("You win!"); break },
        };
    }
}
