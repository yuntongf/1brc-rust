use std::collections::btree_map::{BTreeMap, Entry};
use std::ops::BitOrAssign;
use std::{cmp, fmt};

use crate::tenths::Tenths;

struct CountryStats {
    min: Tenths,
    max: Tenths,
    sum: Tenths,
    count: i64,
}

impl fmt::Display for CountryStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // round(a/b) = floor(a/b + 1/2) = floor( (2a + b) / (2b) )
        let avg = (2 * self.sum.0 + self.count).div_euclid(2 * self.count);
        write!(f, "{}/{}/{}", self.min, Tenths(avg), self.max)
    }
}

impl BitOrAssign for CountryStats {
    fn bitor_assign(&mut self, rhs: Self) {
        self.max = cmp::max(self.max, rhs.max);
        self.min = cmp::min(self.min, rhs.min);
        self.sum += rhs.sum;
        self.count += rhs.count;
    }
}

pub struct CountryStatMap {
    map: BTreeMap<String, CountryStats>,
}

impl CountryStatMap {
    pub fn new() -> Self {
        CountryStatMap {
            map: BTreeMap::new(),
        }
    }

    pub fn record(&mut self, country: &str, temp: Tenths) {
        if let Some(stats) = self.map.get_mut(country) {
            stats.min = cmp::min(stats.min, temp);
            stats.max = cmp::max(stats.max, temp);
            stats.sum += temp;
            stats.count += 1;
        } else {
            let stats = CountryStats {
                min: temp,
                max: temp,
                sum: temp,
                count: 1,
            };
            self.map.insert(String::from(country), stats);
        }
    }
}

impl BitOrAssign for CountryStatMap {
    fn bitor_assign(&mut self, rhs: Self) {
        for (country, stats) in rhs.map {
            match self.map.entry(country) {
                Entry::Occupied(mut e) => *e.get_mut() |= stats,
                Entry::Vacant(e) => {
                    e.insert(stats);
                }
            }
        }
    }
}

impl fmt::Display for CountryStatMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{").unwrap();
        for (i, (country, stats)) in self.map.iter().enumerate() {
            if i > 0 {
                write!(f, ", ").unwrap();
            }
            write!(f, "{}={}", country, stats).unwrap();
        }
        write!(f, "}}")
    }
}
