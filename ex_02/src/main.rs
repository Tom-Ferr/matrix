mod structs;
mod funcs;

use structs::*;
use funcs::*;

fn main() {
    let e1 = Vector::from([1., 0., 0.]);
    let e2 = Vector::from([0., 1., 0.]);
    let e3 = Vector::from([0., 0., 1.]);

    let v1 = Vector::from([1., 2., 3.]);
    let v2 = Vector::from([0., 10., -100.]);
    println!("{}", linear_combination::<f32>(&[e1, e2, e3], &[10., -2., 0.5]));
    println!("{}", lerp(21., 42., 0.3));
    println!("{}", lerp(Vector::from([2., 1.]), Vector::from([4., 2.]), 0.3));
    println!("{}", lerp(Matrix::from([[2., 1.], [3., 4.]]), Matrix::from([[20.,10.], [30., 40.]]), 0.5))
}
