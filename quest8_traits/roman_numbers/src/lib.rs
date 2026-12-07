use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanNumber {
    fn from(mut value: u32) -> Self {
        let mut result = Vec::new();

        let numbers = [
            (1000, M),
            (900, C),
            (500, D),
            (400, C),
            (100, C),
            (90, X),
            (50, L),
            (40, X),
            (10, X),
            (9, I),
            (5, V),
            (4, I),
            (1, I),
        ];

        if value == 0 {
            return RomanNumber(vec![Nulla]);
        }

        for (number, digit) in numbers {
            while value >= number {
                result.push(digit);
                value -= number;

                if number == 900 {
                    result.pop();
                    result.push(C);
                    result.push(M);
                } else if number == 400 {
                    result.pop();
                    result.push(C);
                    result.push(D);
                } else if number == 90 {
                    result.pop();
                    result.push(X);
                    result.push(C);
                } else if number == 40 {
                    result.pop();
                    result.push(X);
                    result.push(L);
                } else if number == 9 {
                    result.pop();
                    result.push(I);
                    result.push(X);
                } else if number == 4 {
                    result.pop();
                    result.push(I);
                    result.push(V);
                }
            }
        }

        RomanNumber(result)
    }
}