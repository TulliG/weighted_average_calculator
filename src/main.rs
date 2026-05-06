use std::io::{self, Write};
use weighted_average_calculator::{Exam, calculate_weighted_average};

fn main() -> io::Result<()> {

    println!("Welcome to the Weighted Average Calculator!");
    println!("Please enter each exam's grade and credits separated by a space (e.g., '28 9').");
    println!("Type 'q' and press Enter when you're done to see your final average.");

    let mut input = String::new();
    let mut exams: Vec<Exam> = Vec::new();

    loop {
        input.clear();

        print!("> ");
        io::stdout().flush()?;

        io::stdin().read_line(&mut input)?;

        if input.trim() == "q" {
            let result = calculate_weighted_average(&exams);
            println!("Your weighted average is: {result:.3}");
            return Ok(());
        }

        let mut iter = input.split_whitespace();

        let grade = if let Some(Ok(g)) = iter.next().map( |s| s.parse()) {
            g
        } else {
            println!("Grade value is not valid");
            continue;
        };


        let credits = if let Some(Ok(c)) = iter.next().map( |s| s.parse()) {
            c
        } else {
            println!("Credits value is not valid");
            continue;
        };

        let exam = Exam::new(grade, credits);
        match exam {
            Ok(value) => exams.push(value),
            Err(err) => {
                println!("{}", err);
                continue;
            }
        };
    }
}
