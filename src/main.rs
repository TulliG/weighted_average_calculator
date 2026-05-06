use std::io::{self, Write};
use weighted_average_calculator::{Exam, calculate_weighted_average};

fn main() -> io::Result<()>{

    println!("Welcome to the wighted average calculator!");
    println!("Please insert your exam throug exams and cfu in two arguments on the same line.");
    println!("When you are done inserting exams, insert q and you'll see your weighted average!");

    let mut input = String::new();
    let mut exams: Vec<Exam> = Vec::new();

    loop {
        input.clear();

        print!("> ");
        io::stdout().flush()?;

        io::stdin().read_line(&mut input)?;

        if input.trim() == "q" {
            let result = calculate_weighted_average(&exams);
            println!("You weighted average is {result}");
            return Ok(());
        }

        let mut iter = input.split_whitespace();
        let grade_string = iter.next();
        let grade = match  grade_string {
            Some(value) => match value.parse::<u8>() {
                Ok(parse) => parse,
                Err(_err) => {
                    println!("The value of the grade must be an integer");
                    continue;
                }
            },
            None => {
                println!("Grade value is not valid");
                continue;
            }
        };

        let cfu_string = iter.next();
        let cfu = match cfu_string {
            Some(value) => match value.parse::<u8>() {
                Ok(parse) => parse,
                Err(_err) => {
                    println!("The value of the cfu must be an integer");
                    continue;
                }
            },
            None => {
                println!("Cfu value is not valid");
                continue;
            }
        };

        let exam = Exam::new(grade, cfu);
        match exam {
            Ok(value) => exams.push(value),
            Err(err) => {
                println!("{}", err);
                continue;
            }
        };
    }
}
