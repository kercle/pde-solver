use num_traits::Float;

use crate::linalg::{VecN, sparse::MatCoo};

pub fn solve_cg<T: Float + std::fmt::Debug>(
    a: MatCoo<T>,
    b: VecN<T>,
    tol: T,
    max_iter: usize,
    preconditioner: Option<&dyn Fn(&MatCoo<T>, &VecN<T>) -> VecN<T>>,
) -> VecN<T> {
    let mut x = VecN::zeros(a.cols());
    let mut r = b.clone();
    let mut z = preconditioner.map_or(r.clone(), |f| f(&a, &r));
    let mut p = z.clone();

    let mut rsold = r.dot(&z);

    for _ in 0..max_iter {
        let ap = &a * &p;

        let alpha = rsold / p.dot(&ap);

        x = &x + &p * alpha;
        r = &r - &ap * alpha;

        let rsnew = r.dot(&r);
        if rsnew < tol * tol {
            break;
        }

        z = preconditioner.map_or(r.clone(), |f| f(&a, &r));
        let rsnew = r.dot(&z);
        let beta = rsnew / rsold;
        p = &z + &p * beta;
        rsold = rsnew;
    }

    x
}

pub fn solve_cgs<T: Float + std::fmt::Debug>(
    a: MatCoo<T>,
    b: VecN<T>,
    tol: T,
    max_iter: usize,
    preconditioner: Option<&dyn Fn(&MatCoo<T>, &VecN<T>) -> VecN<T>>,
) -> VecN<T> {
    let n = a.cols();
    let mut x = VecN::zeros(n);
    let mut r = &b - &(&a * &x);
    let r_tld = r.clone();

    let mut p = r.clone();
    let mut u = r.clone();
    let mut q = VecN::zeros(n);

    let mut rho = r_tld.dot(&r);
    let mut rho_old = T::zero();

    for k in 0..max_iter {
        if rho.abs() < T::epsilon() {
            break;
        }

        if k > 0 {
            let beta = rho / rho_old;
            u = &r + &q * beta;
            let p_beta_square = &p * (beta * beta);
            p = &u + &(&q * beta);
            p = &p + &p_beta_square;
        }

        let p_hat = preconditioner.map_or(p.clone(), |f| f(&a, &p));
        let v = &a * &p_hat;
        let alpha = rho / r_tld.dot(&v);

        q = &u - &v * alpha;
        let d = &u + &q;

        let d_hat = preconditioner.map_or(d.clone(), |f| f(&a, &d));
        x = &x + &d_hat * alpha;

        let ad = &a * &d_hat;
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
    use crate::linalg::{VecN, solvers::preconditioners, sparse::MatCoo};

    #[test]
    fn test_solve_cgs_3x3_symmtric() {
        let tol = 1e-6;
        let max_iter = 1000;

        let a = MatCoo::from_dense_slice(&[
            vec![1.0, 2.0, 0.0],
            vec![2.0, 5.0, 1.0],
            vec![0.0, 1.0, 3.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0]);
        let expected = VecN::from_slice(&[8.0, -3.0, 3.0]);

        // CG without preconditioner
        let x = solve_cg(a.clone(), b.clone(), tol, max_iter, None);
        assert!((&x - &expected).norm_l2() < tol);

        // CG with Jacobi preconditioner
        let x = solve_cg(
            a.clone(),
            b.clone(),
            tol,
            max_iter,
            Some(&preconditioners::jacobi),
        );
        assert!((&x - &expected).norm_l2() < tol);

        // CGS without preconditioner
        let x = solve_cgs(a.clone(), b.clone(), tol, max_iter, None);
        assert!((&x - &expected).norm_l2() < tol);

        // CGS with Jacobi preconditioner
        let x = solve_cgs(
            a.clone(),
            b.clone(),
            tol,
            max_iter,
            Some(&preconditioners::jacobi),
        );
        dbg!(&x);
        assert!((&x - &expected).norm_l2() < tol);
    }

    #[test]
    fn test_solve_cgs_5x5_asymmetric() {
        let tol = 1e-6;
        let max_iter = 100;

        let a = MatCoo::from_dense_slice(&[
            vec![1.0, 2.0, 0.0, 0.0, 0.0],
            vec![2.0, 5.0, 1.0, 0.0, 0.0],
            vec![0.0, 1.0, 3.0, 4.0, 0.0],
            vec![0.0, 0.0, 4.0, 6.0, 2.0],
            vec![1.0, 2.0, 3.0, 4.0, 5.0],
        ]);
        let b = VecN::from_slice(&[2.0, 4.0, 6.0, 8.0, 10.0]);
        let expected = VecN::from_slice(&[-4.0, 3.0, -3.0, 3.0, 1.0]);

        let x = solve_cgs(a.clone(), b.clone(), tol, max_iter, None);
        assert!((&x - &expected).norm_l2() < tol);

        let x = solve_cgs(
            a.clone(),
            b.clone(),
            tol,
            max_iter,
            Some(&preconditioners::jacobi),
        );
        assert!((&x - &expected).norm_l2() < tol);
    }

    #[test]
    fn test_solve_cgs_3x3_ill_conditioned() {
        let tol = 1e-6;
        let max_iter = 1000;

        let a = MatCoo::from_dense_slice(&[
            vec![11.0, 10.0, 14.0],
            vec![12.0, 11.0, -13.0],
            vec![14.0, 13.0, -66.0],
        ]);
        let b = VecN::from_slice(&[1.001, 0.999, 1.001]);
        let expected = VecN::from_slice(&[-0.683, 0.843, 0.006]);

        let x = solve_cgs(
            a.clone(),
            b.clone(),
            tol,
            max_iter,
            Some(&preconditioners::jacobi),
        );
        assert!((&x - &expected).norm_l2() < tol);

        let b = VecN::from_slice(&[1.0, 1.0, 1.0]);
        let expected = VecN::from_slice(&[1.0, -1.0, 0.0]);

        let x = solve_cgs(
            a.clone(),
            b.clone(),
            tol,
            max_iter,
            Some(&preconditioners::jacobi),
        );
        assert!((&x - &expected).norm_l2() < tol);
    }
}
