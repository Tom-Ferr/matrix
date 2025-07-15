use std::fmt::Display;
use std::fmt::Formatter;
use std::ops::{AddAssign, MulAssign, SubAssign};

#[derive(Clone)]
pub struct Vector<K> {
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
    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn to_matrix(&self, x: usize, y: usize) -> Option<Matrix<K>>{   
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

impl<K> Vector<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> +,
{
    pub fn add(&mut self, v: &Vector<K>){
        let v_size = v.size();
        if v_size != self.size(){
            panic!("Vectors are not with the same size")
        }
        for i in 0..v_size {
            self.data[i] += &v.data[i];
        }
    }

    pub fn sub(&mut self, v: &Vector<K>){
        let v_size = v.size();
        if v_size != self.size(){
            panic!("Vectors are not with the same size")
        }
        for i in 0..v_size {
            self.data[i] -= &v.data[i];
        }
    }

    pub fn scl(&mut self, a: K){
        for i in 0..self.size() {
            self.data[i] *= &a;
        }
    }
}

impl<K> Vector<K>
where K: Clone + Default + Into<f32> +
for<'a> std::ops::AddAssign<&'a K> +
for<'a> std::ops::Mul<&'a K, Output = K>,
{
    pub fn dot(&self, v: Vector<K>) -> K{
        let v_size = v.size();
        if v_size != self.size(){
            panic!("Vectors are not with the same size")
        }

        let mut ret: K = K::default();
        for i in 0..v_size{
            ret += &(self.data[i].clone() * &v.data[i]);
        }
        ret
    }
}

impl<K> Vector<K>
where K: Clone + Default + Into<f32> +
for<'a> std::ops::AddAssign<&'a K> +
for<'a> std::ops::Mul<&'a K, Output = K> + 
std::ops::Neg<Output = K> +
num_traits::Pow<f32, Output = K> +
std::cmp::PartialOrd
{

    pub fn norm_1(&self) -> K{
        let mut ret: K = K::default();

        for i in 0..self.size(){
            ret += &self.data[i];
        }
        if ret < K::default() {
            ret = -ret;
        }
        ret
    }

    pub fn norm(&self) -> K{
        let mut ret = self.dot(self.clone());
        ret.pow(0.5)
    }

    pub fn norm_inf(&self) -> K{
        let mut max: K = K::default();

        for i in 0..self.size(){
            let mut n = self.data[i].clone();
            if self.data[i] < K::default() {
                n = -n;
            }
            if n > max{
                max = n;
            }
        }
        max
    }
}

impl<K> AddAssign for Vector<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn add_assign(&mut self, rhs: Self){
        self.add(&rhs);
    }
}

impl<K> SubAssign for Vector<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn sub_assign(&mut self, rhs: Self){
        self.sub(&rhs);
    }
}
impl<K> MulAssign<K> for Vector<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn mul_assign(&mut self, rhs: K){
        self.scl(rhs);
    }
}




#[derive(Clone)]
pub struct Matrix<K> {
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
    pub fn shape(&self) -> (usize, usize) {
        let x = self.data.len();
        let y = self.data[0].len();
        (x,y)
    }

    pub fn is_square(&self) -> bool{
        let x = self.data.len();
        let y = self.data[0].len();
        x == y
    }

    pub fn to_vector(&self) -> Vector<K>{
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

impl<K> Matrix<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,
{
    pub fn add(&mut self, m: &Matrix<K>){
        let m_shape = m.shape();
        if m_shape != self.shape(){
            panic!("Matrices are not with the same size")
        }

        let x = m_shape.0;
        let y = m_shape.1;

        for i in 0..x {
            for j in 0..y{
                self.data[i][j] += &m.data[i][j];
            }
        }
    }

    pub fn sub(&mut self, m: &Matrix<K>){
        let m_shape = m.shape();
        if m_shape != self.shape(){
            panic!("Matrices are not with the same size")
        }

        let x = m_shape.0;
        let y = m_shape.1;

        for i in 0..x {
            for j in 0..y{
                self.data[i][j] -= &m.data[i][j];
            }
        }
    }

    pub fn scl(&mut self, a: K){
        let shape = self.shape();

        let x = shape.0;
        let y = shape.1;

        for i in 0..x {
            for j in 0..y{
                self.data[i][j] *= &a;
            }
        }
    }
}

impl<K> AddAssign for Matrix<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn add_assign(&mut self, rhs: Self){
        self.add(&rhs);
    }
}

impl<K> SubAssign for Matrix<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn sub_assign(&mut self, rhs: Self){
        self.sub(&rhs);
    }
}
impl<K> MulAssign<K> for Matrix<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,{
    fn mul_assign(&mut self, rhs: K){
        self.scl(rhs);
    }
}

