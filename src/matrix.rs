#[derive(Debug, PartialEq)]
pub struct Matrix {
    data: [[f64; 3]; 3]
}

impl Matrix {
    pub fn new(data: [[f64; 3]; 3]) -> Self {
        Matrix { data }
    }

    pub fn zero() -> Self {
        Matrix { data: [[0.0; 3]; 3] }
    }

    pub fn identity() -> Self {
        let mut data = [[0.0; 3]; 3];
        for (i, row) in data.iter_mut().enumerate() {
            row[i] = 1.0;
        }
        Matrix { data }
    }

    pub fn get(&self, col: usize, row: usize) -> f64 {
        self.data[col][row]
    }
}