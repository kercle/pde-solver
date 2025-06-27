use num_traits::Float;

use crate::linalg::{VecN, dense::MatDense};

pub fn cholesky_decomposition<T: Float>(a: MatDense<T>) -> MatDense<T> {
    let n = a.cols();
    let mut l = MatDense::new(n, n);

    for i in 0..n {
        for j in 0..=i {
            let mut sum = T::zero();
            for k in 0..j {
                sum = sum + l[(i, k)] * l[(j, k)];
            }
            if i == j {
                l[(i, j)] = (a[(i, i)] - sum).sqrt();
            } else {
                l[(i, j)] = (a[(i, j)] - sum) / l[(j, j)];
            }
        }
    }

    l
}

pub fn solve_cholesky_precomputed<T: Float>(l: MatDense<T>, b: VecN<T>) -> VecN<T> {
    let n = l.cols();

    // Solve L * y = b
    let mut y = VecN::zeros(n);
    for i in 0..n {
        let mut sum = T::zero();
        for j in 0..i {
            sum = sum + l[(i, j)] * y[j];
        }
        y[i] = (b[i] - sum) / l[(i, i)];
    }

    // Solve L^T * x = y
    let mut x = VecN::zeros(n);
    for i in (0..n).rev() {
        let mut sum = T::zero();
        for j in (i + 1)..n {
            sum = sum + l[(j, i)] * x[j];
        }
        x[i] = (y[i] - sum) / l[(i, i)];
    }

    x
}

pub fn solve_cholesky<T: Float>(a: MatDense<T>, b: VecN<T>) -> VecN<T> {
    let l = cholesky_decomposition(a);
    solve_cholesky_precomputed(l, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::VecN;

    #[test]
    fn test_solve_cgs_3x3_symmtric() {
        let tol = 1e-6;

        let a = MatDense::from_slice(&[
            vec![1.0, 2.0, 0.0],
            vec![2.0, 5.0, 1.0],
            vec![0.0, 1.0, 3.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0]);
        let expected = VecN::from_slice(&[8.0, -3.0, 3.0]);

        // Cholesky decomposition
        let x = solve_cholesky(a.clone(), b.clone());
        assert!((&x - &expected).norm_l2() < tol);
    }

    #[test]
    fn test_cholesky_decomposition_5x5() {
        let a = MatDense::from_slice(&[
            vec![8.0, 12.0, 16.0, 8.0, 10.0],
            vec![12.0, 37.0, 43.0, 27.0, 0.0],
            vec![16.0, 43.0, 98.0, 64.0, 2.0],
            vec![8.0, 27.0, 64.0, 50.0, 1.0],
            vec![10.0, 0.0, 2.0, 1.0, 30.0],
        ]);

        let l = cholesky_decomposition(a.clone());
        dbg!(&l);

        // Check if L * L^T equals A
        let l_t = l.transpose();
        let a_reconstructed = &l * &l_t;
        assert!(
            (&a_reconstructed - &a).norm_l2() < 1e-6,
            "Cholesky decomposition did not reconstruct the original matrix"
        );
    }

    #[test]
    fn test_solve_cholesky_10x10() {
        let tol = 1e-5;

        let a = MatDense::from_slice(&[
            vec![8.0, 12.0, 16.0, 8.0, 10.0],
            vec![12.0, 37.0, 43.0, 27.0, 0.0],
            vec![16.0, 43.0, 98.0, 64.0, 2.0],
            vec![8.0, 27.0, 64.0, 50.0, 1.0],
            vec![10.0, 0.0, 2.0, 1.0, 30.0],
        ]);
        let b = VecN::from_slice(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        let expected = VecN::from_slice(&[-3.48888, 1.02316, 0.521992, -0.608736, 1.31512]);

        let x = solve_cholesky(a.clone(), b.clone());
        dbg!(&x);
        assert!(
            (&x - &expected).norm_l2() < tol,
            "Cholesky solution did not match expected result"
        );
    }
}
