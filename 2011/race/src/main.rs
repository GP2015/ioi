#![warn(clippy::pedantic, clippy::nursery)]
#![allow(clippy::many_single_char_names)]

use itertools::Itertools;
use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use std::{
    io::{self, Read},
    iter,
    time::Instant,
};

fn main() {
    let mut raw = String::new();
    io::stdin().read_to_string(&mut raw).unwrap();

    let mut iter = raw.lines().flat_map(|line| line.split_ascii_whitespace());

    let [n, k] = iter.next_array().unwrap().map(|s| s.parse().unwrap());
    let (h, l): (Vec<_>, Vec<_>) = iter::from_fn(|| {
        let [a, b, c] = iter.next_array().unwrap().map(|s| s.parse().unwrap());
        Some(([a, b], c))
    })
    .take(n as usize - 1)
    .unzip();
    let solution = iter.next().unwrap().parse().unwrap();
    assert!(iter.next().is_none());

    let clock_begin = Instant::now();
    let answer = race::best_path(n, k, &h, &l);
    let time_spent = clock_begin.elapsed();
    println!("Time: {time_spent:?} seconds");

    if answer.eq(&solution) {
        println!("Correct.");
    } else {
        println!("Incorrect.\nExpected: {solution:?}\nReturned: {answer:?}");
    }
}
