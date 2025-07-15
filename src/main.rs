mod structs;
mod funcs;

use structs::*;
use funcs::*;
use std::env;

fn ex_00() {
    let mut v: Matrix<u32> = Matrix::from([[0,1], [2, 3]]);
    let u: Matrix<u32> = Matrix::from([[0,1], [2, 3]]);


    v.add(&u);

    println!("{}", v);

    // if let Some(v) = v.to_matrix(2,2){
    //     println!("{}", v);
    // }
}

fn ex_01() {
    let e1 = Vector::from([1., 0., 0.]);
    let e2 = Vector::from([0., 1., 0.]);
    let e3 = Vector::from([0., 0., 1.]);

    let v1 = Vector::from([1., 2., 3.]);
    let v2 = Vector::from([0., 10., -100.]);
    println!("{}", linear_combination::<f32>(&[e1, e2, e3], &[10., -2., 0.5]));
}

fn ex_02() {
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

fn ex_03() {
    let mut u = Vector::from([0., 0.]);
    let v = Vector::from([1., 1.]);
    println!("{}", u.dot(v));

    let mut u = Vector::from([1., 1.]);
    let v = Vector::from([1., 1.]);
    println!("{}", u.dot(v));

    let mut u = Vector::from([-1., 6.]);
    let v = Vector::from([3., 2.]);
    println!("{}", u.dot(v));
}

fn ex_04() {
    let u = Vector::from([0., 0., 0.]);
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 0.0, 0.0, 0.0
    let u = Vector::from([1., 2., 3.]);
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 6.0, 3.74165738, 3.0
    let u = Vector::from([-1., -2.]);
    println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    // 3.0, 2.236067977, 2.0
}

fn ex_05() {
    let u = Vector::from([1., 0.]);
    let v = Vector::from([1., 0.]);
    println!("{}", angle_cos(&u, &v));
    // 1.0
    let u = Vector::from([1., 0.]);
    let v = Vector::from([0., 1.]);
    println!("{}", angle_cos(&u, &v));
    // 0.0
    let u = Vector::from([-1., 1.]);
    let v = Vector::from([ 1., -1.]);
    println!("{}", angle_cos(&u, &v));
    // -1.0
    let u = Vector::from([2., 1.]);
    let v = Vector::from([4., 2.]);
    println!("{}", angle_cos(&u, &v));
    // 1.0
    let u = Vector::from([1., 2., 3.]);
    let v = Vector::from([4., 5., 6.]);
    println!("{}", angle_cos(&u, &v));
    // 0.974631846
}

fn ex_06() {
    let u = Vector::from([0., 0., 1.]);
    let v = Vector::from([1., 0., 0.]);
    println!("{}", cross_product(&u, &v));
    // [0.]
    // [1.]
    // [0.]
    let u = Vector::from([1., 2., 3.]);
    let v = Vector::from([4., 5., 6.]);
    println!("{}", cross_product(&u, &v));
    // [-3.]
    // [6.]
    // [-3.]
    let u = Vector::from([4., 2., -3.]);
    let v = Vector::from([-2., -5., 16.]);
    println!("{}", cross_product(&u, &v));
    // [17.]
    // [-58.]
    // [-16.]
}

fn ex_07() {
    let u = Matrix::from([
    [1., 0.],
    [0., 1.],
    ]);
    let v = Vector::from([4., 2.]);
    println!("{}", u.mul_vec(&v));
    // [4.]
    // [2.]
    let u = Matrix::from([
    [2., 0.],
    [0., 2.],
    ]);
    let v = Vector::from([4., 2.]);
    println!("{}", u.mul_vec(&v));
    // [8.]
    // [4.]
    let u = Matrix::from([
    [2., -2.],
    [-2., 2.],
    ]);
    let v = Vector::from([4., 2.]);
    println!("{}", u.mul_vec(&v));
    // [4.]
    // [-4.]




    let u = Matrix::from([
    [1., 0.],
    [0., 1.],
    ]);
    let v = Matrix::from([
    [1., 0.],
    [0., 1.],
    ]);

    println!("{}", u.mul_mat(&v));
    // [1., 0.]
    // [0., 1.]
    let u = Matrix::from([
    [1., 0.],
    [0., 1.],
    ]);
    let v = Matrix::from([
    [2., 1.],
    [4., 2.],
    ]);
    println!("{}", u.mul_mat(&v));
    // [2., 1.]
    // [4., 2.]
    let u = Matrix::from([
    [3., -5.],
    [6., 8.],
    ]);
    let v = Matrix::from([
    [2., 1.],
    [4., 2.],
    ]);
    println!("{}", u.mul_mat(&v));
    // [-14., -7.]
    // [44., 22.]
}

fn ex_08() {
    let u = Matrix::from([
    [1., 0.],
    [0., 1.],
    ]);
    println!("{}", u.trace());
    // 2.0
    let u = Matrix::from([
    [2., -5., 0.],
    [4., 3., 7.],
    [-2., 3., 4.],
    ]);
    println!("{}", u.trace());
    // 9.0
    let u = Matrix::from([
    [-2., -8., 4.],
    [1., -23., 4.],
    [0., 6., 4.],
    ]);
    println!("{}", u.trace());
    // -21.0
}

fn ex_09(){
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

fn ex_10(){
    let u = Matrix::from([
    [1., 0., 0.],
    [0., 1., 0.],
    [0., 0., 1.],
    ]);
    println!("{}", u.row_echelon());
    // [1.0, 0.0, 0.0]
    // [0.0, 1.0, 0.0]
    // [0.0, 0.0, 1.0]
    let u = Matrix::from([
    [1., 2.],
    [3., 4.],
    ]);
    println!("{}", u.row_echelon());
    // [1.0, 0.0]
    // [0.0, 1.0]
    let u = Matrix::from([
    [1., 2.],
    [2., 4.],
    ]);
    println!("{}", u.row_echelon());
    // [1.0, 2.0]
    // [0.0, 0.0]
    let u = Matrix::from([
    [8., 5., -2., 4., 28.],
    [4., 2.5, 20., 4., -4.],
    [8., 5., 1., 4., 17.],
    ]);
    println!("{}", u.row_echelon());
    // [1.0, 0.625, 0.0, 0.0, -12.1666667]
    // [0.0, 0.0, 1.0, 0.0, -3.6666667]
    // [0.0, 0.0, 0.0, 1.0, 29.5 ]
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2{
        println!("Please insert an exercise as an argument.\nexample: \"cargo run -- ex_00\" or \"cargo run -- 0\"");
    }
    else{
        match &args[1] as &str{
            "0" | "ex_00" => ex_00(),
            "1" | "ex_01" => ex_01(),
            "2" | "ex_02" => ex_02(),
            "3" | "ex_03" => ex_03(),
            "4" | "ex_04" => ex_04(),
            "5" | "ex_05" => ex_05(),
            "6" | "ex_06" => ex_06(),
            "7" | "ex_07" => ex_07(),
            "8" | "ex_08" => ex_08(),
            "9" | "ex_09" => ex_09(),
            "10" | "ex_10" => ex_10(),
            _ => println!("There's no such exercise")
        }
    }
}
