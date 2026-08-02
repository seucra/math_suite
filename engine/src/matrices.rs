use std::{fmt};
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Sub, SubAssign};
use crate::errors::MatrixError;

#[derive(Debug, PartialEq, Clone)]
pub struct Matrix {
    pub data: Vec<f64>,
    pub rows: usize,
    pub cols: usize,
}

// 1. Implementing Index (Read-Only Access)
impl Index<(usize, usize)> for Matrix {
    type Output = f64;

    fn index(&self, index: (usize, usize)) -> &Self::Output {
        let (row, col) = index;
        assert!(row < self.rows && col < self.cols, "Matrix index out of bounds");

        &self.data[row * self.cols + col]
    }
}

// 2. Implementing IndexMut (Write Access)
// You must implement Index before you can implement IndexMut!
impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        let (row, col) = index;
        assert!(row < self.rows && col < self.cols, "Matrix index out of bounds");

        &mut self.data[row * self.cols + col]
    }
}

// &m1 + &m2
impl Add for &Matrix {
    type Output = Matrix;

    fn add(self, rhs: &Matrix) -> Self::Output {
        assert_eq!(
            (self.rows, self.cols),
            (rhs.rows, rhs.cols),
            "Cannot Add Matrices of different dimensions!"
        );

        let mut data: Vec<f64> = Vec::with_capacity(self.data.len());
        for i in 0..self.data.len() {
            data.push(self.data[i] + rhs.data[i]);
        }

        Matrix {
            data,
            rows: self.rows,
            cols: self.cols,
        }
    }
}

impl Add<Matrix> for Matrix {
    type Output = Matrix;

    fn add(self, rhs: Matrix) -> Self::Output {
        &self + &rhs
    }
}

impl AddAssign<&Matrix> for Matrix {
    fn add_assign(&mut self, rhs: &Matrix) {
        assert_eq!(
            (self.rows, self.cols),
            (rhs.rows, rhs.cols),
            "Cannot Add Matrices of different dimensions!"
        );
        
        for i in 0..self.data.len() {
            self.data[i] += rhs.data[i];
        }
    }
}

// &m1 - &m2
impl Sub for &Matrix {
    type Output = Matrix;

    fn sub(self, rhs: &Matrix) -> Self::Output {
        assert_eq!(
            (self.rows, self.cols),
            (rhs.rows, rhs.cols),
            "Cannot Substract Matrices of different dimensions!"
        );

        let mut data: Vec<f64> = Vec::with_capacity(self.data.len());
        for i in 0..self.data.len() {
            data.push(self.data[i] - rhs.data[i]);
        }

        Matrix {
            data,
            rows: self.rows,
            cols: self.cols,
        }
    }
}

impl Sub for Matrix {
    type Output = Matrix;

    fn sub(self, rhs: Matrix) -> Matrix {
        &self - &rhs
    }
}

impl SubAssign<&Matrix> for Matrix {
    fn sub_assign(&mut self, rhs: &Matrix) {
        assert_eq!(
            (self.rows, self.cols),
            (rhs.rows, rhs.cols),
            "Cannot Substract Matrices of different dimensions!"
        );

        for i in 0..self.data.len() {
            self.data[i] -= rhs.data[i];
        }
    }
}

// here it must Matrix * scalar
impl Mul<f64> for &Matrix {
    type Output = Matrix;

    fn mul(self, scalar: f64) -> Self::Output {
        let mut data: Vec<f64> = Vec::with_capacity(self.data.len());
        for val in &self.data {
            data.push(val * scalar);
        }

        Matrix {
            data,
            rows: self.rows,
            cols: self.cols,
        }
    }
}

// Implementing Mul for f64, where the right-hand side is a &Matrix -- so scalar * Matrix also works
impl Mul<&Matrix> for f64 {
    type Output = Matrix;
    fn mul(self, rhs: &Matrix) -> Matrix {
        rhs * self // Just reuse the logic you already wrote!
    }
}

impl Mul for &Matrix {
    type Output = Matrix;

