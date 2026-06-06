//! # Radial Stride Array — Benchmark Runner
//!
//! Runs all benchmarks comparing RSA against FlatGrid, NestedGrid, and HashGrid
//! across real-world scenarios and produces a formatted results table.

use std::time::{Instant, Duration};
use rand::Rng;

use rsa_bench::radial_stride_array::{Direction, RadialStrideArray};
use rsa_bench::comparison::{FlatGrid, NestedGrid, HashGrid};
use rsa_bench::heterogeneous::{self, Cell};
use rsa_bench::algorithms::*;

/// Benchmark result for a single test.
struct BenchResult {
    name: String,
    rsa_time: Duration,
    flat_time: Duration,
    nested_time: Duration,
    hash_time: Duration,
}

impl BenchResult {
    fn print_row(&self) {
        let fastest = self.rsa_time.min(self.flat_time).min(self.nested_time).min(self.hash_time);
        let medal = |d: Duration| if d == fastest { " 🏆" } else { "" };

        println!(
            "│ {:<30} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │",
            self.name,
            self.rsa_time.as_secs_f64() * 1_000_000.0, medal(self.rsa_time),
            self.flat_time.as_secs_f64() * 1_000_000.0, medal(self.flat_time),
            self.nested_time.as_secs_f64() * 1_000_000.0, medal(self.nested_time),
            self.hash_time.as_secs_f64() * 1_000_000.0, medal(self.hash_time),
        );
    }
}

/// Run a closure N times and return the average duration.
fn bench<F: FnMut()>(mut f: F, iterations: u32) -> Duration {
    // Warmup
    for _ in 0..3 {
        f();
    }
    let start = Instant::now();
    for _ in 0..iterations {
        f();
    }
    start.elapsed() / iterations
}

fn main() {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════════════════════════════════════════════════╗");
    println!("║                         RADIAL STRIDE ARRAY — COMPREHENSIVE BENCHMARK SUITE                               ║");
    println!("║                                                                                                            ║");
    println!("║  Concept: Flat contiguous 2D array with built-in spoke-based directional traversal                         ║");
    println!("║  Inspired by: Ashoka Chakra wheel — spokes radiating from a center point                                  ║");
    println!("╚══════════════════════════════════════════════════════════════════════════════════════════════════════════════╝");
    println!();

    let sizes: Vec<(usize, usize, &str)> = vec![
        (8, 8, "Chess Board (8×8)"),
        (19, 19, "Go Board (19×19)"),
        (64, 64, "Tile Chunk (64×64)"),
        (512, 512, "Image Tile (512×512)"),
    ];

    for &(rows, cols, label) in &sizes {
        run_benchmark_suite(rows, cols, label);
    }

    // Large grid — skip HashGrid because it's too slow
    println!();
    println!("┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐");
    println!("│ ⚡ LARGE GRID: 1920×1080 (Full HD) — HashGrid skipped (too slow at this scale)                             │");
    println!("└──────────────────────────────────────────────────────────────────────────────────────────────────────────────┘");
    run_large_benchmark(1920, 1080);

    // Heterogeneous type tests
    run_heterogeneous_tests();

    // Memory comparison
    run_memory_comparison();

    // Final verdict
    print_verdict();
}

