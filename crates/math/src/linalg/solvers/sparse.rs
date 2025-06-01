use num_traits::{Float};

use crate::linalg::{VecN, sparse::MatCoo};

pub fn solve_cgs<T: Float + std::fmt::Debug>(a: MatCoo<T>, b: VecN<T>, tol: T, max_iter: usize) -> VecN<T> {
    let mut x = VecN::zeros(a.cols());
    let mut r = b.clone();
    let mut p = r.clone();

    let mut rsold = r.dot(&r);

    for _ in 0..max_iter {
        let ap = &a * &p;

        let alpha = rsold / p.dot(&ap);

        x = &x + &p * alpha;
        r = &r - &ap * alpha;

        let rsnew = r.dot(&r);
        if rsnew.sqrt() < tol {
            break;
        }

        let beta = rsnew / rsold;
        p = &r + &p * beta;

        rsold = rsnew;
    }

    x
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::{VecN, sparse::MatCoo};

    #[test]
    fn test_solve_cgs() {
        let a = MatCoo::from_dense_slice(&[
            vec![1.0, 2.0, 0.0],
            vec![2.0, 5.0, 1.0],
            vec![0.0, 1.0, 3.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0]);
        let tol = 1e-6;
        let max_iter = 1000;

        let x = solve_cgs(a, b, tol, max_iter);

        let expected = VecN::from_slice(&[8.0, -3.0, 3.0]);
        assert!((x[0] - expected[0]).abs() < tol);
    }
}
