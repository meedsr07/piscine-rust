use lalgebra_scalar::Scalar;
use matrix::Matrix;
use std::ops::{Add, Sub, Mul};

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Wrapper<const W: usize, const H: usize, T>(pub Matrix<W, H, T>);

impl<const W: usize, const H: usize, T> From<[[T; W]; H]> for Wrapper<W, H, T> {
    fn from(data: [[T; W]; H]) -> Self {
        Wrapper(Matrix(data))
    }
}

impl<const W: usize, const H: usize, T> Add for Wrapper<W, H, T>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let mut result = self.0;

        for i in 0..H {
            for j in 0..W {
                result.0[i][j] = self.0.0[i][j] + other.0.0[i][j];
            }
        }

        Wrapper(result)
    }
}

impl<const W: usize, const H: usize, T> Sub for Wrapper<W, H, T>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        let mut result = self.0;

        for i in 0..H {
            for j in 0..W {
                result.0[i][j] = self.0.0[i][j] - other.0.0[i][j];
            }
        }

        Wrapper(result)
    }
}

impl<const S: usize, T> Mul for Wrapper<S, S, T>
where
    T: Scalar<Item = T> + Copy,
{
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        let mut result = Matrix([[T::zero(); S]; S]);

        for i in 0..S {
            for j in 0..S {
                for k in 0..S {
                    result.0[i][j] = result.0[i][j]
                        + self.0.0[i][k] * other.0.0[k][j];
                }
            }
        }

        Wrapper(result)
    }
}