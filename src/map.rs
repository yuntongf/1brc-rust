use std::collections::BTreeMap;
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
