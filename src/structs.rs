use std::fmt::Display;
use std::fmt::Formatter;
use std::ops::{AddAssign, MulAssign, SubAssign};

#[derive(Clone)]
pub struct Vector<K> {
    data: Vec::<K>,
}

#[allow(dead_code)]
impl <K: std::clone::Clone> Vector<K>{
    fn new() -> Self{
        Self {
            data: vec!(),
        }
    }
}

impl <K: std::clone::Clone, const N: usize> From<[K; N]> for Vector<K>{
    fn from(origin: [K; N]) -> Vector<K>{
        Self{
            data: Vec::from(origin),
        }
    }
}

impl <K: std::clone::Clone> From<&Vec<K>> for Vector<K>{
    fn from(origin: &Vec<K>) -> Vector<K>{
        Self{
            data: origin.clone(),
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

    #[allow(dead_code)]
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
where K: Clone + Default +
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
where K: Clone + Default +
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
        let ret = self.dot(self.clone());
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

impl<K: std::clone::Clone> From<&Vec<Vec<K>>> for Matrix<K>{
    fn from(origin: &Vec<Vec<K>>) -> Matrix<K>{
        Self{
            data: origin.clone(),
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

    #[allow(dead_code)]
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
for<'a> std::ops::Mul<&'a K, Output = K> +
for<'a> std::ops::Sub<&'a K, Output = K> +
Default + Copy + std::cmp::PartialEq + std::ops::Neg<Output = K> + std::cmp::PartialOrd
+ num_traits::One
{
    pub fn row_echelon(&self) -> Matrix::<K>{

        let mut mat = self.clone();
        let shape = self.shape();
        let n_rows = shape.0;
        let n_columns = shape.1;
        let mut pivot = 0;

        for x in 0..n_rows{
            if n_columns <= pivot {
                break;
            }
            let mut i = x;
            while mat.data[i][pivot] == K::default(){
                i += 1;
                if i == n_rows{
                    i = x;
                    pivot += 1;
                    if n_columns == pivot {
                        return mat;
                    }
                }

            }
            let tmp = mat.data[i].clone();
            mat.data[i] = mat.data[x].clone();
            mat.data[x] = tmp;

            let divisor = mat.data[x][pivot].clone();

            if divisor != K::default(){
                for y in 0..n_columns{
                    mat.data[x][y] = mat.data[x][y] / &divisor;
                }
            }
            for i in 0..n_rows{
                if i != x{
                    let hold = mat.data[i][pivot];
                    for j in 0..n_columns{
                        mat.data[i][j] = mat.data[i][j] - &(hold * &mat.data[x][j]);
                    }
                }
            }
            pivot +=1;
        }
        mat
    }

    pub fn determinant(&self) -> K {

        let mut mat = self.clone();
        let shape = self.shape();
        let n_rows = shape.0;
        let n_columns = shape.1;
        let mut pivot = 0;
        let mut divisors: Vec<K> = vec!();

        'main: for x in 0..n_rows{
            if n_columns <= pivot {
                break;
            }
            let mut i = x;
            while mat.data[i][pivot] == K::default(){
                i += 1;
                if i == n_rows{
                    i = x;
                    pivot += 1;
                    if n_columns == pivot {
                        break 'main;
                    }
                }

            }
            let tmp = mat.data[i][x].clone();
            mat.data[i][x] = mat.data[x][i].clone();
            mat.data[x][i] = tmp;

            let divisor = mat.data[x][pivot].clone();
            
            if divisor != K::default(){
                for y in 0..n_columns{
                    mat.data[x][y] = mat.data[x][y] / &divisor;
                }
                divisors.push(divisor);
            }
            for i in 0..n_rows{
                if i != x{
                    let hold = mat.data[i][pivot];
                    for j in 0..n_columns{
                        mat.data[i][j] = mat.data[i][j] - &(hold * &mat.data[x][j]);
                    }
                }
            }
            pivot +=1;
        }

        let mut ret = mat.data[0][0] * &mat.data[1][1];
        for i in 2..shape.0{
            ret *= &mat.data[i][i];
        }
        for i in 0..divisors.len(){
            ret = ret * &divisors[i];
        }
        ret
    }

    pub fn inverse(&self) -> Result<Matrix::<K>, ()>{
        if !self.is_square() {
            panic!("Matrix is not a square")
        }

        let mut aug = self.clone();
        aug.concat(self.indentity());

        let result = aug.row_echelon();

        let ret = result.extract(self.shape());

        Ok(ret)
    }

    pub fn rank(&self) -> usize{
        let echelon = self.row_echelon();

        let mut ret: usize = 0;

        let dimension: usize;

        let shape = self.shape();

        if shape.0 < shape.1{
            dimension = shape.0;
        }
        else{
            dimension = shape.1;
        }

        for i in 0..dimension{
            if echelon.data[i][i] != K::default(){
                ret += 1;
            }
        }
        ret
    }
}

impl<K: std::clone::Clone + Default> Matrix::<K>
where K:
for<'a> std::ops::Div<&'a K, Output = K> 
+ num_traits::One,
{
    pub fn concat(&mut self, other: Matrix<K>){
        if self.shape().0 != other.shape().0{
            panic!("Attempt to concatenate matrices with different size of rows");
        }
        for i in 0..self.shape().0 {
            for j in 0..other.shape().1{
                self.data[i].push(other.data[i][j].clone());
            }
        }
    }

    pub fn extract(&self, target: (usize, usize)) -> Matrix<K> {
        let mut data: Vec<Vec<K>> = vec!();

        if self.shape().0 != target.0{
            panic!("Attempt to split matrices with different size of rows");
        }
        let target_begin = self.shape().1 - target.1;
        for i in 0..self.shape().0 {
            let mut row: Vec<K> = vec!();
            for j in target_begin..self.shape().1{
                row.push(self.data[i][j].clone());
            }
            data.push(row);
        }
        Matrix{
            data: data
        }
    }

    pub fn indentity(&self) -> Matrix<K>{
        if !self.is_square() {
            panic!("Matrix is not a square")
        }

        let shape = self.shape();
        let rows = shape.0;
        let columns = shape.1;

        let mut data: Vec<Vec<K>> = vec!();
        for i in 0..rows{
            let mut row: Vec<K> = vec!();
            for j in 0..columns{
                if i == j{
                    row.push(K::one());
                }
                else{
                    row.push(K::default());
                }
            }
            data.push(row);
        }

        Matrix{
            data: data
        }
    }
}

pub fn cross_product<K>(u: &Vector::<K>, v: &Vector::<K>) -> Vector::<K>
where K: Clone + 
for<'a> std::ops::Mul<&'a K, Output = K> +
for<'a> std::ops::Sub<&'a K, Output = K> +
Default,
{
        if u.size() != 3 || v.size() != 3{
            panic!("Vector is not in 3D")
        }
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