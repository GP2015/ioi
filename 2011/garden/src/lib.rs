#![no_std]
#![warn(clippy::pedantic, clippy::nursery)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::missing_panics_doc,
    clippy::similar_names
)]
extern crate alloc;
// extern crate std;

mod graph;
mod p_info;
mod passed_map;

use crate::p_info::Info;
use alloc::boxed::Box;

#[must_use]
pub fn count_routes(n: u32, p: u32, r: &[[u32; 2]], g: &[u32]) -> Box<[u32]> {
    assert!((2..150_001).contains(&n));
    assert!((1..150_001).contains(&r.len()));
    assert!((0..150_000).contains(&p));
    assert!((1..2_001).contains(&g.len()));

    for row in r {
        assert!((0..150_000).contains(&row[0]));
        assert!((0..150_000).contains(&row[1]));
    }

    for val in g {
        assert!((1..1_000_000_001).contains(val));
    }

    let graph = graph::create(n, r);

    let p_info = p_info::create(&graph, n, p);

    g.iter()
        .map(|&steps| {
            (0..n)
                .filter(|&start_fount| state_reaches_p_in_steps(&p_info, start_fount, steps, p))
                .count() as u32
        })
        .collect()
}

fn state_reaches_p_in_steps(p_info: &[Info], start_fount: u32, steps: u32, p: u32) -> bool {
    let point_idx = start_fount << 1;
    let p_hit_info = p_info[point_idx as usize];

    if !p_hit_info.hits_p {
        return false;
    }

    if steps < p_hit_info.steps {
        return false;
    }

    let p_point_idx = (p << 1) | u32::from(p_hit_info.best_in);
    let p2_hit_info = p_info[p_point_idx as usize];

    if !p2_hit_info.hits_p {
        return steps == p_hit_info.steps;
    }

    if p_hit_info.best_in == p2_hit_info.best_in {
        let steps_dif = steps - p_hit_info.steps;
        return steps_dif.is_multiple_of(p2_hit_info.steps) || p2_hit_info.steps == 0;
    }

    if steps < p_hit_info.steps + p2_hit_info.steps {
        return steps == p_hit_info.steps;
    }

    let p2_point_idx = (p << 1) | u32::from(p2_hit_info.best_in);
    let p3_hit_info = p_info[p2_point_idx as usize];

    if !p3_hit_info.hits_p {
        return steps == p_hit_info.steps || steps == p2_hit_info.steps;
    }

    if p2_hit_info.best_in == p3_hit_info.best_in {
        if steps == p_hit_info.steps {
            return true;
        }

        let steps_dif = steps - p_hit_info.steps - p2_hit_info.steps;
        return steps_dif.is_multiple_of(p3_hit_info.steps) || p3_hit_info.steps == 0;
    }

    let steps_to_loop = p2_hit_info.steps + p3_hit_info.steps;

    for steps_dif in [
        steps - p_hit_info.steps,
        steps - p_hit_info.steps - p2_hit_info.steps,
    ] {
        if steps_dif.is_multiple_of(steps_to_loop) || steps_to_loop == 0 {
            return true;
        }
    }

    false
}
