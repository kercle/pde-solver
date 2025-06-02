use num_traits::Float;

use crate::linalg::{MatCoo, VecN};

pub type PreconditionerFn<T> = dyn Fn(&MatCoo<T>, &VecN<T>) -> VecN<T>;

pub fn jacobi<T: Float>(a: &MatCoo<T>, r: &VecN<T>) -> VecN<T> {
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
