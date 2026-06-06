//! Criterion benchmarks for statistically rigorous performance comparison.

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use rand::Rng;

use rsa_bench::radial_stride_array::RadialStrideArray;
use rsa_bench::comparison::{FlatGrid, NestedGrid, HashGrid};
use rsa_bench::algorithms::*;

fn bench_sequential_scan(c: &mut Criterion) {
    let mut group = c.benchmark_group("sequential_scan");
    let sizes = vec![(64, 64), (256, 256), (512, 512)];

    for (rows, cols) in sizes {
        let mut rng = rand::thread_rng();
        let data: Vec<i32> = (0..rows * cols).map(|_| rng.gen_range(0..100)).collect();

        let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
        let flat = FlatGrid::from_vec(rows, cols, data.clone());
        let nested = NestedGrid::from_vec(rows, cols, data.clone());

        let label = format!("{}x{}", rows, cols);

        group.bench_with_input(BenchmarkId::new("RSA", &label), &rsa, |b, rsa| {
            b.iter(|| { let _: i64 = black_box(rsa.iter().map(|&v| v as i64).sum()); });
        });
        group.bench_with_input(BenchmarkId::new("FlatGrid", &label), &flat, |b, flat| {
            b.iter(|| { let _: i64 = black_box(flat.iter().map(|&v| v as i64).sum()); });
        });
        group.bench_with_input(BenchmarkId::new("NestedGrid", &label), &nested, |b, nested| {
            b.iter(|| { let _: i64 = black_box(nested.iter().map(|&v| v as i64).sum()); });
        });
    }
    group.finish();
}

fn bench_spoke_traversal(c: &mut Criterion) {
    let mut group = c.benchmark_group("spoke_traversal_8dir");
    let sizes = vec![(64, 64), (256, 256), (512, 512)];

    for (rows, cols) in sizes {
        let mut rng = rand::thread_rng();
        let data: Vec<i32> = (0..rows * cols).map(|_| rng.gen_range(0..100)).collect();
        let cr = rows / 2;
        let cc = cols / 2;
        let max_steps = rows.max(cols);

        let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
        let flat = FlatGrid::from_vec(rows, cols, data.clone());
        let nested = NestedGrid::from_vec(rows, cols, data.clone());
        let hash = HashGrid::from_vec(rows, cols, data.clone());

        let label = format!("{}x{}", rows, cols);

        group.bench_with_input(BenchmarkId::new("RSA", &label), &rsa, |b, rsa| {
            b.iter(|| { black_box(rsa.all_spokes(1)); });
        });
        group.bench_with_input(BenchmarkId::new("FlatGrid", &label), &flat, |b, flat| {
            b.iter(|| {
                let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
                for (dr, dc) in &dirs {
                    black_box(flat.walk_direction(cr, cc, *dr, *dc, max_steps));
                }
            });
        });
        group.bench_with_input(BenchmarkId::new("NestedGrid", &label), &nested, |b, nested| {
            b.iter(|| {
                let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
                for (dr, dc) in &dirs {
                    black_box(nested.walk_direction(cr, cc, *dr, *dc, max_steps));
                }
            });
        });
        group.bench_with_input(BenchmarkId::new("HashGrid", &label), &hash, |b, hash| {
            b.iter(|| {
                let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
                for (dr, dc) in &dirs {
                    black_box(hash.walk_direction(cr as i32, cc as i32, *dr, *dc, max_steps));
                }
            });
        });
    }
    group.finish();
}

