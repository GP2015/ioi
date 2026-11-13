#![no_std]
#![warn(clippy::pedantic, clippy::nursery)]
#![allow(clippy::cast_possible_truncation)]

extern crate alloc;

mod cities;

use cities::Cities;

macro_rules! my_assert {
    ($cond:expr) => {
        assert!($cond)
    };
}

#[must_use]
pub fn best_path(n: u32, k: u32, h: &[[u32; 2]], l: &[u32]) -> i32 {
    my_assert!((1..200_001).contains(&n));
    my_assert!((1..1_000_001).contains(&k));

    my_assert!(h.len() == n as usize - 1);
    my_assert!(l.len() == n as usize - 1);

    for row in h {
        my_assert!((0..200_000).contains(&row[0]));
        my_assert!((0..200_000).contains(&row[1]));
    }

    for val in l {
        my_assert!((0..1_000_000_001).contains(val));
    }

    let cities = Cities::from(n, h, l);

    for start_city in 0..n {
        let used_highways = 1;
    }

    k as i32
}