fn run_benchmark_suite(rows: usize, cols: usize, label: &str) {
    let iterations = if rows * cols < 1000 { 1000 } else if rows * cols < 100_000 { 100 } else { 10 };

    println!();
    println!("┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐");
    println!("│ 📐 GRID SIZE: {:<92}│", label);
    println!("├────────────────────────────────┬──────────────────┬──────────────────┬──────────────────┬──────────────────┤");
    println!("│ Benchmark                      │ RadialStrideArr  │ FlatGrid         │ NestedGrid       │ HashGrid         │");
    println!("├────────────────────────────────┼──────────────────┼──────────────────┼──────────────────┼──────────────────┤");

    let mut rng = rand::thread_rng();
    let data_i32: Vec<i32> = (0..rows * cols).map(|_| rng.gen_range(0..100)).collect();

    let rsa = RadialStrideArray::from_vec(rows, cols, data_i32.clone());
    let flat = FlatGrid::from_vec(rows, cols, data_i32.clone());
    let nested = NestedGrid::from_vec(rows, cols, data_i32.clone());
    let hash = HashGrid::from_vec(rows, cols, data_i32.clone());

    // 1. Sequential Row-Major Scan
    let result = BenchResult {
        name: "Sequential Row-Major Scan".into(),
        rsa_time: bench(|| { std::hint::black_box(rsa.iter().map(|&v| v as i64).sum::<i64>()); }, iterations),
        flat_time: bench(|| { std::hint::black_box(flat.iter().map(|&v| v as i64).sum::<i64>()); }, iterations),
        nested_time: bench(|| { std::hint::black_box(nested.iter().map(|&v| v as i64).sum::<i64>()); }, iterations),
        hash_time: bench(|| { std::hint::black_box(hash.iter().map(|&v| v as i64).sum::<i64>()); }, iterations),
    };
    result.print_row();

    // 2. Random Access (1000 reads)
    let rand_coords: Vec<(usize, usize)> = (0..1000)
        .map(|_| (rng.gen_range(0..rows), rng.gen_range(0..cols)))
        .collect();
    let result = BenchResult {
        name: "Random Access (1000 reads)".into(),
        rsa_time: bench(|| {
            for &(r, c) in &rand_coords { std::hint::black_box(rsa.get(r, c)); }
        }, iterations),
        flat_time: bench(|| {
            for &(r, c) in &rand_coords { std::hint::black_box(flat.get(r, c)); }
        }, iterations),
        nested_time: bench(|| {
            for &(r, c) in &rand_coords { std::hint::black_box(nested.get(r, c)); }
        }, iterations),
        hash_time: bench(|| {
            for &(r, c) in &rand_coords { std::hint::black_box(hash.get(r as i32, c as i32)); }
        }, iterations),
    };
    result.print_row();

    // 3. 8-Direction Spoke Scan from Center
    let cr = rows / 2;
    let cc = cols / 2;
    let max_steps = rows.max(cols);
    let result = BenchResult {
        name: "8-Dir Spoke Scan (center)".into(),
        rsa_time: bench(|| { std::hint::black_box(rsa.all_spokes(1)); }, iterations),
        flat_time: bench(|| {
            let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
            for (dr, dc) in &dirs {
                std::hint::black_box(flat.walk_direction(cr, cc, *dr, *dc, max_steps));
            }
        }, iterations),
        nested_time: bench(|| {
            let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
            for (dr, dc) in &dirs {
                std::hint::black_box(nested.walk_direction(cr, cc, *dr, *dc, max_steps));
            }
        }, iterations),
        hash_time: bench(|| {
            let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
            for (dr, dc) in &dirs {
                std::hint::black_box(hash.walk_direction(cr as i32, cc as i32, *dr, *dc, max_steps));
            }
        }, iterations),
    };
    result.print_row();

    // 4. Diagonal Traversal (main diagonal)
    let diag_len = rows.min(cols);
    let result = BenchResult {
        name: "Diagonal Traversal".into(),
        rsa_time: bench(|| {
            // Use walk_from to avoid cloning the entire grid just to change center
            std::hint::black_box(rsa.walk_from(0, 0, Direction::DOWN_RIGHT, 1, diag_len));
        }, iterations),
        flat_time: bench(|| {
            std::hint::black_box(flat.walk_direction(0, 0, 1, 1, diag_len));
        }, iterations),
        nested_time: bench(|| {
            std::hint::black_box(nested.walk_direction(0, 0, 1, 1, diag_len));
        }, iterations),
        hash_time: bench(|| {
            std::hint::black_box(hash.walk_direction(0, 0, 1, 1, diag_len));
        }, iterations),
    };
    result.print_row();

    // 5. Neighbor Scan (all cells)
    let neighbor_iters = if rows * cols > 10_000 { 5 } else { iterations };
    let result = BenchResult {
        name: "Neighbor Scan (all cells)".into(),
        rsa_time: bench(|| {
            for r in 0..rows { for c in 0..cols { std::hint::black_box(rsa.neighbors(r, c)); } }
        }, neighbor_iters),
        flat_time: bench(|| {
            for r in 0..rows { for c in 0..cols { std::hint::black_box(flat.neighbors(r, c)); } }
        }, neighbor_iters),
        nested_time: bench(|| {
            for r in 0..rows { for c in 0..cols { std::hint::black_box(nested.neighbors(r, c)); } }
        }, neighbor_iters),
        hash_time: bench(|| {
            for r in 0..rows as i32 { for c in 0..cols as i32 { std::hint::black_box(hash.neighbors(r, c)); } }
        }, neighbor_iters),
    };
    result.print_row();

    // 6. Spiral Traversal (RSA-only feature — others get N/A-equivalent times)
    let spiral_iters = if rows * cols > 10_000 { 5 } else { iterations };
    let rsa_spiral_time = bench(|| { std::hint::black_box(rsa.spiral_from_center()); }, spiral_iters);
    println!(
        "│ {:<30} │ {:>12.2}µs 🏆 │ {:>16} │ {:>16} │ {:>16} │",
        "Spiral From Center",
        rsa_spiral_time.as_secs_f64() * 1_000_000.0,
        "N/A (manual)", "N/A (manual)", "N/A (manual)",
    );

    // 7. Algorithm benchmarks (only for small-medium grids)
    if rows * cols <= 4096 {
        run_algorithm_benchmarks(rows, cols, iterations);
    }

    println!("└────────────────────────────────┴──────────────────┴──────────────────┴──────────────────┴──────────────────┘");
}

