use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
        println!("Please input your guess");

        // in rust we declare variable using let keyword by default
        // every variables is immutable in rust that means we cannot change it once assigned any value.
        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // Handling non nunbers more gracefully
        // if user enter non numbers than we game still continue
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        // compraring guess and secret_number
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too Small"),
            Ordering::Greater => println!("Too big"),
            Ordering::Equal => {
                println!("You win!");
                break; // quit the gamae if user win
            }
        }
    }
}
