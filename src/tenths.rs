use std::{fmt, ops::AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tenths(pub i64);

impl AddAssign for Tenths {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl fmt::Display for Tenths {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dividend = if self.0 < 0 {
            -self.0 / 10
        } else {
            self.0 / 10
        };
        let remainder = if self.0 < 0 {
            -self.0 % 10
        } else {
            self.0 % 10
        };
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{}{}.{}", sign, dividend, remainder)
    }
}