    fn mul(self, rhs: &Matrix) -> Self::Output {
        assert_eq!(
            self.cols, rhs.rows,
            "Number of columns in Matrix A must equal to number of rows in Matrix B"
        );

        let mut data: Vec<f64> = Vec::with_capacity(self.rows * rhs.cols);

        for r in 0..self.rows {
            for c in 0..rhs.cols {
                let mut sum: f64 = 0.0;

                for k in 0..self.cols {
                    sum += self[(r, k)] * rhs[(k, c)];
                }

                data.push(sum);
            }
        }

        Matrix {
            data,
            rows: self.rows,
            cols: rhs.cols,
        }
    }
}

impl fmt::Display for Matrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // loop through each row
        for row in 0..self.rows {
            write!(f, "[ ")?;
            for col in 0..self.cols {
                let val = self[(row, col)];

                // {:>6.2} means: right-align, pad to 6 spaces total, 2 decimal places.
                write!(f, "{:>6.2} ", val)?;
            }

            writeln!(f, "]")?;
        }

        Ok(())
    }
}

impl Matrix {
    pub fn new(rows: usize, cols: usize) -> Self {
        Matrix {
            data: vec![0.0; rows * cols],
            rows,
            cols,
        }
    }

    pub fn from_vec(data: Vec<f64>, rows: usize, cols: usize) -> Result<Self, MatrixError> {
        if data.len() != rows * cols { return Err(MatrixError::DimensionMismatch); }

        Ok(Matrix { data, rows, cols })
    }

    pub fn from_2dvec(vector: Vec<Vec<f64>>) -> Self {
        let rows: usize = vector.len();
        let cols: usize = vector[0].len();
        let data: Vec<f64> = vector.into_iter().flatten().collect();

        Matrix { data, rows, cols }
    }

    pub fn get_row(&self, row:usize) -> Vec<f64> {
        let mut res: Vec<f64> = Vec::with_capacity(self.cols);
        for c in 0..self.cols {
            res.push(self[(row, c)]);
        }

        res
    }

    pub fn get_column(&self, col: usize) -> Vec<f64> {
        let mut res: Vec<f64> = Vec::with_capacity(self.rows);
        for r in 0..self.rows {
            res.push(self[(r, col)]);
        }

        res
    }

    pub fn get_diagonal(&self) -> Result<Vec<f64>, MatrixError> {
        if self.rows != self.cols { return Err(MatrixError::DimensionMismatch); }

        let mut res: Vec<f64> = Vec::with_capacity(self.rows);
        for i in 0..self.rows {
            res.push(self[(i, i)]);
        }

        Ok(res)
    }

    pub fn set_row(&mut self, row: usize, data: &[f64]) -> Result<(), MatrixError> {
        if self.rows != data.len() { return Err(MatrixError::DimensionMismatch); }

        for c in 0..self.cols {
            self[(row, c)] = data[c];
        }

        Ok(())
    }

    pub fn set_column(&mut self, col: usize, data: &[f64]) -> Result<(), MatrixError> {
        if self.rows != data.len() { return Err(MatrixError::DimensionMismatch); }

        for r in 0..self.rows {
            self[(r, col)] = data[r];
        }

        Ok(())
    }

    pub fn zero_matrix(rows: usize, cols: usize) -> Self {
        let data: Vec<f64> = vec![0.0; rows * cols];

        Matrix { data, rows, cols }
    }

    pub fn identity(size: usize) -> Self {
        let mut data: Vec<f64> = vec![0.0; size.pow(2)];
        for i in 0..size {
            data[i * size + i] = 1.0;
        }

        Matrix {
            data,
            rows: size,
            cols: size,
        }
    }

    pub fn equal(a: Matrix, b: Matrix) -> bool {
        if a.rows != b.rows || a.cols != b.cols { return false; }

        // assume equal rows and cols
        for i in 0..a.data.len() {
            if a.data[i] != b.data[i] {
                return false;
            }
        }
        true
    }

    pub fn transpose(&self) -> Self {
        let mut data: Vec<f64> = vec![0.0; self.data.len()];
        for r in 0..self.rows {
            for c in 0..self.cols {
                data[c * self.rows + r] = self.data[r * self.cols + c];
            }
        }

        Matrix {
            data,
            rows: self.cols,
            cols: self.rows,
        }
    }

