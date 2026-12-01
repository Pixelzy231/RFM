use colored::*;
use rand::Rng;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("{}", "Guess the number!".yellow());

    let secret_no = rand::thread_rng().gen_range(1, 101);

    loop {
        println!("{}", "Please input your guess.".blue());

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_no) {
            Ordering::Less => println!("{}", "Bigger!".red()),
            Ordering::Greater => println!("{}", "Smaller!".red()),
            Ordering::Equal => {
                println!("{}", "Bravo!".green());
                break;
            }
        }
    }
}
