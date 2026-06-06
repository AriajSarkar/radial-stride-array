//! # Comparison Data Structures
//!
//! These are the competing array structures we benchmark RSA against.

use std::collections::HashMap;

// ============================================================================
// FlatGrid — simple contiguous flat Vec<T>, row-major order
// ============================================================================

/// A plain flat grid — same memory layout as RSA but without spoke traversal API.
/// This is the "manual index math" approach.
#[derive(Debug, Clone)]
pub struct FlatGrid<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
}

impl<T: Clone + Default> FlatGrid<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![T::default(); rows * cols],
            rows,
            cols,
        }
    }

    pub fn from_vec(rows: usize, cols: usize, data: Vec<T>) -> Self {
        assert_eq!(data.len(), rows * cols);
        Self { data, rows, cols }
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn cols(&self) -> usize { self.cols }
    pub fn data(&self) -> &[T] { &self.data }

    #[inline(always)]
    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        if r < self.rows && c < self.cols {
            Some(&self.data[r * self.cols + c])
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn get_mut(&mut self, r: usize, c: usize) -> Option<&mut T> {
        if r < self.rows && c < self.cols {
            Some(&mut self.data[r * self.cols + c])
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set(&mut self, r: usize, c: usize, val: T) -> bool {
        if r < self.rows && c < self.cols {
            self.data[r * self.cols + c] = val;
            true
        } else {
            false
        }
    }

    /// Manual diagonal walk — no built-in API, you write the loop yourself.
    pub fn walk_direction(&self, start_r: usize, start_c: usize, dr: i32, dc: i32, max_steps: usize) -> Vec<&T> {
        let mut results = Vec::new();
        for k in 0..max_steps {
            let r = start_r as i64 + k as i64 * dr as i64;
            let c = start_c as i64 + k as i64 * dc as i64;
            if r < 0 || c < 0 || r as usize >= self.rows || c as usize >= self.cols {
                break;
            }
            results.push(&self.data[r as usize * self.cols + c as usize]);
        }
        results
    }

    /// Manual 8-neighbor access
    pub fn neighbors(&self, r: usize, c: usize) -> Vec<&T> {
        let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
        let mut result = Vec::with_capacity(8);
        for (dr, dc) in &dirs {
            let nr = r as i64 + *dr as i64;
            let nc = c as i64 + *dc as i64;
            if nr >= 0 && nc >= 0 && (nr as usize) < self.rows && (nc as usize) < self.cols {
                result.push(&self.data[nr as usize * self.cols + nc as usize]);
            }
        }
        result
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    pub fn memory_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.data.len() * std::mem::size_of::<T>()
    }
}

// ============================================================================
// NestedGrid — Vec<Vec<T>>, the naive textbook approach
// ============================================================================

/// Nested Vec<Vec<T>> — the typical beginner approach.
/// Each row is a separate heap allocation → poor cache locality.
#[derive(Debug, Clone)]
pub struct NestedGrid<T> {
    data: Vec<Vec<T>>,
    rows: usize,
    cols: usize,
}

impl<T: Clone + Default> NestedGrid<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![vec![T::default(); cols]; rows],
            rows,
            cols,
        }
    }

    pub fn from_vec(rows: usize, cols: usize, flat: Vec<T>) -> Self {
        assert_eq!(flat.len(), rows * cols);
        let mut data = Vec::with_capacity(rows);
        for r in 0..rows {
            let start = r * cols;
            data.push(flat[start..start + cols].to_vec());
        }
        Self { data, rows, cols }
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn cols(&self) -> usize { self.cols }

    #[inline(always)]
    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        self.data.get(r).and_then(|row| row.get(c))
    }

    #[inline(always)]
    pub fn get_mut(&mut self, r: usize, c: usize) -> Option<&mut T> {
        self.data.get_mut(r).and_then(|row| row.get_mut(c))
    }

    #[inline(always)]
    pub fn set(&mut self, r: usize, c: usize, val: T) -> bool {
        if r < self.rows && c < self.cols {
            self.data[r][c] = val;
            true
        } else {
            false
        }
    }

    pub fn walk_direction(&self, start_r: usize, start_c: usize, dr: i32, dc: i32, max_steps: usize) -> Vec<&T> {
        let mut results = Vec::new();
        for k in 0..max_steps {
            let r = start_r as i64 + k as i64 * dr as i64;
            let c = start_c as i64 + k as i64 * dc as i64;
            if r < 0 || c < 0 || r as usize >= self.rows || c as usize >= self.cols {
                break;
            }
            results.push(&self.data[r as usize][c as usize]);
        }
        results
    }

    pub fn neighbors(&self, r: usize, c: usize) -> Vec<&T> {
        let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
        let mut result = Vec::with_capacity(8);
        for (dr, dc) in &dirs {
            let nr = r as i64 + *dr as i64;
            let nc = c as i64 + *dc as i64;
            if nr >= 0 && nc >= 0 && (nr as usize) < self.rows && (nc as usize) < self.cols {
                result.push(&self.data[nr as usize][nc as usize]);
            }
        }
        result
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter().flat_map(|row| row.iter())
    }

    pub fn memory_bytes(&self) -> usize {
        let struct_size = std::mem::size_of::<Self>();
        let outer_vec = self.rows * std::mem::size_of::<Vec<T>>();
        let inner_data = self.rows * self.cols * std::mem::size_of::<T>();
        struct_size + outer_vec + inner_data
    }
}

