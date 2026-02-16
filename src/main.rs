mod game;
use std::io;

fn main()
{
    loop {
        
    println!("Guess the number!");
    println!("Choose difficulty:");
    println!("1-Easy (numbers between 0-10)");
    println!("2-Medium (numbers between 0-50)");
    println!("3-Hard (numbers between 0-100)");
    println!("0- Exit");

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let choice: u32 = match input.trim().parse(){
        Ok(num)=> num,
        Err(_) => continue,
    };
    
    match choice 
    {
        1 => game::play(10),
        2 => game::play(50),
        3 => game::play(100),
        0 => {
            println!("Game finished");
            break;
        }
        _ => println!("Try again"),

    }



    }
}