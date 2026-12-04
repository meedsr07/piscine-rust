use std::ops::{Add, Mul};

pub trait Scalar:
    Add<Output = Self> + Mul<Output = Self> + Copy + Default
{
}

impl<T> Scalar for T where
    T: Add<Output = T> + Mul<Output = T> + Copy + Default
{
}

#[derive(Debug, PartialEq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar> Add for Vector<T> {
    type Output = Option<Vector<T>>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        Some(Vector(
            self.0
                .into_iter()
                .zip(rhs.0)
                .map(|(a, b)| a + b)
                .collect(),
        ))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn dot(self, rhs: Self) -> Option<T> {
        if self.0.len() != rhs.0.len() {
            return None;
        }

        Some(
            self.0
                .into_iter()
                .zip(rhs.0)
                .map(|(a, b)| a * b)
                .fold(T::default(), |acc, x| acc + x),
        )
    }
}