
pub struct Exam {
    grade: u8,
    credits: u8,
}

impl Exam {

    pub fn new(grade: u8, credits: u8) -> Result<Self, &'static str> {

        if grade < 18 || grade > 30 {
            return Err("Invalid grade: must be between 18 and 30.");
        }
        if credits < 1 || credits > 20 {
            return Err("Invalid credits: must be between 1 and 20.");
        }

        Ok(Self { grade, credits })
    }

    // pub fn grade(&self) -> u8 {
    //     self.grade
    // }

    // pub fn cfu(&self) -> u8 {
    //     self.cfu
    // }
}

pub fn calculate_weighted_average(exams: &[Exam]) -> f32 {
    
    if exams.is_empty() {
        return 0.0;
    }

    let (num, den) = exams.iter().fold( (0.0, 0.0), | (acc_num, acc_den), exam| {
        let grade_f32 = exam.grade as f32;
        let credits_f32 = exam.credits as f32;

        (acc_num + (grade_f32*credits_f32), acc_den + credits_f32)
    });

    num / den
}

