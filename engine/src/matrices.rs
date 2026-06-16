#[derive(Debug)]
pub struct Matrix {
    pub data: Vec<f64>,
    pub rows: usize,
    pub cols: usize,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Self {
        Matrix {
            data: vec![0.0; rows*cols],
            rows,
            cols,
        }
    }
    pub fn new2(data: Vec<f64>, rows: usize, cols: usize) -> Self {
        Matrix {
            data,
            rows,
            cols,
        }
    }
//    pub fn insert(&mut Self, data: f64, rows: usize, cols: usize) {
//        Self[rows][cols] = data;
//    }
    pub fn add(a: Matrix, b: Matrix) -> Self {
        // assuming same size for now
        let mut data: Vec<f64> = Vec::with_capacity(a.data.len());
        for i in 0..a.data.len() {
            data[i] = a.data[i] + b.data[i];
        }
        Matrix {
            data,
            rows: a.rows,
            cols: a.cols,
        }
    }
    pub fn substract(a: Matrix, b: Matrix) -> Self {
        // assuming same size for now
        let mut data: Vec<f64> = Vec::with_capacity(a.data.len());
        for i in 0..a.data.len() {
            data[i] = a.data[i] - b.data[i];
        }
        Matrix {
            data,
            rows: a.rows,
            cols: a.cols,
        }
    }
    pub fn equal(a: Matrix, b: Matrix) -> bool {
        // assume equal rows and cols
        for i in 0..a.rows {
            if a.data[i] != b.data[i] {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_matrix_creation(){
        let m = Matrix::new(2,3);
        assert_eq!(m.data.len(), 6);
        assert_eq!(m.rows+m.cols, 5);
    }
    
    #[test]
    fn test_addition_creation() {
        let d1: Vec<f64> = vec![1.0, 2.0];
        let d2: Vec<f64> = vec![3.0, 4.0];
        let d3: Vec<f64> = vec![4.0, 6.0];
        let a = Matrix::new2(d1, 2, 2);
        let b = Matrix::new2(d2, 2, 2);
        let m = Matrix::new2(d3, 2, 2);
        assert_eq!(m.data, Matrix::add(a,b).data);
    }
}
