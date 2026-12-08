use std::{fmt, ops::{Add, Mul}};

pub trait ToF64 {
    fn to_f64(self) -> f64;
}
macro_rules! impl_to_f64 {
    ($($t:ty),*) => {
        $(impl ToF64 for $t {
            fn to_f64(self) -> f64 {
                self as f64
            }
        })*
    };
}

impl_to_f64!(f64, f32, i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T> {
    pub rows: usize,
    pub cols: usize,
    pub data: Vec<T>,
}

impl<T> Matrix<T> {
    pub fn new(rows: usize, cols: usize, data: Vec<T>) -> Self {
        assert_eq!(rows * cols, data.len());
        Matrix { rows, cols, data }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            Some(&self.data[row * self.cols + col])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < self.rows && col < self.cols {
            Some(&mut self.data[row * self.cols + col])
        } else {
            None
        }
    }
}

impl<T: Default + Clone> Matrix<T> {
    pub fn set(&mut self, row: usize, col: usize, val: T) {
        if row >= self.rows || col >= self.cols {
            let new_rows = self.rows.max(row + 1);
            let new_cols = self.cols.max(col + 1);

            if new_cols == self.cols {
                self.data.resize(new_rows * self.cols, T::default());
            } else {
                let mut new_data = vec![T::default(); new_rows * new_cols];
                for r in 0..self.rows {
                    let old_start = r * self.cols;
                    let new_start = r * new_cols;
                    new_data[new_start..new_start + self.cols]
                        .clone_from_slice(&self.data[old_start..old_start + self.cols]);
                }
                self.data = new_data;
            }

            self.rows = new_rows;
            self.cols = new_cols;
        }

        self.data[row * self.cols + col] = val;
    }
}

impl<T> Matrix<T>
where
    T: Mul<Output = T> + Add<Output = T> + Copy + Default,
{
    pub fn multiply(&self, other: &Matrix<T>) -> Matrix<T> {
        assert_eq!(self.cols, other.rows, "Dimension mismatch");

        let mut result_data = vec![T::default(); self.rows * other.cols];

        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = T::default();
                for k in 0..self.cols {
                    let a_val = self.data[i * self.cols + k];
                    let b_val = other.data[k * other.cols + j];
                    sum = sum + (a_val * b_val);
                }
                result_data[i * other.cols + j] = sum;
            }
        }

        Matrix::new(self.rows, other.cols, result_data)
    }
}

impl Matrix<f64> {
    pub fn identity(size: usize) -> Matrix<f64> {
        let mut data = vec![0.0; size * size];
        for i in 0..size {
            data[i * size + i] = 1.0;
        }
        Matrix::new(size, size, data)
    }

    pub fn zeros(rows: usize, cols: usize) -> Matrix<f64> {
        Matrix::new(rows, cols, vec![0.0; rows * cols])
    }
}