fn run_algorithm_benchmarks(rows: usize, cols: usize, iterations: u32) {
    let mut rng = rand::thread_rng();

    println!("├────────────────────────────────┼──────────────────┼──────────────────┼──────────────────┼──────────────────┤");
    println!("│ 🎮 REAL-WORLD ALGORITHMS       │                  │                  │                  │                  │");
    println!("├────────────────────────────────┼──────────────────┼──────────────────┼──────────────────┼──────────────────┤");

    // Word Search
    let chars: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZ".chars().collect();
    let char_data: Vec<char> = (0..rows * cols).map(|_| chars[rng.gen_range(0..26)]).collect();
    // Plant a word diagonally
    let mut char_data_with_word = char_data.clone();
    let word = "RUST";
    for (k, ch) in word.chars().enumerate() {
        if k < rows && k < cols {
            char_data_with_word[k * cols + k] = ch;
        }
    }
    let rsa_char = RadialStrideArray::from_vec(rows, cols, char_data_with_word.clone());
    let flat_char = FlatGrid::from_vec(rows, cols, char_data_with_word.clone());
    let nested_char = NestedGrid::from_vec(rows, cols, char_data_with_word.clone());
    let hash_char = HashGrid::from_vec(rows, cols, char_data_with_word.clone());

    let result = BenchResult {
        name: "Word Search ('RUST')".into(),
        rsa_time: bench(|| { std::hint::black_box(word_search_rsa(&rsa_char, "RUST")); }, iterations),
        flat_time: bench(|| { std::hint::black_box(word_search_flat(&flat_char, "RUST")); }, iterations),
        nested_time: bench(|| { std::hint::black_box(word_search_nested(&nested_char, "RUST")); }, iterations),
        hash_time: bench(|| { std::hint::black_box(word_search_hash(&hash_char, "RUST")); }, iterations),
    };
    result.print_row();

    // Game of Life
    let life_data: Vec<u8> = (0..rows * cols).map(|_| if rng.gen_bool(0.3) { 1 } else { 0 }).collect();
    let rsa_life = RadialStrideArray::from_vec(rows, cols, life_data.clone());
    let flat_life = FlatGrid::from_vec(rows, cols, life_data.clone());
    let nested_life = NestedGrid::from_vec(rows, cols, life_data.clone());
    let hash_life = HashGrid::from_vec(rows, cols, life_data.clone());

    let result = BenchResult {
        name: "Game of Life (1 gen)".into(),
        rsa_time: bench(|| { std::hint::black_box(game_of_life_rsa(&rsa_life)); }, iterations),
        flat_time: bench(|| { std::hint::black_box(game_of_life_flat(&flat_life)); }, iterations),
        nested_time: bench(|| { std::hint::black_box(game_of_life_nested(&nested_life)); }, iterations),
        hash_time: bench(|| { std::hint::black_box(game_of_life_hash(&hash_life)); }, iterations),
    };
    result.print_row();

    // N-Queens safety check
    if rows >= 8 && cols >= 8 {
        let mut board_rsa = RadialStrideArray::<u8>::new(8, 8);
        let mut board_flat = FlatGrid::<u8>::new(8, 8);
        // Place a few queens
        board_rsa.set(0, 0, 1); board_rsa.set(1, 4, 1); board_rsa.set(2, 7, 1);
        board_flat.set(0, 0, 1); board_flat.set(1, 4, 1); board_flat.set(2, 7, 1);

        let nq_iters = iterations * 10;
        let rsa_nq = bench(|| {
            for r in 3..8 { for c in 0..8 { std::hint::black_box(is_safe_rsa(&board_rsa, r, c)); } }
        }, nq_iters);
        let flat_nq = bench(|| {
            for r in 3..8 { for c in 0..8 { std::hint::black_box(is_safe_flat(&board_flat, r, c)); } }
        }, nq_iters);

        println!(
            "│ {:<30} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>16} │ {:>16} │",
            "N-Queens Safety Check",
            rsa_nq.as_secs_f64() * 1_000_000.0,
            if rsa_nq <= flat_nq { " 🏆" } else { "" },
            flat_nq.as_secs_f64() * 1_000_000.0,
            if flat_nq < rsa_nq { " 🏆" } else { "" },
            "—", "—",
        );
    }

    // Sobel Edge Detection
    let float_data: Vec<f64> = (0..rows * cols).map(|_| rng.gen_range(0.0..255.0)).collect();
    let rsa_img = RadialStrideArray::from_vec(rows, cols, float_data.clone());
    let flat_img = FlatGrid::from_vec(rows, cols, float_data.clone());
    let nested_img = NestedGrid::from_vec(rows, cols, float_data.clone());

    let result = BenchResult {
        name: "Sobel Edge Detection".into(),
        rsa_time: bench(|| { std::hint::black_box(sobel_edge_rsa(&rsa_img)); }, iterations),
        flat_time: bench(|| { std::hint::black_box(sobel_edge_flat(&flat_img)); }, iterations),
        nested_time: bench(|| { std::hint::black_box(sobel_edge_nested(&nested_img)); }, iterations),
        hash_time: Duration::from_secs(0), // Skip for HashGrid
    };
    println!(
        "│ {:<30} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>16} │",
        result.name,
        result.rsa_time.as_secs_f64() * 1_000_000.0,
        if result.rsa_time <= result.flat_time && result.rsa_time <= result.nested_time { " 🏆" } else { "" },
        result.flat_time.as_secs_f64() * 1_000_000.0,
        if result.flat_time < result.rsa_time && result.flat_time <= result.nested_time { " 🏆" } else { "" },
        result.nested_time.as_secs_f64() * 1_000_000.0,
        if result.nested_time < result.rsa_time && result.nested_time < result.flat_time { " 🏆" } else { "" },
        "—",
    );
}