// ============================================================================
// HashGrid — HashMap<(i32, i32), T>, sparse but flexible
// ============================================================================

/// HashMap-based sparse grid. Most flexible but slowest due to hashing overhead.
/// Used when the grid is sparse or when coordinates can be negative.
#[derive(Debug, Clone)]
pub struct HashGrid<T> {
    data: HashMap<(i32, i32), T>,
    rows: usize,
    cols: usize,
}

impl<T: Clone + Default> HashGrid<T> {
    pub fn new(rows: usize, cols: usize) -> Self {
        let mut data = HashMap::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                data.insert((r as i32, c as i32), T::default());
            }
        }
        Self { data, rows, cols }
    }

    pub fn from_vec(rows: usize, cols: usize, flat: Vec<T>) -> Self {
        assert_eq!(flat.len(), rows * cols);
        let mut data = HashMap::with_capacity(rows * cols);
        for r in 0..rows {
            for c in 0..cols {
                data.insert((r as i32, c as i32), flat[r * cols + c].clone());
            }
        }
        Self { data, rows, cols }
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn cols(&self) -> usize { self.cols }

    #[inline(always)]
    pub fn get(&self, r: i32, c: i32) -> Option<&T> {
        self.data.get(&(r, c))
    }

    #[inline(always)]
    pub fn set(&mut self, r: i32, c: i32, val: T) {
        self.data.insert((r, c), val);
    }

    pub fn walk_direction(&self, start_r: i32, start_c: i32, dr: i32, dc: i32, max_steps: usize) -> Vec<&T> {
        let mut results = Vec::new();
        for k in 0..max_steps {
            let r = start_r as i64 + k as i64 * dr as i64;
            let c = start_c as i64 + k as i64 * dc as i64;
            if let Some(val) = self.data.get(&(r as i32, c as i32)) {
                // Verify the i64→i32 round-trip is lossless
                if r as i32 as i64 == r && c as i32 as i64 == c {
                    results.push(val);
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        results
    }

    pub fn neighbors(&self, r: i32, c: i32) -> Vec<&T> {
        let dirs = [(0i32,1i32),(1,0),(0,-1),(-1,0),(1,1),(1,-1),(-1,1),(-1,-1)];
        let mut result = Vec::with_capacity(8);
        for (dr, dc) in &dirs {
            if let Some(val) = self.data.get(&(r + dr, c + dc)) {
                result.push(val);
            }
        }
        result
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.values()
    }

    pub fn memory_bytes(&self) -> usize {
        // HashMap overhead is significant
        std::mem::size_of::<Self>()
            + self.data.len() * (std::mem::size_of::<(i32, i32)>() + std::mem::size_of::<T>() + 8) // ~8 bytes hash overhead per entry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_flat_grid() {
        let mut grid = FlatGrid::<i32>::new(3, 3);
        grid.set(1, 1, 42);
        assert_eq!(grid.get(1, 1), Some(&42));
        assert_eq!(grid.get(5, 5), None);
    }

    #[test]
    fn test_nested_grid() {
        let mut grid = NestedGrid::<i32>::new(3, 3);
        grid.set(1, 1, 42);
        assert_eq!(grid.get(1, 1), Some(&42));
        assert_eq!(grid.get(5, 5), None);
    }

    #[test]
    fn test_hash_grid() {
        let mut grid = HashGrid::<i32>::new(3, 3);
        grid.set(1, 1, 42);
        assert_eq!(grid.get(1, 1), Some(&42));
        assert_eq!(grid.get(5, 5), None);
    }

    #[test]
    fn test_flat_grid_direction() {
        let data: Vec<i32> = (1..=9).collect();
        let grid = FlatGrid::from_vec(3, 3, data);
        let walk = grid.walk_direction(0, 0, 1, 1, 3);
        assert_eq!(walk, vec![&1, &5, &9]); // diagonal
    }

    #[test]
    fn test_nested_grid_direction() {
        let data: Vec<i32> = (1..=9).collect();
        let grid = NestedGrid::from_vec(3, 3, data);
        let walk = grid.walk_direction(0, 0, 1, 1, 3);
        assert_eq!(walk, vec![&1, &5, &9]);
    }

    #[test]
    fn test_hash_grid_direction() {
        let data: Vec<i32> = (1..=9).collect();
        let grid = HashGrid::from_vec(3, 3, data);
        let walk = grid.walk_direction(0, 0, 1, 1, 3);
        assert_eq!(walk, vec![&1, &5, &9]);
    }
}
