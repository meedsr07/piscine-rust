
use std::{fmt, str::FromStr};

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum Antigen {
    A,
    AB,
    B,
    O,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum RhFactor {
    Positive,
    Negative,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct BloodType {
    pub antigen: Antigen,
    pub rh_factor: RhFactor,
}

impl FromStr for BloodType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let antigen = match &s[..s.len() - 1] {
            "A" => Antigen::A,
            "B" => Antigen::B,
            "AB" => Antigen::AB,
            "O" => Antigen::O,
            _ => return Err(()),
        };

        let rh_factor = match &s[s.len() - 1..] {
            "+" => RhFactor::Positive,
            "-" => RhFactor::Negative,
            _ => return Err(()),
        };

        Ok(BloodType {
            antigen,
            rh_factor,
        })
    }
}

impl fmt::Debug for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let antigen = match self.antigen {
            Antigen::A => "A",
            Antigen::B => "B",
            Antigen::AB => "AB",
            Antigen::O => "O",
        };

        let rh = match self.rh_factor {
            RhFactor::Positive => "+",
            RhFactor::Negative => "-",
        };

        write!(f, "{}{}", antigen, rh)
    }
}

impl BloodType {
    pub fn can_receive_from(self, other: Self) -> bool {
        let antigen_compatible = match self.antigen {
            Antigen::AB => true,
            Antigen::A => matches!(other.antigen, Antigen::A | Antigen::O),
            Antigen::B => matches!(other.antigen, Antigen::B | Antigen::O),
            Antigen::O => matches!(other.antigen, Antigen::O),
        };

        let rh_compatible = match self.rh_factor {
            RhFactor::Positive => true,
            RhFactor::Negative => matches!(other.rh_factor, RhFactor::Negative),
        };

        antigen_compatible && rh_compatible
    }

    pub fn donors(self) -> Vec<Self> {
        let all = ["A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"];

        all.iter()
            .filter_map(|s| s.parse::<BloodType>().ok())
            .filter(|donor| self.can_receive_from(*donor))
            .collect()
    }

    pub fn recipients(self) -> Vec<Self> {
        let all = ["AB+", "O+", "A+", "B+", "AB-", "O-", "A-", "B-"];

        all.iter()
            .filter_map(|s| s.parse::<BloodType>().ok())
            .filter(|recipient| recipient.can_receive_from(self))
            .collect()
    }
}