fn bench_game_of_life(c: &mut Criterion) {
    let mut group = c.benchmark_group("game_of_life");
    let sizes = vec![(8, 8), (19, 19), (64, 64)];

    for (rows, cols) in sizes {
        let mut rng = rand::thread_rng();
        let data: Vec<u8> = (0..rows * cols).map(|_| if rng.gen_bool(0.3) { 1 } else { 0 }).collect();

        let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
        let flat = FlatGrid::from_vec(rows, cols, data.clone());
        let nested = NestedGrid::from_vec(rows, cols, data.clone());
        let hash = HashGrid::from_vec(rows, cols, data.clone());

        let label = format!("{}x{}", rows, cols);

        group.bench_with_input(BenchmarkId::new("RSA", &label), &rsa, |b, rsa| {
            b.iter(|| { black_box(game_of_life_rsa(rsa)); });
        });
        group.bench_with_input(BenchmarkId::new("FlatGrid", &label), &flat, |b, flat| {
            b.iter(|| { black_box(game_of_life_flat(flat)); });
        });
        group.bench_with_input(BenchmarkId::new("NestedGrid", &label), &nested, |b, nested| {
            b.iter(|| { black_box(game_of_life_nested(nested)); });
        });
        group.bench_with_input(BenchmarkId::new("HashGrid", &label), &hash, |b, hash| {
            b.iter(|| { black_box(game_of_life_hash(hash)); });
        });
    }
    group.finish();
}

fn bench_word_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("word_search");
    let sizes = vec![(8, 8), (19, 19), (64, 64)];

    for (rows, cols) in sizes {
        let mut rng = rand::thread_rng();
        let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect();
        let mut data: Vec<char> = (0..rows * cols).map(|_| chars[rng.gen_range(0..26)]).collect();
        // Plant "RUST" diagonally
        for (k, ch) in "RUST".chars().enumerate() {
            if k < rows && k < cols { data[k * cols + k] = ch; }
        }

        let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
        let flat = FlatGrid::from_vec(rows, cols, data.clone());
        let nested = NestedGrid::from_vec(rows, cols, data.clone());
        let hash = HashGrid::from_vec(rows, cols, data.clone());

        let label = format!("{}x{}", rows, cols);

        group.bench_with_input(BenchmarkId::new("RSA", &label), &rsa, |b, rsa| {
            b.iter(|| { black_box(word_search_rsa(rsa, "RUST")); });
        });
        group.bench_with_input(BenchmarkId::new("FlatGrid", &label), &flat, |b, flat| {
            b.iter(|| { black_box(word_search_flat(flat, "RUST")); });
        });
        group.bench_with_input(BenchmarkId::new("NestedGrid", &label), &nested, |b, nested| {
            b.iter(|| { black_box(word_search_nested(nested, "RUST")); });
        });
        group.bench_with_input(BenchmarkId::new("HashGrid", &label), &hash, |b, hash| {
            b.iter(|| { black_box(word_search_hash(hash, "RUST")); });
        });
    }
    group.finish();
}

fn bench_random_access(c: &mut Criterion) {
    let mut group = c.benchmark_group("random_access");
    let sizes = vec![(64, 64), (512, 512)];

    for (rows, cols) in sizes {
        let mut rng = rand::thread_rng();
        let data: Vec<i32> = (0..rows * cols).map(|_| rng.gen_range(0..100)).collect();
        let coords: Vec<(usize, usize)> = (0..1000)
            .map(|_| (rng.gen_range(0..rows), rng.gen_range(0..cols)))
            .collect();

        let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
        let flat = FlatGrid::from_vec(rows, cols, data.clone());
        let nested = NestedGrid::from_vec(rows, cols, data.clone());
        let hash = HashGrid::from_vec(rows, cols, data.clone());

        let label = format!("{}x{}", rows, cols);

        group.bench_with_input(BenchmarkId::new("RSA", &label), &(), |b, _| {
            b.iter(|| {
                for &(r, c) in &coords { black_box(rsa.get(r, c)); }
            });
        });
        group.bench_with_input(BenchmarkId::new("FlatGrid", &label), &(), |b, _| {
            b.iter(|| {
                for &(r, c) in &coords { black_box(flat.get(r, c)); }
            });
        });
        group.bench_with_input(BenchmarkId::new("NestedGrid", &label), &(), |b, _| {
            b.iter(|| {
                for &(r, c) in &coords { black_box(nested.get(r, c)); }
            });
        });
        group.bench_with_input(BenchmarkId::new("HashGrid", &label), &(), |b, _| {
            b.iter(|| {
                for &(r, c) in &coords { black_box(hash.get(r as i32, c as i32)); }
            });
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_sequential_scan,
    bench_spoke_traversal,
    bench_game_of_life,
    bench_word_search,
    bench_random_access,
);
criterion_main!(benches);
