use core::slice;

const USE_UNSAFE_ASSERT: bool = true;

macro_rules! my_assert {
    ($cond:expr) => {
        if USE_UNSAFE_ASSERT {
            unsafe { std::hint::assert_unchecked($cond) }
        } else {
            assert!($cond)
        }
    };
}

use crate::RawArgs;

pub struct ParsedArgs {
    pub n: u32,
    pub p: u32,
    pub r: &'static [[u32; 2]],
    pub g: &'static [u32],
}

impl ParsedArgs {
    pub fn from_raw(raw: &RawArgs) -> Self {
        let RawArgs { n, m, p, r, q, g } = *raw;

        let m = m.try_into().unwrap();
        let q = q.try_into().unwrap();

        let parsed = Self {
            n: n.try_into().unwrap(),
            p: p.try_into().unwrap(),
            r: unsafe { slice::from_raw_parts(r.cast(), m * 2).as_chunks::<2>().0 },
            g: unsafe { slice::from_raw_parts(g.cast(), q) },
        };

        my_assert!((2..150_001).contains(&parsed.n));
        my_assert!((1..150_001).contains(&m));
        my_assert!((0..150_000).contains(&parsed.p));
        my_assert!((1..2_001).contains(&q));

        my_assert!(parsed.r.len() == m);
        my_assert!(parsed.g.len() == q);

        for row in parsed.r {
            my_assert!((0..150_000).contains(&row[0]));
            my_assert!((0..150_000).contains(&row[1]));
        }

        for val in parsed.g {
            my_assert!((1..1_000_000_001).contains(val));
        }

        parsed
    }
}