    pub fn checked_add(&self, rhs: &Matrix) -> Result<Self, MatrixError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(MatrixError::DimensionMismatch);
        }

        Ok(self + rhs)
    }

    pub fn checked_sub(&self, rhs: &Matrix) -> Result<Self, MatrixError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(MatrixError::DimensionMismatch);
        }

        Ok(self - rhs)
    }

    pub fn checked_mul(&self, rhs: &Matrix) -> Result<Self, MatrixError> {
        if self.rows != rhs.rows || self.cols != rhs.cols {
            return Err(MatrixError::DimensionMismatch);
        }

        Ok(self * rhs)
    }
    
    fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 { return; }
        let s1: usize = r1 * self.cols;
        let s2: usize = r2 * self.cols;
        for i in 0..self.cols {
            self.data.swap(s1 + i, s2 + i);
        }
    }

    pub fn lu_decompose(&mut self) -> Result<(Vec<usize>, usize), MatrixError> {
        // LU Decomposition!
        let mut pivot: Vec<usize> = (0..self.rows).collect();
        let mut swap_count: usize = 0;

        for k in 0..self.cols {
            let mut l: usize = k + 1;
            let mut max_r: usize = k;
            while l < self.rows {
                if self[(max_r, k)].abs() < self[(l, k)].abs() {
                    max_r = l;
                }
                l += 1;
            }

            if k != max_r {
                self.swap_rows(k, max_r);
                pivot.swap(k, max_r);
                swap_count += 1;
            }

            let mut r: usize = k + 1;
            while r < self.rows {
                if self[(k, k)].abs() < 1e-12 { continue; }
                let m: f64 = self[(r, k)] / self[(k, k)];
                self[(r, k)] = m;

                let mut c: usize = k + 1;
                while c < self.cols {
                    self[(r, c)] -= m * self[(k, c)];
                    c += 1;
                }

                r += 1;
            }
        }

        Ok((pivot, swap_count))
    }

    pub fn determinant(&self) -> Result<f64, MatrixError> {
        let mut matrix = self.clone();
        let (_, swap_count) = matrix.lu_decompose()?;

        let mut det: f64 = 1.0;
        for i in 0..self.cols {
            det *= matrix[(i, i)];
        }

        if swap_count % 2 != 0 { det = -det; }

        Ok(det)
    }

    pub fn log_determinant(&self) -> Result<(f64, f64) ,MatrixError> {
        let mut lu: Matrix = self.clone();
        let (_, swap_count) = lu.lu_decompose()?; 
        let mut sign: f64 = 1.0;
        let mut l_sum: f64 = 0.0;

        for i in 0..self.cols {
            let val = lu[(i, i)];
            if val.abs() < 1e-12 { return Ok((0.0, f64::NEG_INFINITY)); }
            
            if val < 0.0 { sign = -sign; }
            l_sum += val.abs().ln();
        }

        if swap_count % 2 != 0 { sign = -sign; }

        Ok((sign, l_sum))
    }

    fn get_block(&self, start_r: usize, start_c: usize, row_count: usize, col_count: usize) -> Result<Self, MatrixError> {
        let mut res: Vec<f64> = Vec::with_capacity(row_count * col_count);

        for r in 0..row_count {
            for c in 0..col_count {
                res.push(self[(start_r + r, start_c + c)]);
            }
        }

        Self::from_vec(res, row_count, col_count)
    }

    fn set_block(&mut self, start_r: usize, start_c: usize, block: &Matrix) {
        for r in 0..block.rows {
            for c in 0..block.cols {
                self[(start_r + r, start_c + c)] = block[(r, c)];
            }
        }
    }

    fn forward_sub_matrix(&self, bmatrix: &mut Matrix) {
        for i in 0..bmatrix.rows {
            for j in 0..i {
                let m: f64 = self[(i, j)];
                for c in 0..bmatrix.cols {
                    bmatrix[(i, c)] -= m * bmatrix[(j, c)];
                }
            }
        }
    }

    fn right_solve_upper(&self, bmatrix: &mut Matrix) {
        for r in 0..bmatrix.rows {
            for c in 0..bmatrix.cols {
                for k in 0..c {
                    bmatrix[(r, c)] -= bmatrix[(r, k)] * self[(k, c)];
                }
                bmatrix[(r, c)] /= self[(c, c)];
            }
        }
    }
    
    pub fn block_lu_decompose(&mut self) -> Result<(), MatrixError> {
        let block_size = 32;

        for k in (0..self.cols).step_by(block_size) {
            let bsize = std::cmp::min(block_size, self.cols - k);

            // extract diagonal block, then decompose, finaly inject back.
            let mut a11 = self.get_block(k, k, bsize, bsize)?;
            let (_, _) = a11.lu_decompose()?;
            self.set_block(k, k, &a11);

            // stop at the edge.
            if k + bsize >= self.cols { break; }

            let mut a12 = self.get_block(k, k + bsize, bsize, self.cols - (k + bsize))?;
            a11.forward_sub_matrix(&mut a12);
            self.set_block(k, k + bsize, &a12);

            let mut a21 = self.get_block(k + bsize, k, self.rows - (k + bsize), bsize)?;
            a11.right_solve_upper(&mut a21);
            self.set_block(k + bsize, k, &a21);

            let mut a22 = self.get_block(k + bsize, k + bsize, self.rows - (k + bsize), self.cols - (k + bsize))?;
            a22 -= &(&a21 * &a12);
            self.set_block(k + bsize, k + bsize, &a22);
        }
        Ok(())
    }

    // Takes the permutation map, the target vector `b`, and returns the solution vector `x`
    pub fn solve_lu(&self, pivot: &[usize], b: &[f64]) -> Vec<f64> {
        let mut y: Vec<f64> = Vec::with_capacity(b.len());
        for i in pivot {
            y.push(b[*i]);
        }

        for i in 0..self.rows {
            for j in 0..i {
                y[i] -= self[(i, j)] * y[j];
            }
        }

        for i in (0..self.rows).rev() {
            for j in (i + 1)..self.cols {
                y[i] -= self[(i, j)] * y[j];
            }
            y[i] /= self[(i, i)];
        }

        y
    }

    pub fn inverse(&self) -> Result<Self, MatrixError> {
        let mut clone_mat = self.clone();
        let (pivot, _) = clone_mat.lu_decompose()?;
        let mut res: Matrix = Self::zero_matrix(self.rows, self.cols);

        for c in 0..self.cols {
            let mut b: Vec<f64> = vec![0.0; self.cols];
            b[c] = 1.0;
            
            let y: Vec<f64> = clone_mat.solve_lu(&pivot, &b);
            for r in 0..self.rows {
                res[(r, c)] = y[r];
            }
        }

        Ok(res)
    }

    fn dot_product(v1: &[f64], v2: &[f64]) -> f64 {
        assert_eq!(v1.len(), v2.len());

        v1.iter()
            .zip(v2.iter())
            .map(|(&a, &b)| a * b)
            .sum()
    }

    fn norm(v: &[f64]) -> f64 {
        v.iter()
            .map(|x| x.powi(2))
            .sum::<f64>()
            .sqrt()
    }

    pub fn qr_decompose(&self) -> Result<(Self, Self), MatrixError> {
        let mut q: Self = Self::zero_matrix(self.rows, self.cols);
        let mut r: Self = Self::zero_matrix(self.cols, self.cols);

        for j in 0..self.cols {
            let mut v = self.get_column(j);

            for i in 0..j {
                let q_i = q.get_column(i);
                let shadow = Self::dot_product(&q_i, &v);
                r[(i, j)] = shadow;

                for k in 0..v.len() { v[k] -= shadow * q_i[k]; }
            }

            let lenght = Self::norm(&v);
            if lenght.abs() < 1e-12 { return Err(MatrixError::ZeroLengthVector); }

            r[(j, j)] = lenght;
            v = v.iter().map(|x| x / lenght).collect();

            let _ = q.set_column(j, &v);
        }

        Ok((q, r))
    }

    fn is_uppertriangularform(&self) -> bool {
        let k = 1e-12;
        for r in 0..self.rows {
            for c in 0..self.cols {
                if self[(r, c)] >= k { return true; }
            }
        }

        false
    }

    pub fn eigenvalues(&self) -> Result<Vec<f64>, MatrixError> {
        let mut a = self.clone();

        for _ in 0..50 {
            let (q, r) = a.qr_decompose()?;
            a = &r * &q;

            if a.is_uppertriangularform() { break; }
        }

        a.get_diagonal()
    }
}
