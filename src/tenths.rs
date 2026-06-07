use std::{fmt, ops::AddAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Tenths(pub i64);

impl AddAssign for Tenths {
    fn add_assign(&mut self, rhs: Self) {
        self.0 += rhs.0;
    }
}

impl Tenths {
    pub fn from_str(num_str: &str) -> Self {
        let dot = num_str.find('.').unwrap();
        let whole: i64 = num_str[..dot].parse().unwrap();
        let fraction = (num_str.as_bytes()[dot + 1] - b'0') as i64;
        let sign = if num_str.starts_with('-') { -1 } else { 1 };
        Self(whole * 10 + sign * fraction)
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