impl<K> Matrix::<K> 
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> +
for<'a> std::ops::Mul<&'a K, Output = K> +
Default + Copy, 
{
    pub fn mul_vec(&self, vec: &Vector::<K>) -> Vector::<K>{
        let shape = self.shape();
        let rows = shape.0;
        let columns = shape.1;
        if columns != vec.size(){
            panic!("Matrices are not with the same size")
        }
        let mut ret = vec.clone();

        for row in 0..rows{
            ret.data[row] = K::default();
            for column in 0..columns{
                let n: K = self.data[row][column] * &vec.data[column];
                ret.data[row] += &n
            }
        }
        ret
    }
    pub fn mul_mat(&self, mat: &Matrix::<K>) -> Matrix::<K>{
        let rows = self.shape().0;
        let columns = mat.shape().1;

        if self.shape().1 != mat.shape().0{
            panic!("Matrices are not with the same size")
        }

        let mut ret = Matrix::<K>::new();

        for row in 0..rows{
            let v: Vec<K> = vec!();
            ret.data.push(v);
            for column in 0..columns{
                ret.data[row].push(K::default());
                for y in 0..columns{
                    let n: K = self.data[row][y] * &mat.data[y][column];
                    ret.data[row][column] += &n
                }
            }
        }
        ret
    }

    pub fn trace(&self) -> K{
        if !self.is_square(){
            panic!("Matrix is not a square");
        }

        let shape = self.shape();

        let mut ret = K::default();
        for i in 0..shape.0{
            ret += &self.data[i][i];
        }
        ret
    }
}

impl<K> Matrix::<K> 
where K: Clone,
{
    pub fn transpose(&self) -> Matrix::<K>{
        let shape = self.shape();
        let rows = shape.1;
        let columns = shape.0;

        let mut ret = Matrix::<K>::new();
        
        for x in 0..rows{
            let v: Vec<K> = vec!();
            ret.data.push(v);
            for y in 0..columns{
                ret.data[x].push(self.data[y][x].clone());
            }
        }
        ret
    }
}

impl<K> Matrix::<K> 
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> +
for<'a> std::ops::Div<&'a K, Output = K> +
Default + Copy + std::cmp::PartialEq, 
{
    pub fn row_echelon(&self) -> Matrix::<K>{
        if !self.is_square(){
            panic!("Matrix is not a square")
        }

        let mut mat = self.clone();
        let shape =  self.shape();
        let sqrt = shape.0;
        let len = sqrt as isize;
        let l = len-1;
        let mut z = vec![K::default();sqrt];

        for i in 0..len{
            if mat.data[i as usize][i as usize] == K::default(){
                panic!("Divide by zero!")
            }

            for j in (i+1)..len{
                let scaling_factor = mat.data[j as usize][i as usize] / &mat.data[i as usize][i as usize];
                let mut row = Vector{data: mat.data[i as usize].clone()};
                row.mul_assign(scaling_factor);
                let mut next_row = Vector{data: mat.data[j as usize].clone()};
                next_row.sub_assign(row.clone());
                mat.data[i as usize] = row.data;
                mat.data[j as usize] = next_row.data;
                
            }
        }

        // z[l as usize] = mat.data[l as usize][len as usize] / &mat.data[l as usize][l as usize];

        // for k in (-1..=len-2).rev(){
        //     z[k as usize] = mat.data[k as usize][len as usize];
        //     for j in (k+1)..len{
        //         z[k as usize] = z[k as usize] / &mat.data[k as usize][k as usize]
        //     }
        // }

        // let v = Vector{data: z};
        // let ret = v.to_matrix(shape.0, shape.1);
        // ret.unwrap()
        mat
    }
}

pub fn cross_product<K>(u: &Vector::<K>, v: &Vector::<K>) -> Vector::<K>
where K: Clone + 
for<'a> std::ops::Mul<&'a K, Output = K> +
for<'a> std::ops::Sub<&'a K, Output = K> +
Default,
{
        let mut w: Vector<K> = Vector::from([K::default(),K::default(),K::default()]);
        let x_0: K = u.data[1].clone() * &v.data[2];
        let x_1: K = u.data[2].clone() * &v.data[1];

        let x: K = x_0 - &x_1;
        w.data[0] = x;

        let y_0: K = u.data[2].clone() * &v.data[0];
        let y_1: K = u.data[0].clone() * &v.data[2];

        let y: K = y_0 - &y_1;
        w.data[1] = y;

        let z_0: K = u.data[0].clone() * &v.data[1];
        let z_1: K = u.data[1].clone() * &v.data[0];

        let z: K = z_0 - &z_1;
        w.data[2] = z;
        w
}