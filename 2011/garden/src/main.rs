#![warn(clippy::pedantic, clippy::nursery)]
#![allow(clippy::missing_panics_doc, clippy::many_single_char_names)]

use itertools::Itertools;
use mimalloc::MiMalloc;

#[global_allocator]
static GLOBAL: MiMalloc = MiMalloc;

use std::{
    io::{self, Read},
    time::Instant,
};

pub fn main() {
    let mut raw = String::new();
    io::stdin().read_to_string(&mut raw).unwrap();

    let mut iter = raw.lines().flat_map(|line| line.split_ascii_whitespace());

    let [n, m, p] = iter.next_array().unwrap().map(|s| s.parse().unwrap());
    let r: Box<_> = (0..m)
        .map(|_| iter.next_array().unwrap().map(|s| s.parse().unwrap()))
        .collect();
    let q = iter.next().unwrap().parse().unwrap();
    let g: Box<_> = iter.by_ref().take(q).map(|s| s.parse().unwrap()).collect();
    let solutions = iter.by_ref().take(q).map(|s| s.parse().unwrap()).collect();
    assert!(iter.next().is_none());

    let clock_begin = Instant::now();
    let answers = garden::count_routes(n, p, &r, &g);
    let time_spent = clock_begin.elapsed();
    println!("Time: {time_spent:?} seconds");

    if answers.eq(&solutions) {
        println!("Correct.");
    } else {
        println!("Incorrect.\nExpected: {solutions:?}\nReturned: {answers:?}");
    }
}
