mod structs;
mod funcs;

use structs::*;
use funcs::*;
use std::env;

fn ex_00() {
    /*
        Addition
    */

    //Vector
    let tests: Vec<(Vec<i32>, Vec<i32>)> = vec![
        (vec![5,7], vec![2,3]),
        (vec![1,2,3,4], vec![5,6,7,8]),
    ];
    println!("Vector Addition:");
    for (a,b) in tests{

        let mut u: Vector<i32> = Vector::from(&a);
        let v: Vector<i32> = Vector::from(&b);
        
        u.add(&v);
        println!("{:?}+{:?} = {}",a, b, u);
    }
    println!("");

    //Matrix
    let tests: Vec<(Vec<Vec<i32>>, Vec<Vec<i32>>)> = vec![
        (vec![vec![1,2], vec![3,4]], vec![vec![7,4], vec![-2,2]]),
    ];
    println!("Matrix Addition:");
    for (a,b) in tests{

        let mut u: Matrix<i32> = Matrix::from(&a);
        let v: Matrix<i32> = Matrix::from(&b);
        
        u.add(&v);
        println!("{:?} + {:?} = {}",a, b, u);
    }
    println!("");

    /*
        Subtraction
    */

    //Vector
    let tests: Vec<(Vec<i32>, Vec<i32>)> = vec![
        (vec![5,7], vec![2,3]),
        (vec![1,2,3,4], vec![5,6,7,8]),
    ];
    println!("Vector Subtraction:");
    for (a,b) in tests{

        let mut u: Vector<i32> = Vector::from(&a);
        let v: Vector<i32> = Vector::from(&b);
        
        u.sub(&v);
        println!("{:?} - {:?} = {}",a, b, u);
    }
    println!("");

    //Matrix
    let tests: Vec<(Vec<Vec<i32>>, Vec<Vec<i32>>)> = vec![
        (vec![vec![1,2], vec![3,4]], vec![vec![7,4], vec![-2,2]]),
    ];
    println!("Matrix Subtraction:");
    for (a,b) in tests{

        let mut u: Matrix<i32> = Matrix::from(&a);
        let v: Matrix<i32> = Matrix::from(&b);
        
        u.sub(&v);
        println!("{:?} - {:?} = {}",a, b, u);
    }
    println!("");

    /*
        Scalar multiplication
    */

    //Vector
    let tests: Vec<(Vec<f32>, f32)> = vec![
        (vec![5.,7.], 2.),
        (vec![1.,2.,3.,4.], 2.),
    ];
    println!("Vector Scalar multiplication:");
    for (a,b) in tests{

        let mut u: Vector<f32> = Vector::from(&a);
        
        u.scl(b);
        println!("{:?} * {:?} = {}",a, b, u);
    }
    println!("");

    //Matrix
    let tests: Vec<(Vec<Vec<f32>>, f32)> = vec![
        (vec![vec![1.,2.], vec![3.,4.]], 2.0),
    ];
    println!("Matrix Scalar multiplication:");
    for (a,b) in tests{

        let mut u: Matrix<f32> = Matrix::from(&a);
        
        u.scl(b);
        println!("{:?} * {:?} = {}",a, b, u);
    }
    println!("");
    
}

fn ex_01() {
    let e1 = Vector::from([1., 0., 0.]);
    let e2 = Vector::from([0., 1., 0.]);
    let e3 = Vector::from([0., 0., 1.]);

    let v1 = Vector::from([1., 2., 3.]);
    let v2 = Vector::from([0., 10., -100.]);

    println!("{}", linear_combination::<f32>(&[e1, e2, e3], &[10., -2., 0.5]));
    println!("{}", linear_combination::<f32>(&[v1, v2], &[10., -2.]));
}

fn ex_02() {
    println!("{}", lerp(0., 1., 0.));
    println!("{}", lerp(0., 1., 1.));
    println!("{}", lerp(0., 1., 0.5));
    println!("{}", lerp(21., 42., 0.3));

    println!("{}", lerp(Vector::from([2., 1.]), Vector::from([4., 2.]), 0.3));
    println!("{}", lerp(Matrix::from([[2., 1.], [3., 4.]]), Matrix::from([[20.,10.], [30., 40.]]), 0.5));
}

fn ex_03() {
    let tests: Vec<(Vec<i32>, Vec<i32>)> = vec![
        (vec![0,0], vec![1,1]),
        (vec![1,1], vec![1,1]),
        (vec![-1,6], vec![3,2]),
    ];
    println!("Vector Dot Product:");
    for (a,b) in tests{

        let u: Vector<i32> = Vector::from(&a);
        let v: Vector<i32> = Vector::from(&b);
        
        let r = u.dot(v);
        println!("{:?} . {:?} = {}",a, b, r);
    }
}

fn ex_04() {
    let tests: Vec<Vec<f64>> = vec![
        vec![0.,0.,0.],
        vec![1.,2., 3.],
        vec![-1.,-2.],
    ];
    for v in tests{
        let u = Vector::from(&v);
        println!("{}, {}, {}", u.norm_1(), u.norm(), u.norm_inf());
    }
}

