use rand::Rng;
use std::io;
fn main() {
    println!("guessing game");

    println!("enter num");
    let sec = rand::thread_rng().gen_range(1..=100);
    let mut guess = String::new();
    println!("secnum is {sec}");
    io::stdin()
        .read_line(&mut guess)
        .expect("failed to read the line");
    print!("uve guessed{guess}");
}