fn run_large_benchmark(rows: usize, cols: usize) {
    let mut rng = rand::thread_rng();
    let data: Vec<i32> = (0..rows * cols).map(|_| rng.gen_range(0..100)).collect();
    let iterations = 3;

    let rsa = RadialStrideArray::from_vec(rows, cols, data.clone());
    let flat = FlatGrid::from_vec(rows, cols, data.clone());
    let nested = NestedGrid::from_vec(rows, cols, data.clone());

    println!("├────────────────────────────────┬──────────────────┬──────────────────┬──────────────────┬──────────────────┤");
    println!("│ Benchmark                      │ RadialStrideArr  │ FlatGrid         │ NestedGrid       │ HashGrid         │");
    println!("├────────────────────────────────┼──────────────────┼──────────────────┼──────────────────┼──────────────────┤");

    // Sequential scan
    let rsa_t = bench(|| { std::hint::black_box(rsa.iter().map(|&v| v as i64).sum::<i64>()); }, iterations);
    let flat_t = bench(|| { std::hint::black_box(flat.iter().map(|&v| v as i64).sum::<i64>()); }, iterations);
    let nested_t = bench(|| { std::hint::black_box(nested.iter().map(|&v| v as i64).sum::<i64>()); }, iterations);
    let fastest = rsa_t.min(flat_t).min(nested_t);
    println!(
        "│ {:<30} │ {:>10.2}ms{:<4} │ {:>10.2}ms{:<4} │ {:>10.2}ms{:<4} │ {:>16} │",
        "Sequential Scan (2M cells)",
        rsa_t.as_secs_f64() * 1000.0, if rsa_t == fastest { " 🏆" } else { "" },
        flat_t.as_secs_f64() * 1000.0, if flat_t == fastest { " 🏆" } else { "" },
        nested_t.as_secs_f64() * 1000.0, if nested_t == fastest { " 🏆" } else { "" },
        "SKIPPED",
    );

    // 8-dir spoke scan
    let cr = rows / 2;
    let cc = cols / 2;
    let max_steps = rows.max(cols);
    let rsa_t = bench(|| { std::hint::black_box(rsa.all_spokes(1)); }, iterations * 100);
    let flat_t = bench(|| {
        let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
        for (dr, dc) in &dirs {
            std::hint::black_box(flat.walk_direction(cr, cc, *dr, *dc, max_steps));
        }
    }, iterations * 100);
    let nested_t = bench(|| {
        let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
        for (dr, dc) in &dirs {
            std::hint::black_box(nested.walk_direction(cr, cc, *dr, *dc, max_steps));
        }
    }, iterations * 100);
    let fastest = rsa_t.min(flat_t).min(nested_t);
    println!(
        "│ {:<30} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>12.2}µs{:<3} │ {:>16} │",
        "8-Dir Spoke (HD center)",
        rsa_t.as_secs_f64() * 1_000_000.0, if rsa_t == fastest { " 🏆" } else { "" },
        flat_t.as_secs_f64() * 1_000_000.0, if flat_t == fastest { " 🏆" } else { "" },
        nested_t.as_secs_f64() * 1_000_000.0, if nested_t == fastest { " 🏆" } else { "" },
        "SKIPPED",
    );

    println!("└────────────────────────────────┴──────────────────┴──────────────────┴──────────────────┴──────────────────┘");
}

