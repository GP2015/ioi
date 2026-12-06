#![no_std]
#![allow(clippy::cast_possible_truncation)]

extern crate alloc;

mod cities;

#[must_use]
pub fn best_path(n: u32, k: u32, h: &[[u32; 2]], l: &[u32]) -> i32 {
    assert!((1..200_001).contains(&n));
    assert!((1..1_000_001).contains(&k));

    assert_eq!(h.len(), n as usize - 1);
    assert_eq!(l.len(), n as usize - 1);

    for row in h {
        assert!((0..200_000).contains(&row[0]));
        assert!((0..200_000).contains(&row[1]));
    }

    for val in l {
        assert!((0..1_000_000_001).contains(val));
    }

    let min_highways = usize::MAX;
    for start_city in 0..n {
        //
    }

    todo!()
}
