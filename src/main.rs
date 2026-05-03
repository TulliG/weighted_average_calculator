use std::{io};

fn main() -> io::Result<()>{

    let mut input = String::new();

    loop {
        input.clear();

        io::stdin().read_line(&mut input)?;

        if input.trim() == "q" {
            println!("Sei uscito dal programma!");
            return Ok(());
        }
    }
}