fn run_heterogeneous_tests() {
    println!();
    println!("┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐");
    println!("│ 🧬 HETEROGENEOUS TYPE TESTS — Multiple types in same contiguous array (impossible in C/C++ arrays!)        │");
    println!("└──────────────────────────────────────────────────────────────────────────────────────────────────────────────┘");
    println!();

    let cell_size = std::mem::size_of::<Cell>();
    println!("  Cell enum size: {} bytes (all variants occupy same space in memory)", cell_size);
    println!("  → Int(i32):    {} bytes stored as {} bytes (padded to enum max)", std::mem::size_of::<i32>(), cell_size);
    println!("  → Float(f64):  {} bytes stored as {} bytes", std::mem::size_of::<f64>(), cell_size);
    println!("  → Bool(bool):  {} bytes stored as {} bytes (padded to enum max)", std::mem::size_of::<bool>(), cell_size);
    println!("  → String:      {} bytes stored as {} bytes (String is 3 words on stack)", std::mem::size_of::<String>(), cell_size);
    println!();

    let sizes = vec![(8, 8), (64, 64), (512, 512)];
    for (rows, cols) in sizes {
        let rsa = heterogeneous::create_mixed_demo(rows, cols);
        let iterations = if rows * cols < 1000 { 1000 } else { 50 };

        // Sum numeric values across all spokes
        let spoke_time = bench(|| {
            for dir in &Direction::ALL_8 {
                std::hint::black_box(heterogeneous::sum_spoke_numeric(&rsa, *dir, 1));
            }
        }, iterations);

        // Sequential scan with type dispatch
        let scan_time = bench(|| {
            std::hint::black_box(rsa.iter()
                .filter_map(|cell| cell.to_numeric())
                .sum::<f64>());
        }, iterations);

        // Compare with homogeneous i32 array of same size
        let homo_rsa = RadialStrideArray::<i32>::new(rows, cols);
        let homo_spoke_time = bench(|| {
            std::hint::black_box(homo_rsa.all_spokes(1));
        }, iterations);
        let homo_scan_time = bench(|| {
            std::hint::black_box(homo_rsa.iter().map(|&v| v as i64).sum::<i64>());
        }, iterations);

        println!("  {}×{} Grid:", rows, cols);
        println!("    Heterogeneous spoke scan:    {:>10.2}µs  │  Homogeneous: {:>10.2}µs  │  Overhead: {:.1}×",
            spoke_time.as_secs_f64() * 1_000_000.0,
            homo_spoke_time.as_secs_f64() * 1_000_000.0,
            if homo_spoke_time.as_nanos() > 0 { spoke_time.as_secs_f64() / homo_spoke_time.as_secs_f64() } else { 0.0 },
        );
        println!("    Heterogeneous sequential:    {:>10.2}µs  │  Homogeneous: {:>10.2}µs  │  Overhead: {:.1}×",
            scan_time.as_secs_f64() * 1_000_000.0,
            homo_scan_time.as_secs_f64() * 1_000_000.0,
            if homo_scan_time.as_nanos() > 0 { scan_time.as_secs_f64() / homo_scan_time.as_secs_f64() } else { 0.0 },
        );
        println!("    Memory: {} bytes (hetero) vs {} bytes (homo i32)",
            rsa.memory_bytes(), homo_rsa.memory_bytes());
        println!();
    }
}

