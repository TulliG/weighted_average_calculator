
pub struct Exam {
    pub grade: u8,
    pub cfu: u8,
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

    pub fn grade(&self) -> u8 {
        self.grade
    }

    pub fn cfu(&self) -> u8 {
        self.cfu
    }
}

pub fn calculate_weighted_average(Vec::<Exam>) -> f32 {
    
}

