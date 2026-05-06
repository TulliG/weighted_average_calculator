
pub struct Exam {
    grade: u8,
    cfu: u8,
}

impl Exam {

    pub fn new(grade: u8, cfu: u8) -> Result<Self, &'static str> {

        if grade < 18 || grade > 30 {
            return Err("Il voto inserito non è valido");
        }
        if cfu < 1 || cfu > 20 {
            return Err("I cfu inseriti non sono validi");
        }

        Ok(Self { grade, cfu })
    }

    // pub fn grade(&self) -> u8 {
    //     self.grade
    // }

    // pub fn cfu(&self) -> u8 {
    //     self.cfu
    // }
}

pub fn calculate_weighted_average(exams: &Vec::<Exam>) -> f32 {
    let mut nom:f32 = 0.0;
    let mut den: f32 = 0.0;
    for esame in exams {
        let grade_f32 = esame.grade as f32;
        let cfu_f32 = esame.cfu as f32;

        nom += grade_f32 * cfu_f32;
        den += cfu_f32;
    }
    
    if den == 0.0 {
        0.0
    }
    else {
        nom/den
    }
}