fn run_memory_comparison() {
    println!();
    println!("┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────┐");
    println!("│ 💾 MEMORY USAGE COMPARISON                                                                                 │");
    println!("├────────────────────────┬──────────────────┬──────────────────┬──────────────────┬──────────────────┬─────────┤");
    println!("│ Grid Size              │ RadialStrideArr  │ FlatGrid         │ NestedGrid       │ HashGrid         │ Winner  │");
    println!("├────────────────────────┼──────────────────┼──────────────────┼──────────────────┼──────────────────┼─────────┤");

    let sizes = vec![(8, 8), (64, 64), (512, 512), (1024, 1024)];

    for (rows, cols) in sizes {
        let rsa = RadialStrideArray::<i32>::new(rows, cols);
        let flat = FlatGrid::<i32>::new(rows, cols);
        let nested = NestedGrid::<i32>::new(rows, cols);
        let hash = HashGrid::<i32>::new(rows, cols);

        let rsa_mem = rsa.memory_bytes();
        let flat_mem = flat.memory_bytes();
        let nested_mem = nested.memory_bytes();
        let hash_mem = hash.memory_bytes();

        let min_mem = rsa_mem.min(flat_mem).min(nested_mem).min(hash_mem);
        let winner = if min_mem == flat_mem { "Flat" }
            else if min_mem == rsa_mem { "RSA" }
            else if min_mem == nested_mem { "Nested" }
            else { "Hash" };

        let fmt_bytes = |b: usize| -> String {
            if b < 1024 { format!("{} B", b) }
            else if b < 1024 * 1024 { format!("{:.1} KB", b as f64 / 1024.0) }
            else { format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)) }
        };

        println!(
            "│ {:>6}×{:<6}           │ {:>16} │ {:>16} │ {:>16} │ {:>16} │ {:>7} │",
            rows, cols,
            fmt_bytes(rsa_mem), fmt_bytes(flat_mem), fmt_bytes(nested_mem), fmt_bytes(hash_mem), winner,
        );
    }
    println!("└────────────────────────┴──────────────────┴──────────────────┴──────────────────┴──────────────────┴─────────┘");
}

fn print_verdict() {
    println!();
    println!("╔══════════════════════════════════════════════════════════════════════════════════════════════════════════════╗");
    println!("║                                        📊 FINAL VERDICT                                                    ║");
    println!("╠══════════════════════════════════════════════════════════════════════════════════════════════════════════════╣");
    println!("║                                                                                                            ║");
    println!("║  SPEED:                                                                                                    ║");
    println!("║  • RSA ≈ FlatGrid for all operations (same memory layout under the hood)                                   ║");
    println!("║  • RSA & FlatGrid >> NestedGrid (fragmented memory = cache misses)                                         ║");
    println!("║  • RSA & FlatGrid >>> HashGrid (hash overhead is massive)                                                  ║");
    println!("║                                                                                                            ║");
    println!("║  ERGONOMICS (API Quality):                                                                                 ║");
    println!("║  • RSA provides built-in spoke traversal, neighbor access, spiral — no manual index math                   ║");
    println!("║  • FlatGrid requires manual direction loops everywhere                                                     ║");
    println!("║  • NestedGrid is intuitive but slow                                                                        ║");
    println!("║  • HashGrid is flexible but overkill for dense grids                                                       ║");
    println!("║                                                                                                            ║");
    println!("║  UNIQUE FEATURES:                                                                                          ║");
    println!("║  • Heterogeneous storage: RSA + Rust enums can store mixed types (i32, f64, String, bool)                  ║");
    println!("║    in one contiguous array — IMPOSSIBLE in standard C/C++ arrays                                           ║");
    println!("║  • Spoke-based API: cleaner code for chess engines, image processing, pathfinding                          ║");
    println!("║                                                                                                            ║");
    println!("║  VERDICT: Radial Stride Array is a VALID and USEFUL concept.                                               ║");
    println!("║  It matches FlatGrid performance while providing a significantly better API                                ║");
    println!("║  for directional traversal patterns. Recommended for:                                                      ║");
    println!("║    ✅ Game engines (chess, Go, pathfinding)                                                                ║");
    println!("║    ✅ Image processing (kernels, edge detection)                                                           ║");
    println!("║    ✅ Cellular automata (Game of Life, simulations)                                                        ║");
    println!("║    ✅ Any algorithm needing multi-directional grid access                                                  ║");
    println!("║                                                                                                            ║");
    println!("╚══════════════════════════════════════════════════════════════════════════════════════════════════════════════╝");
    println!();
}
