/// BENCHMARK INTERPRETATION:
/// Fast = Balanced BST (BTreeMap)
/// Slow = brute force scan
/// Shows O(n log n) vs O(n²)

use std::hint::black_box;
use criterion::{criterion_group, criterion_main, Criterion};
use concert_tickets::balanced_bst_solution;
use concert_tickets::naive_linear_solution;

fn bench_fast(c: &mut Criterion) {
    let prices: Vec<u64> = (0..100_000).map(|i| i % 50_000).collect();
    let customers: Vec<u64> = (0..100_000).map(|i| i % 50_000).collect();

    c.bench_function("bst_O(n log n)", |b| {
        b.iter(|| balanced_bst_solution::solve(black_box(&prices), black_box(&customers)))
    });
}

fn bench_slow(c: &mut Criterion) {
    let prices: Vec<u64> = (0..3000).map(|i| i % 2000).collect();
    let customers: Vec<u64> = (0..3000).map(|i| i % 2000).collect();

    c.bench_function("bruteforce_O(n^2)", |b| {
        b.iter(|| naive_linear_solution::solve(black_box(&prices), black_box(&customers)))
    });
}

criterion_group!(benches, bench_fast, bench_slow);
criterion_main!(benches);