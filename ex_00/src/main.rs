mod structs;

use structs::Vector;
use structs::Matrix;

fn main() {
    let mut v: Matrix<u32> = Matrix::from([[0,1], [2, 3]]);
    let u: Matrix<u32> = Matrix::from([[0,1], [2, 3]]);


    v.add(&u);

    println!("{}", v);

    // if let Some(v) = v.to_matrix(2,2){
    //     println!("{}", v);
    // }
}
