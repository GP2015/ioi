#![no_std]
#![warn(clippy::pedantic, clippy::nursery)]
#![allow(clippy::cast_possible_truncation)]

extern crate alloc;

mod graph;
mod p_info;
mod passed_map;

use alloc::boxed::Box;

macro_rules! my_assert {
    ($cond:expr) => {
        assert!($cond)
    };
}

fn state_reaches_p_in_steps(graph: &[u32], start_fount: u32, steps: u32, p: u32) -> bool {
    let mut idx = start_fount << 1;

    for _ in 0..steps {
        idx = graph[idx as usize];
    }

    idx >> 1 == p
}

#[must_use]
pub fn count_routes(n: u32, p: u32, r: &[[u32; 2]], g: &[u32]) -> Box<[u32]> {
    my_assert!((2..150_001).contains(&n));
    my_assert!((1..150_001).contains(&r.len()));
    my_assert!((0..150_000).contains(&p));
    my_assert!((1..2_001).contains(&g.len()));

    for row in r {
        my_assert!((0..150_000).contains(&row[0]));
        my_assert!((0..150_000).contains(&row[1]));
    }

    for val in g {
        my_assert!((1..1_000_000_001).contains(val));
    }

    let graph = graph::create(n, r);

    let p_info = p_info::create(&graph, n, p);

    g.iter()
        .map(|&steps| {
            (0..n)
                .filter(|&start_fount| state_reaches_p_in_steps(&graph, start_fount, steps, p))
                .count() as u32
        })
        .collect()
}
