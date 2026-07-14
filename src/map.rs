use rustc_hash::FxHashMap;
use rustc_hash::FxHasher;
use std::hash::Hasher;
use std::ops::BitOrAssign;

use std::str;
use std::{cmp, fmt};

use crate::tenths::Tenths;

#[derive(Clone)]
pub struct CountryStats {
    min: Tenths,
    max: Tenths,
    sum: Tenths,
    count: i64,
    pub name: Box<[u8]>,
}

#[inline(always)]
fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut hasher = FxHasher::default();
    hasher.write(bytes);
    hasher.finish()
}

impl fmt::Display for CountryStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // round(a/b) = floor(a/b + 1/2) = floor( (2a + b) / (2b) )
        let avg = (2 * self.sum.0 + self.count).div_euclid(2 * self.count);
        write!(
            f,
            "{}={}/{}/{}",
            unsafe { str::from_utf8_unchecked(&*self.name) },
            self.min,
            Tenths(avg),
            self.max
        )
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
    pub map: FxHashMap<u64, CountryStats>,
}

impl CountryStatMap {
    pub fn new() -> Self {
        CountryStatMap {
            map: FxHashMap::default(),
        }
    }

    // #[inline(never)]
    pub fn record(&mut self, country: &[u8], temp: Tenths) {
        let country_hash = hash_bytes(country);
        if let Some(stats) = self.map.get_mut(&country_hash) {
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
                name: country.into(),
            };
            self.map.insert(country_hash, stats);
        }
    }
}

impl BitOrAssign for CountryStatMap {
    fn bitor_assign(&mut self, rhs: Self) {
        for (country, stats) in rhs.map {
            if let Some(curr_stats) = self.map.get_mut(&country) {
                *curr_stats |= stats;
            } else {
                self.map.insert(country, stats);
            }
        }
    }
}
