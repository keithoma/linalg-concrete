use std::ops::Add;
use std::ops::Sub;
use std::ops::Mul;


#[derive(Debug, PartialEq, Copy, Clone)]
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

    pub fn get(&self, row: usize, col: usize) -> f64 {
        self.data[row][col]
    }

    pub fn transpose(&self) -> Self {
        let mut data = [[0.0; 3]; 3];
        for (i, row) in self.data.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                data[j][i] = *cell;
            }
        }
        Matrix { data }
    }
}

impl Add<&Matrix> for &Matrix {
    type Output = Matrix;
    fn add(self, rhs: &Matrix) -> Self::Output {
        let mut data = [[0.0; 3]; 3];
        for ((i, left_row), right_row) in self.data
            .iter()
            .enumerate()
            .zip(rhs.data) {

            for ((j, left_value), right_value) in left_row
                .iter()
                .enumerate()
                .zip(right_row) {
                data[i][j] = left_value + right_value;
            }
        }
        Matrix { data }
    }
}

impl Sub<&Matrix> for &Matrix {
    type Output = Matrix;
    fn sub(self, rhs: &Matrix) -> Self::Output {
        let mut data = [[0.0; 3]; 3];
        for ((i, left_row), right_row) in self.data
            .iter()
            .enumerate()
            .zip(rhs.data) {

                for ((j, left_value), right_value) in left_row
                    .iter()
                    .enumerate()
                    .zip(right_row) {
                        data[i][j] = left_value - right_value;
                    }
            }
        Matrix { data }
    }
}

impl Mul<&Matrix> for &Matrix {
    type Output = Matrix;

    fn mul(self, rhs: &Matrix) -> Self::Output {
        let mut data = [[0.0; 3]; 3];
        for ((i, left_row), right_row) in self.data
            .iter()
            .enumerate()
            .zip(rhs.data) {
                for ((j, left_value), right_value) in left_row
                    .iter()
                    .enumerate()
                    .zip(right_row) {
                        data[i][j] = left_row.iter()
                                             .zip(right_row)
                                             .map(|(a, b)| a * b)
                                             .sum();
                    println!("i = {} | left_row = {:?} | right_row = {:?} | j = {:?} | left_value = {:?} | right_value = {:?}", i, left_row, right_row, j, left_value, right_value);
                    println!("{:?}\n\n", data);
                }
        }
        
        Matrix { data }
    }
}


impl Mul<f64> for &Matrix {
    type Output = Matrix;

    fn mul(self, scalar: f64) -> Self::Output {
        let mut data: [[f64; 3]; 3] = self.data.clone();
        for row in data.iter_mut() {
            for cell in row.iter_mut() {
                *cell *= scalar;
            }
        }
        Matrix { data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: [[f64; 3]; 3] = [
        [1.0, 2.0, 3.0],
        [4.0, 5.0, 6.0],
        [7.0, 8.0, 9.0]
    ];

    const TRANSPOSE: [[f64; 3]; 3] = [
        [1.0, 4.0, 7.0],
        [2.0, 5.0, 8.0],
        [3.0, 6.0, 9.0]
    ];

    const SQUARE: [[f64; 3]; 3] = [
        [30.0, 36.0, 42.0],
        [66.0, 81.0, 96.0],
        [102.0, 126.0, 150.0]
    ];

    #[test]
    fn test_mul_scalar() {
        let mat1 = Matrix { data: DATA };
        let mat2 = Matrix { data: [
            [2.0, 4.0, 6.0],
            [4.0, 6.0, 8.0],
            [10.0, 12.0, 14.0]
        ]
        };

        assert_eq!(&mat1 * 2.0, mat2);
    }

    #[test]
    fn test_constructor_and_new() {
        let mat1: Matrix = Matrix { data: DATA };
        let mat2: Matrix = Matrix::new(DATA);
        assert_eq!(mat1, mat2);
    }

    #[test]
    fn test_zero() {
        let mat: Matrix = Matrix::zero();
        for row in mat.data.iter() {
            for value in row.iter() {
                assert_eq!(*value, 0.0);
            }
        }
    }

    #[test]
    fn test_identity() {
        let mat: Matrix = Matrix::identity();
        let sum: f64 = mat.data.iter().flatten().sum();
        assert_eq!(sum, 3.0);
    }

    #[test]
    fn test_get() {
        let mat: Matrix = Matrix { data: DATA };

        let top: f64 = mat.get(0, 1);
        assert_eq!(top, 2.0);

        let right: f64 = mat.get(1, 2);
        assert_eq!(right, 4.0);
    }

    #[test]
    fn test_transpose() {
        let mat = Matrix { data: DATA };
        let transpose = Matrix { data: TRANSPOSE };
        assert_eq!(mat.transpose(), transpose);
    }

    #[test]
    fn test_add() {
        let zero = Matrix::zero();
        let unit = Matrix::identity();
        let mat1 = Matrix { data: DATA };
        let mat2 = &mat1 + &unit;

        let value = mat2.get(2, 1);

        assert_eq!(&mat1 + &zero, mat1);
        assert_eq!(value, 6.0);
    }

    #[test]
    fn test_sub() {
        let zero = Matrix::zero();
        let mat = &Matrix::identity() - &Matrix::identity();
        assert_eq!(zero, mat);
    }

    #[test]
    fn test_mul() {
        let zero = Matrix::zero();
        let mat1 = Matrix { data: DATA };
        let mat2 = Matrix { data: SQUARE };

        assert_eq!(&mat1 * &mat1, mat2);
        // assert_eq!(&mat1 * &mat1, mat2);
    }
}