fn ex_05() {
    let tests: Vec<(Vec<f32>, Vec<f32>)> = vec![
        (vec![1., 0.], vec![1., 0.]),
        (vec![1., 0.], vec![0., 1.]),
        (vec![-1., 1.], vec![1., -1.]),
        (vec![2., 1.], vec![4., 2.]),
        (vec![1., 2., 3.], vec![4., 5., 6.]),
    ];
    for (a,b) in tests{
        let u = Vector::from(&a);
        let v = Vector::from(&b);
        println!("{}", angle_cos(&u, &v));
    }
}

fn ex_06() {
    let tests: Vec<(Vec<f32>, Vec<f32>)> = vec![
        (vec![0., 0., 1.], vec![1., 0., 0.]),
        (vec![1., 2., 3.], vec![4., 5., 6.]),
        (vec![4., 2., -3.], vec![-2., -5., 16.]),
    ];
    for (a,b) in tests{
        let u = Vector::from(&a);
        let v = Vector::from(&b);
        println!("{:?} x {:?} = {}", a, b, cross_product(&u, &v));
    }
}

fn ex_07() {

    let tests: Vec<(Vec<Vec<f32>>, Vec<f32>)> = vec![
        (vec![vec![1.,0.], vec![0.,1.]], vec![4., 2.]),
        (vec![vec![2.,0.], vec![0.,2.]], vec![4., 2.]),
        (vec![vec![2.,-2.], vec![-2.,2.]], vec![4., 2.]),
    ];
    for (a,b) in tests{
        let u = Matrix::from(&a);
        let v = Vector::from(&b);
        println!("{}", u.mul_vec(&v));
    }

    println!("");
    let tests: Vec<(Vec<Vec<f32>>, Vec<Vec<f32>>)> = vec![
        (vec![vec![1.,0.], vec![0.,1.]], vec![vec![1.,0.], vec![0.,1.]]),
        (vec![vec![1.,0.], vec![0.,1.]], vec![vec![2.,1.], vec![4.,2.]]),
        (vec![vec![3.,-5.], vec![6.,8.]], vec![vec![2.,1.], vec![4.,2.]]),
    ];
    for (a,b) in tests{
        let u = Matrix::from(&a);
        let v = Matrix::from(&b);
        println!("{}", u.mul_mat(&v));
    }

}

fn ex_08() {
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1.,0.], vec![0.,1.]],
        vec![vec![2.,-5.,0.], vec![4.,3.,7.], vec![-2.,3.,4.]],
        vec![vec![-2.,-8.,4.], vec![1.,-23.,4.], vec![0.,6.,4.]],
        ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.trace());
    }
}

fn ex_09(){
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1.,0.], vec![0.,1.]],
        vec![vec![2.,-5.,0.], vec![4.,3.,7.], vec![-2.,3.,4.]],
        vec![vec![-2.,-8.,4.], vec![1.,-23.,4.], vec![0.,6.,4.]],
    ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.transpose());
    }
}

fn ex_10(){
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1., 0.,0.], vec![0., 1., 0.], vec![0., 0., 1.]],
        vec![vec![1.,2.], vec![3.,4.]],
        vec![vec![1.,2.], vec![2.,4.]],
        vec![vec![8., 5., -2., 4., 28.], vec![4., 2.5, 20., 4., -4.], vec![8., 5., 1., 4., 17.]],
    ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.row_echelon());
    }
}

fn ex_11(){
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1.,-1.], vec![-1.,1.]],
        vec![vec![2.,0.,0.], vec![0.,2.,0.], vec![0.,0.,2.]],
        vec![vec![8.,5.,-2.], vec![4.,7.,20.], vec![7.,6.,1.]],
        vec![vec![8.,5.,-2., 4.], vec![ 4., 2.5, 20., 4.], vec![ 8., 5., 1., 4.], vec![28., -4., 17., 1.]],
    ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.determinant());
    }
}
fn ex_12(){
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1.,0.,0.], vec![0.,1.,0.], vec![0.,0.,1.]],
        vec![vec![2.,0.,0.], vec![0.,2.,0.], vec![0.,0.,2.]],
        vec![vec![8.,5.,-2.], vec![4.,7.,20.], vec![7.,6.,1.]],
    ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.inverse().unwrap());
    }
}

fn ex_13(){
    let tests: Vec<Vec<Vec<f32>>> = vec![
        vec![vec![1.,0.,0.], vec![0.,1.,0.], vec![0.,0.,1.]],
        vec![vec![1., 2.,0.,0.], vec![2., 4., 0., 0.], vec![-1., 2., 1., 1.]],
        vec![vec![8.,5.,-2.], vec![4.,7.,20.], vec![7.,6.,1.], vec![21., 18.,7.]]
    ];
    for m in tests{
        let u = Matrix::from(&m);
        println!("{}", u.rank());
    }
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
            "11" | "ex_11" => ex_11(),
            "12" | "ex_12" => ex_12(),
            "13" | "ex_13" => ex_13(),
            _ => println!("There's no such exercise")
        }
    }
}