impl<T: ToF64 + Copy> Matrix<T> {
    pub fn to_f64(&self) -> Matrix<f64> {
        let data = self.data.iter().map(|&x| x.to_f64()).collect();
        Matrix::new(self.rows, self.cols, data)
    }
    pub fn transpose(&self) -> Matrix<f64> {
        let mut data = vec![0.0; self.rows * self.cols];
        for r in 0..self.rows {
            for c in 0..self.cols {
                data[c * self.rows + r] = self.data[r * self.cols + c].to_f64();
            }
        }
        Matrix::new(self.cols, self.rows, data)
    }
pub fn solve_partial(&self, rhs: &Matrix<f64>) -> (Vec<Option<Vec<f64>>>, Vec<usize>) {
        assert_eq!(self.rows, rhs.rows, "Row count mismatch between A and rhs");

        let m = self.rows;
        let n = self.cols;
        let r_cols = rhs.cols;

        let mut a: Vec<f64> = self.data.iter().map(|&x| x.to_f64()).collect();
        let mut b = rhs.data.clone();

        let mut pivot_row = 0;
        let mut pivot_cols = Vec::new();
        let mut free_cols = Vec::new();

        for col in 0..n {
            if pivot_row >= m {
                free_cols.push(col);
                continue;
            }

            let mut max_row = pivot_row;
            let mut max_val = a[pivot_row * n + col].abs();
            for r in (pivot_row + 1)..m {
                let val = a[r * n + col].abs();
                if val > max_val {
                    max_val = val;
                    max_row = r;
                }
            }

            if max_val < 1e-9 {
                free_cols.push(col);
                continue;
            }

            if max_row != pivot_row {
                for c in col..n {
                    a.swap(pivot_row * n + c, max_row * n + c);
                }
                for c in 0..r_cols {
                    b.swap(pivot_row * r_cols + c, max_row * r_cols + c);
                }
            }

            let pivot = a[pivot_row * n + col];
            for c in col..n {
                a[pivot_row * n + c] /= pivot;
            }
            for c in 0..r_cols {
                b[pivot_row * r_cols + c] /= pivot;
            }

            for r in 0..m {
                if r != pivot_row {
                    let factor = a[r * n + col];
                    if factor.abs() > 1e-15 {
                        for c in col..n {
                            a[r * n + c] -= factor * a[pivot_row * n + c];
                        }
                        for c in 0..r_cols {
                            b[r * r_cols + c] -= factor * b[pivot_row * r_cols + c];
                        }
                    }
                }
            }

            pivot_cols.push(col);
            pivot_row += 1;
        }

        // Check for contradictory rows (`0 = non-zero`)
        let inconsistent = (pivot_row..m)
            .filter(|&r| (0..r_cols).any(|c| b[r * r_cols + c].abs() > 1e-6))
            .count();
        if inconsistent > 0 {
            eprintln!("Warning: {inconsistent} inconsistent equations!");
        }

        // Any pivot row with 0 in every free column has a unique solution
        let mut solved = vec![None; n];
        for (r, &pcol) in pivot_cols.iter().enumerate() {
            let depends_on_free = free_cols.iter().any(|&fcol| a[r * n + fcol].abs() > 1e-9);
            if !depends_on_free {
                solved[pcol] = Some(b[r * r_cols..(r + 1) * r_cols].to_vec());
            }
        }

        let solved_count = solved.iter().filter(|x| x.is_some()).count();

        (solved, free_cols)
    }
    pub fn solve(&self, rhs: &Matrix<f64>) -> Result<Matrix<f64>, Vec<usize>> {
        assert_eq!(self.rows, rhs.rows, "Row count mismatch between A and rhs");

        let m = self.rows;
        let n = self.cols;
        let r_cols = rhs.cols;

        let mut a: Vec<f64> = self.data.iter().map(|&x| x.to_f64()).collect();
        let mut b = rhs.data.clone();

        let mut pivot_row = 0;
        let mut free_cols = Vec::new();

        for col in 0..n {
            if pivot_row >= m {
                free_cols.push(col);
                continue;
            }

            // Pick largest pivot in column `col` at or below `pivot_row`
            let mut max_row = pivot_row;
            let mut max_val = a[pivot_row * n + col].abs();
            for r in (pivot_row + 1)..m {
                let val = a[r * n + col].abs();
                if val > max_val {
                    max_val = val;
                    max_row = r;
                }
            }

            if max_val < 1e-9 {
                free_cols.push(col);
                continue;
            }

            // Swap rows in both `a` and `b`
            if max_row != pivot_row {
                for c in col..n {
                    a.swap(pivot_row * n + c, max_row * n + c);
                }
                for c in 0..r_cols {
                    b.swap(pivot_row * r_cols + c, max_row * r_cols + c);
                }
            }

            // Normalize pivot row
            let pivot = a[pivot_row * n + col];
            for c in col..n {
                a[pivot_row * n + c] /= pivot;
            }
            for c in 0..r_cols {
                b[pivot_row * r_cols + c] /= pivot;
            }

            // Eliminate column `col` from all other rows
            for r in 0..m {
                if r != pivot_row {
                    let factor = a[r * n + col];
                    if factor.abs() > 1e-15 {
                        for c in col..n {
                            a[r * n + c] -= factor * a[pivot_row * n + c];
                        }
                        for c in 0..r_cols {
                            b[r * r_cols + c] -= factor * b[pivot_row * r_cols + c];
                        }
                    }
                }
            }

            pivot_row += 1;
        }

        if !free_cols.is_empty() {
            eprintln!("Rank: {pivot_row} / {n} ({} free columns)", free_cols.len());
            return Err(free_cols);
        }

        Ok(Matrix::new(n, r_cols, b[..(n * r_cols)].to_vec()))
    }
    pub fn inverse(&self) -> Matrix<f64> {
        // Gemini generated
        if self.rows != self.cols || self.rows == 0 {
            return Matrix::zeros(self.rows, self.cols);
        }

        let n = self.rows;
        let mut augmented: Vec<f64> = self.data.iter().map(|&x| x.to_f64()).collect();
        let mut result = Matrix::identity(n);

        for i in 0..n {
            let mut max_row = i;
            let mut max_val = augmented[i * n + i].abs();
            for k in (i + 1)..n {
                let val = augmented[k * n + i].abs();
                if val > max_val {
                    max_val = val;
                    max_row = k;
                }
            }

            if max_val < 1e-10 {
                eprintln!("Singular at column {i}");
                return Matrix::zeros(n, n);
            }

            if max_row != i {
                for col in 0..n {
                    augmented.swap(i * n + col, max_row * n + col);
                    result.data.swap(i * n + col, max_row * n + col);
                }
            }
            let mut pivot = augmented[i * n + i];
            if pivot.abs() < 1e-10 {
                let mut swapped = false;
                for k in (i + 1)..n {
                    if augmented[k * n + i].abs() > 1e-10 {
                        for col in 0..n {
                            augmented.swap(i * n + col, k * n + col);
                            result.data.swap(i * n + col, k * n + col);
                        }
                        pivot = augmented[i * n + i];
                        swapped = true;
                        break;
                    }
                }
                if !swapped {
                    // Singular matrix (determinant is 0)
                    return Matrix::zeros(n, n);
                }
            }

            // Normalize pivot row
            for j in 0..n {
                augmented[i * n + j] /= pivot;
                result.data[i * n + j] /= pivot;
            }

            // Eliminate other rows
            for k in 0..n {
                if k != i {
                    let factor = augmented[k * n + i];
                    for j in 0..n {
                        augmented[k * n + j] -= factor * augmented[i * n + j];
                        result.data[k * n + j] -= factor * result.data[i * n + j];
                    }
                }
            }
        }

        result
    }
}
