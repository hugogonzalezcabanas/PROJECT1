use rand::Rng;
use std::io;

pub fn play(max: u32) {
    let secret_number = rand::thread_rng().gen_range(0..=max);
    let mut attempts = 0;

    println!("Guess a number between 0 and {}", max);

    loop {
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Enter a valid number");
                continue;
            }
        };

        attempts += 1;

        if guess < secret_number {
            println!("Higher");
        } else if guess > secret_number {
            println!("Lower");
        } else {
            println!("Correct! Attempts: {}", attempts);
            break;
        }
    }
}