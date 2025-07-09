use std::fmt::Display;
use std::fmt::Formatter;

struct Vector<K> {
    data: Vec::<K>,
}

impl <K: std::clone::Clone> Vector<K>{
    fn new() -> Self{
        Self {
            data: vec!(),
        }
    }
}

impl<K: std::clone::Clone, const N: usize> From<[K; N]> for Vector<K>{
    fn from(origin: [K; N]) -> Vector<K>{
        Self{
            data: Vec::from(origin),
        }
    }
}

impl <K: std::fmt::Debug> Display for Vector<K>{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{:?}", self.data)
    }
}

impl <K: Clone> Vector<K> {
    fn size(&self) -> usize {
        self.data.len()
    }

    fn to_matrix(&self, x: usize, y: usize) -> Option<Matrix<K>>{   
        let len = self.size();
        
        if x * y != len{
            return None;
        }

        let mut mx: Vec<Vec<K>> = vec!();
        let mut my: Vec<K> = vec!();
        
        for i in 0..len{
            if i > 0 && i % y == 0 {
                mx.push(my);
                my = vec!();
            }
            my.push(self.data[i].clone());
        }
        mx.push(my.clone());
        Some(
            Matrix{
                data: mx,
            }
        )
    }
}

struct Matrix<K> {
    data: Vec<Vec::<K>>,
}

impl <K: std::clone::Clone> Matrix<K>{
    fn new() -> Self{
        Self {
            data: vec!(),
        }
    }
}

impl<K: std::clone::Clone, const X: usize, const Y: usize> From<[[K; Y]; X]> for Matrix<K>{
    fn from(origin: [[K; Y]; X]) -> Matrix<K>{
        let mut vec: Vec<Vec<K>> = vec!();
        for i in 0..X{
            vec.push(Vec::from(origin[i].clone()));
        }
        Self{
            data: vec,
        }
    }
}

impl <K: std::fmt::Debug> Display for Matrix<K>{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        write!(f, "{:?}", self.data)
    }
}

impl <K: std::clone::Clone> Matrix<K> {
    fn shape(&self) -> (usize, usize) {
        let x = self.data.len();
        let y = self.data[0].len();
        (x,y)
    }

    fn is_square(&self) -> bool{
        let x = self.data.len();
        let y = self.data[0].len();
        x == y
    }

    fn to_vector(&self) -> Vector<K>{
        let mut v: Vec<K> = vec!();
        for x in &self.data{
            for y in x{
                v.push((*y).clone());
            }
        }
        Vector{
            data: v,
        }
    }
}

fn main() {
    let v: Vector<u32> = Vector::from([0,1, 2, 3]);

    if let Some(m) = v.to_matrix(2,2){
        println!("{}", m);
    }
}
