//! # Algorithm Benchmarks
//!
//! Real-world algorithm implementations using each data structure,
//! testing RSA's directional traversal advantage.

use crate::radial_stride_array::{Direction, RadialStrideArray};
use crate::comparison::{FlatGrid, NestedGrid, HashGrid};

// ============================================================================
// Word Search — search for a word in all 8 directions (LeetCode #79 style)
// ============================================================================

/// Word search using RSA's built-in spoke traversal.
pub fn word_search_rsa(rsa: &RadialStrideArray<char>, word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let len = chars.len();
    if len == 0 {
        return false;
    }
    for r in 0..rsa.rows() {
        for c in 0..rsa.cols() {
            if rsa.get(r, c) == Some(&chars[0]) {
                for dir in &Direction::ALL_8 {
                    let walk = rsa.walk_from(r, c, *dir, 1, len);
                    if walk.len() == len && walk.iter().zip(chars.iter()).all(|(&&a, &b)| a == b) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Word search using FlatGrid with manual index math.
pub fn word_search_flat(grid: &FlatGrid<char>, word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let len = chars.len();
    if len == 0 {
        return false;
    }
    let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if grid.get(r, c) == Some(&chars[0]) {
                for (dr, dc) in &dirs {
                    let walk = grid.walk_direction(r, c, *dr, *dc, len);
                    if walk.len() == len && walk.iter().zip(chars.iter()).all(|(&&a, &b)| a == b) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Word search using NestedGrid.
pub fn word_search_nested(grid: &NestedGrid<char>, word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let len = chars.len();
    if len == 0 {
        return false;
    }
    let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            if grid.get(r, c) == Some(&chars[0]) {
                for (dr, dc) in &dirs {
                    let walk = grid.walk_direction(r, c, *dr, *dc, len);
                    if walk.len() == len && walk.iter().zip(chars.iter()).all(|(&&a, &b)| a == b) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Word search using HashGrid.
pub fn word_search_hash(grid: &HashGrid<char>, word: &str) -> bool {
    let chars: Vec<char> = word.chars().collect();
    let len = chars.len();
    if len == 0 {
        return false;
    }
    let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
    for r in 0..grid.rows() as i32 {
        for c in 0..grid.cols() as i32 {
            if grid.get(r, c) == Some(&chars[0]) {
                for (dr, dc) in &dirs {
                    let walk = grid.walk_direction(r, c, *dr, *dc, len);
                    if walk.len() == len && walk.iter().zip(chars.iter()).all(|(&&a, &b)| a == b) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

// ============================================================================
// Game of Life — count neighbors for each cell
// ============================================================================

/// One generation of Game of Life using RSA's neighbor method.
pub fn game_of_life_rsa(rsa: &RadialStrideArray<u8>) -> RadialStrideArray<u8> {
    let mut next = RadialStrideArray::<u8>::new(rsa.rows(), rsa.cols());
    for r in 0..rsa.rows() {
        for c in 0..rsa.cols() {
            let alive = *rsa.get(r, c).unwrap_or(&0) == 1;
            // Sum into u16 to prevent u8 overflow (max possible = 8 * 255 = 2040)
            let live_neighbors: u16 = rsa.neighbors(r, c).iter().map(|&&v| v as u16).sum();
            let next_state = match (alive, live_neighbors) {
                (true, 2) | (true, 3) => 1,
                (false, 3) => 1,
                _ => 0,
            };
            next.set(r, c, next_state);
        }
    }
    next
}

/// One generation of Game of Life using FlatGrid.
pub fn game_of_life_flat(grid: &FlatGrid<u8>) -> FlatGrid<u8> {
    let mut next = FlatGrid::<u8>::new(grid.rows(), grid.cols());
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            let alive = *grid.get(r, c).unwrap_or(&0) == 1;
            let live_neighbors: u16 = grid.neighbors(r, c).iter().map(|&&v| v as u16).sum();
            let next_state = match (alive, live_neighbors) {
                (true, 2) | (true, 3) => 1,
                (false, 3) => 1,
                _ => 0,
            };
            next.set(r, c, next_state);
        }
    }
    next
}

/// One generation of Game of Life using NestedGrid.
pub fn game_of_life_nested(grid: &NestedGrid<u8>) -> NestedGrid<u8> {
    let mut next = NestedGrid::<u8>::new(grid.rows(), grid.cols());
    for r in 0..grid.rows() {
        for c in 0..grid.cols() {
            let alive = *grid.get(r, c).unwrap_or(&0) == 1;
            let live_neighbors: u16 = grid.neighbors(r, c).iter().map(|&&v| v as u16).sum();
            let next_state = match (alive, live_neighbors) {
                (true, 2) | (true, 3) => 1,
                (false, 3) => 1,
                _ => 0,
            };
            next.set(r, c, next_state);
        }
    }
    next
}

/// One generation of Game of Life using HashGrid.
pub fn game_of_life_hash(grid: &HashGrid<u8>) -> HashGrid<u8> {
    let mut next = HashGrid::<u8>::new(grid.rows(), grid.cols());
    for r in 0..grid.rows() as i32 {
        for c in 0..grid.cols() as i32 {
            let alive = *grid.get(r, c).unwrap_or(&0) == 1;
            let live_neighbors: u16 = grid.neighbors(r, c).iter().map(|&&v| v as u16).sum();
            let next_state = match (alive, live_neighbors) {
                (true, 2) | (true, 3) => 1,
                (false, 3) => 1,
                _ => 0,
            };
            next.set(r, c, next_state);
        }
    }
    next
}

// ============================================================================
// N-Queens diagonal validation
// ============================================================================

/// Check if placing a queen at (row, col) conflicts with existing queens.
/// Uses RSA's spoke traversal to check all 4 diagonal/straight directions.
pub fn is_safe_rsa(board: &RadialStrideArray<u8>, row: usize, col: usize) -> bool {
    // Check all 8 directions from (row, col) — any queen along a spoke = conflict
    let dirs = [
        Direction::LEFT, Direction::UP,
        Direction::UP_LEFT, Direction::UP_RIGHT,
        // Only need to check backwards since we place queens top-to-bottom
    ];
    for dir in &dirs {
        let walk = board.walk_from(row, col, *dir, 1, board.rows().max(board.cols()));
        for val in walk {
            if *val == 1 {
                return false;
            }
        }
    }
    true
}

/// Check if placing a queen at (row, col) is safe using FlatGrid.
pub fn is_safe_flat(board: &FlatGrid<u8>, row: usize, col: usize) -> bool {
    let dirs: [(i32, i32); 4] = [(0, -1), (-1, 0), (-1, -1), (-1, 1)];
    let max_steps = board.rows().max(board.cols());
    for (dr, dc) in &dirs {
        let walk = board.walk_direction(row, col, *dr, *dc, max_steps);
        for val in walk {
            if *val == 1 {
                return false;
            }
        }
    }
    true
}

// ============================================================================
// Sobel Edge Detection (directional kernel)
// ============================================================================

/// Apply Sobel edge detection using RSA's directional access.
/// Requires at least a 3×3 grid; smaller grids return zeros.
pub fn sobel_edge_rsa(input: &RadialStrideArray<f64>) -> RadialStrideArray<f64> {
    let rows = input.rows();
    let cols = input.cols();
    let mut output = RadialStrideArray::<f64>::new(rows, cols);

    if rows < 3 || cols < 3 {
        return output;
    }

    // Sobel kernels
    let gx: [[f64; 3]; 3] = [[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
    let gy: [[f64; 3]; 3] = [[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];

    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            let mut sx = 0.0;
            let mut sy = 0.0;
            for kr in 0..3 {
                for kc in 0..3 {
                    let val = input.get(r + kr - 1, c + kc - 1).unwrap_or(&0.0);
                    sx += val * gx[kr][kc];
                    sy += val * gy[kr][kc];
                }
            }
            let magnitude = (sx * sx + sy * sy).sqrt();
            output.set(r, c, magnitude);
        }
    }
    output
}

/// Apply Sobel edge detection using FlatGrid.
/// Requires at least a 3×3 grid; smaller grids return zeros.
pub fn sobel_edge_flat(input: &FlatGrid<f64>) -> FlatGrid<f64> {
    let rows = input.rows();
    let cols = input.cols();
    let mut output = FlatGrid::<f64>::new(rows, cols);

    if rows < 3 || cols < 3 {
        return output;
    }

    let gx: [[f64; 3]; 3] = [[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
    let gy: [[f64; 3]; 3] = [[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];

    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            let mut sx = 0.0;
            let mut sy = 0.0;
            for kr in 0..3 {
                for kc in 0..3 {
                    let val = input.get(r + kr - 1, c + kc - 1).unwrap_or(&0.0);
                    sx += val * gx[kr][kc];
                    sy += val * gy[kr][kc];
                }
            }
            output.set(r, c, (sx * sx + sy * sy).sqrt());
        }
    }
    output
}

/// Apply Sobel edge detection using NestedGrid.
/// Requires at least a 3×3 grid; smaller grids return zeros.
pub fn sobel_edge_nested(input: &NestedGrid<f64>) -> NestedGrid<f64> {
    let rows = input.rows();
    let cols = input.cols();
    let mut output = NestedGrid::<f64>::new(rows, cols);

    if rows < 3 || cols < 3 {
        return output;
    }

    let gx: [[f64; 3]; 3] = [[-1.0, 0.0, 1.0], [-2.0, 0.0, 2.0], [-1.0, 0.0, 1.0]];
    let gy: [[f64; 3]; 3] = [[-1.0, -2.0, -1.0], [0.0, 0.0, 0.0], [1.0, 2.0, 1.0]];

    for r in 1..rows - 1 {
        for c in 1..cols - 1 {
            let mut sx = 0.0;
            let mut sy = 0.0;
            for kr in 0..3 {
                for kc in 0..3 {
                    let val = input.get(r + kr - 1, c + kc - 1).unwrap_or(&0.0);
                    sx += val * gx[kr][kc];
                    sy += val * gy[kr][kc];
                }
            }
            output.set(r, c, (sx * sx + sy * sy).sqrt());
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_word_grid() -> Vec<char> {
        // 4x4 grid with "RUST" hidden diagonally
        let grid = vec![
            'R', 'A', 'B', 'C',
            'X', 'U', 'D', 'E',
            'F', 'G', 'S', 'H',
            'I', 'J', 'K', 'T',
        ];
        grid
    }

    #[test]
    fn test_word_search_rsa_found() {
        let data = make_word_grid();
        let rsa = RadialStrideArray::from_vec(4, 4, data);
        assert!(word_search_rsa(&rsa, "RUST"));
    }

    #[test]
    fn test_word_search_rsa_not_found() {
        let data = make_word_grid();
        let rsa = RadialStrideArray::from_vec(4, 4, data);
        assert!(!word_search_rsa(&rsa, "PYTHON"));
    }

    #[test]
    fn test_word_search_flat_found() {
        let data = make_word_grid();
        let grid = FlatGrid::from_vec(4, 4, data);
        assert!(word_search_flat(&grid, "RUST"));
    }

    #[test]
    fn test_word_search_nested_found() {
        let data = make_word_grid();
        let grid = NestedGrid::from_vec(4, 4, data);
        assert!(word_search_nested(&grid, "RUST"));
    }

    #[test]
    fn test_word_search_hash_found() {
        let data = make_word_grid();
        let grid = HashGrid::from_vec(4, 4, data);
        assert!(word_search_hash(&grid, "RUST"));
    }

    #[test]
    fn test_game_of_life_rsa() {
        // Blinker pattern: should oscillate
        let mut rsa = RadialStrideArray::<u8>::new(5, 5);
        rsa.set(2, 1, 1); rsa.set(2, 2, 1); rsa.set(2, 3, 1);
        let next = game_of_life_rsa(&rsa);
        assert_eq!(next.get(1, 2), Some(&1));
        assert_eq!(next.get(2, 2), Some(&1));
        assert_eq!(next.get(3, 2), Some(&1));
    }

    #[test]
    fn test_n_queens_safety_rsa() {
        let mut board = RadialStrideArray::<u8>::new(8, 8);
        board.set(0, 0, 1); // Queen at (0,0)
        assert!(!is_safe_rsa(&board, 1, 1)); // Diagonal conflict
        assert!(!is_safe_rsa(&board, 0, 3)); // Same row
        assert!(!is_safe_rsa(&board, 3, 0)); // Same column
        assert!(is_safe_rsa(&board, 1, 2));  // Safe
    }

    #[test]
    fn test_sobel_basic() {
        let mut input = RadialStrideArray::<f64>::new(5, 5);
        // Create a vertical edge
        for r in 0..5 {
            for c in 0..5 {
                input.set(r, c, if c >= 3 { 255.0 } else { 0.0 });
            }
        }
        let output = sobel_edge_rsa(&input);
        // Edge should be detected around column 2-3
        let edge_val = output.get(2, 2).unwrap();
        assert!(*edge_val > 0.0, "Should detect edge");
    }

    // ===================== EDGE CASE TESTS =====================

    #[test]
    fn test_word_search_empty_word() {
        let data = make_word_grid();
        let rsa = RadialStrideArray::from_vec(4, 4, data.clone());
        let flat = FlatGrid::from_vec(4, 4, data.clone());
        let nested = NestedGrid::from_vec(4, 4, data.clone());
        let hash = HashGrid::from_vec(4, 4, data);
        assert!(!word_search_rsa(&rsa, ""));
        assert!(!word_search_flat(&flat, ""));
        assert!(!word_search_nested(&nested, ""));
        assert!(!word_search_hash(&hash, ""));
    }

    #[test]
    fn test_word_search_single_char() {
        let data = make_word_grid();
        let rsa = RadialStrideArray::from_vec(4, 4, data);
        // 'R' exists at (0,0)
        assert!(word_search_rsa(&rsa, "R"));
        // 'Z' does not exist
        assert!(!word_search_rsa(&rsa, "Z"));
    }

    #[test]
    fn test_word_search_longer_than_grid() {
        let data = make_word_grid();
        let rsa = RadialStrideArray::from_vec(4, 4, data);
        // A word longer than any grid dimension — impossible to find
        assert!(!word_search_rsa(&rsa, "ABCDEFGHIJKLMNOP"));
    }

    #[test]
    fn test_game_of_life_1x1() {
        // Single cell: alive cell with 0 neighbors → dies
        let mut rsa = RadialStrideArray::<u8>::new(1, 1);
        rsa.set(0, 0, 1);
        let next = game_of_life_rsa(&rsa);
        assert_eq!(next.get(0, 0), Some(&0)); // dies from underpopulation
    }

    #[test]
    fn test_game_of_life_0x0() {
        let rsa = RadialStrideArray::<u8>::new(0, 0);
        let next = game_of_life_rsa(&rsa);
        assert_eq!(next.rows(), 0);
        assert_eq!(next.cols(), 0);
    }

    #[test]
    fn test_game_of_life_still_life_block() {
        // 2x2 block in a 4x4 grid — should remain unchanged (still life)
        let mut rsa = RadialStrideArray::<u8>::new(4, 4);
        rsa.set(1, 1, 1); rsa.set(1, 2, 1);
        rsa.set(2, 1, 1); rsa.set(2, 2, 1);
        let next = game_of_life_rsa(&rsa);
        assert_eq!(next.get(1, 1), Some(&1));
        assert_eq!(next.get(1, 2), Some(&1));
        assert_eq!(next.get(2, 1), Some(&1));
        assert_eq!(next.get(2, 2), Some(&1));
    }

    #[test]
    fn test_n_queens_safety_flat() {
        let mut board = FlatGrid::<u8>::new(8, 8);
        board.set(0, 0, 1); // Queen at (0,0)
        assert!(!is_safe_flat(&board, 1, 1)); // Diagonal conflict
        assert!(!is_safe_flat(&board, 0, 3)); // Same row
        assert!(!is_safe_flat(&board, 3, 0)); // Same column
        assert!(is_safe_flat(&board, 1, 2));  // Safe
    }

    #[test]
    fn test_sobel_2x2_grid() {
        // 2x2 is too small for Sobel — should return zeros without panic
        let input = RadialStrideArray::<f64>::new(2, 2);
        let output = sobel_edge_rsa(&input);
        assert_eq!(output.rows(), 2);
        assert_eq!(output.cols(), 2);
        // All values should be 0.0 (no computation possible)
        for r in 0..2 {
            for c in 0..2 {
                assert_eq!(output.get(r, c), Some(&0.0));
            }
        }
    }

    #[test]
    fn test_sobel_1x1_grid() {
        let input = RadialStrideArray::<f64>::new(1, 1);
        let output = sobel_edge_rsa(&input);
        assert_eq!(output.rows(), 1);
        assert_eq!(output.cols(), 1);
    }

    #[test]
    fn test_sobel_0x0_grid() {
        let input = RadialStrideArray::<f64>::new(0, 0);
        let output = sobel_edge_rsa(&input);
        assert_eq!(output.rows(), 0);
        assert_eq!(output.cols(), 0);
    }

    #[test]
    fn test_sobel_flat_small() {
        let input = FlatGrid::<f64>::new(2, 2);
        let output = sobel_edge_flat(&input);
        assert_eq!(output.rows(), 2);
    }

    #[test]
    fn test_sobel_nested_small() {
        let input = NestedGrid::<f64>::new(1, 5);
        let output = sobel_edge_nested(&input);
        assert_eq!(output.rows(), 1);
    }

    #[test]
    fn test_game_of_life_flat_blinker() {
        let mut flat = FlatGrid::<u8>::new(5, 5);
        flat.set(2, 1, 1); flat.set(2, 2, 1); flat.set(2, 3, 1);
        let next = game_of_life_flat(&flat);
        assert_eq!(next.get(1, 2), Some(&1));
        assert_eq!(next.get(2, 2), Some(&1));
        assert_eq!(next.get(3, 2), Some(&1));
    }
}
