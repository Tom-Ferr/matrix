use crate::structs::{Vector, Matrix};

pub fn linear_combination<K>(u: &[Vector<K>], coefs: &[K]) -> Vector<K>
where K: Clone + 
for<'a> std::ops::AddAssign<&'a K> + 
for<'a> std::ops::SubAssign<&'a K> +
for<'a> std::ops::MulAssign<&'a K> + ,
{
    let len = u.len();
    let mut vecs: Vec<Vector<K>> = Vec::from(u);

    for i in 0..len{
        vecs[i].scl(coefs[i].clone());
        
    }
    
    let mut ret = vecs[0].clone();
    for i in 1..len{
        ret.add(&vecs[i]);
        
    }

    ret
}