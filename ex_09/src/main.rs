mod structs;
mod funcs;

use structs::*;
use funcs::*;

fn main() {
let u = Matrix::from([
[1., 0.],
[0., 1.],
]);
println!("{}", u.transpose());
let u = Matrix::from([
[2., -5., 0.],
[4., 3., 7.],
[-2., 3., 4.],
]);
println!("{}", u.transpose());
let u = Matrix::from([
[-2., -8., 4.],
[1., -23., 4.],
[0., 6., 4.],
]);
println!("{}", u.transpose());

let u = Matrix::from([
[1., 2., 3.],
[4., 5., 6.],
]);
println!("{}", u.transpose());
}
