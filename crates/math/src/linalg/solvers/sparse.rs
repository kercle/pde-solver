use num_traits::Float;

use crate::linalg::{VecN, sparse::MatCoo};

fn jacobi_preconditioner<T: Float>(a: &MatCoo<T>, r: &VecN<T>) -> VecN<T> {
    let diag = a.diag();
    let mut z = VecN::zeros(r.dim());

    assert_eq!(
        diag.dim(),
        r.dim(),
        "Dimension mismatch in Jacobi preconditioner"
    );

    for i in 0..r.dim() {
        if diag[i] != T::zero() {
            z[i] = r[i] / diag[i];
        } else {
            z[i] = r[i];
        }
    }

    z
}

pub fn solve_cg<T: Float + std::fmt::Debug>(
    a: MatCoo<T>,
    b: VecN<T>,
    tol: T,
    max_iter: usize,
) -> VecN<T> {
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
        if rsnew < tol * tol {
            break;
        }

        let beta = rsnew / rsold;
        p = &r + &p * beta;

        rsold = rsnew;
    }

    x
}

pub fn solve_cgs<T: Float + std::fmt::Debug>(
    a: MatCoo<T>,
    b: VecN<T>,
    tol: T,
    max_iter: usize,
) -> VecN<T> {
    let n = a.cols();
    let mut x = VecN::zeros(n);
    let mut r = &b - &(&a * &x);
    let r_tld = r.clone();

    let mut p = r.clone();
    let mut q = VecN::zeros(n);
    let mut u = r.clone();

    let mut rho = r_tld.dot(&r);
    let mut rho_old = T::zero();

    for k in 0..max_iter {
        if rho.abs() < T::epsilon() {
            break;
        }

        if k > 0 {
            let beta = rho / rho_old;
            u = &r + &q * beta;

            let beta_sq_term = &p * (beta * beta);
            p = &u + &(&q * beta);
            p = &p + &beta_sq_term;
        }

        let v = &a * &p;
        let alpha = rho / r_tld.dot(&v);

        q = &u - &v * alpha;
        let d = &u + &q;
        x = &x + &d * alpha;
        let ad = &a * &d;
        r = &r - &ad * alpha;

        if r.dot(&r) < tol * tol {
            break;
        }

        rho_old = rho;
        rho = r_tld.dot(&r);
    }

    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::{VecN, sparse::MatCoo};

    #[test]
    fn test_solve_cgs_3x3_symmtric() {
        let a = MatCoo::from_dense_slice(&[
            vec![1.0, 2.0, 0.0],
            vec![2.0, 5.0, 1.0],
            vec![0.0, 1.0, 3.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0]);
        let tol = 1e-6;
        let max_iter = 1000;

        let x = solve_cgs(a.clone(), b.clone(), tol, max_iter);

        let expected = VecN::from_slice(&[8.0, -3.0, 3.0]);
        assert!((&x - &expected).norm2() < tol);

        let x = solve_cg(a, b, tol, max_iter);
        assert!((&x - &expected).norm2() < tol);
    }

    #[test]
    fn test_solve_cgs_5x5_asymmetric() {
        let a = MatCoo::from_dense_slice(&[
            vec![1.0, 2.0, 0.0, 0.0, 0.0],
            vec![2.0, 5.0, 1.0, 0.0, 0.0],
            vec![0.0, 1.0, 3.0, 4.0, 0.0],
            vec![0.0, 0.0, 4.0, 6.0, 2.0],
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0, 8.0, 10.0]);
        let tol = 1e-6;
        let max_iter = 100;

        let x = solve_cgs(a, b.clone(), tol, max_iter);

        let expected = VecN::from_slice(&[-4.0, 3.0, -3.0, 3.0, 1.0]);
        assert!((&x - &expected).norm2() < tol);
    }
}
