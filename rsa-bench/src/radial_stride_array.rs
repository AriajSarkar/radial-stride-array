//! # Radial Stride Array
//!
//! The core data structure: a contiguous flat array with built-in support for
//! directional (spoke-based) traversal from any center point.

use std::fmt;

/// Direction vector for spoke traversal: (row_delta, col_delta)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Direction {
    pub dr: i32,
    pub dc: i32,
}

impl Direction {
    pub const fn new(dr: i32, dc: i32) -> Self {
        Self { dr, dc }
    }

    // Standard 8 compass directions
    pub const RIGHT: Direction = Direction { dr: 0, dc: 1 };
    pub const LEFT: Direction = Direction { dr: 0, dc: -1 };
    pub const DOWN: Direction = Direction { dr: 1, dc: 0 };
    pub const UP: Direction = Direction { dr: -1, dc: 0 };
    pub const DOWN_RIGHT: Direction = Direction { dr: 1, dc: 1 };
    pub const DOWN_LEFT: Direction = Direction { dr: 1, dc: -1 };
    pub const UP_RIGHT: Direction = Direction { dr: -1, dc: 1 };
    pub const UP_LEFT: Direction = Direction { dr: -1, dc: -1 };

    /// All 8 compass directions
    pub const ALL_8: [Direction; 8] = [
        Self::RIGHT,
        Self::DOWN_RIGHT,
        Self::DOWN,
        Self::DOWN_LEFT,
        Self::LEFT,
        Self::UP_LEFT,
        Self::UP,
        Self::UP_RIGHT,
    ];

    /// Generate N evenly-ish spaced directions (approximation using integer vectors).
    /// Duplicates from rounding are removed, so result len may be < n.
    pub fn n_spokes(n: usize) -> Vec<Direction> {
        if n == 0 {
            return vec![];
        }
        let mut seen = std::collections::HashSet::new();
        let mut dirs = Vec::with_capacity(n);
        for i in 0..n {
            let angle = 2.0 * std::f64::consts::PI * (i as f64) / (n as f64);
            let dr = angle.sin().round() as i32;
            let dc = angle.cos().round() as i32;
            // Avoid (0,0) direction and duplicates
            let dir = if dr != 0 || dc != 0 {
                Direction::new(dr, dc)
            } else {
                Direction::new(0, 1) // fallback to right
            };
            if seen.insert((dir.dr, dir.dc)) {
                dirs.push(dir);
            }
        }
        dirs
    }
}

impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match (self.dr, self.dc) {
            (0, 1) => "→",
            (0, -1) => "←",
            (1, 0) => "↓",
            (-1, 0) => "↑",
            (1, 1) => "↘",
            (1, -1) => "↙",
            (-1, 1) => "↗",
            (-1, -1) => "↖",
            _ => "⟡",
        };
        write!(f, "{}({},{})", name, self.dr, self.dc)
    }
}

/// The Radial Stride Array — a flat contiguous 2D array with built-in spoke traversal.
///
/// Memory layout: row-major flat Vec<T> of size rows * cols.
/// Supports O(1) random access and efficient directional iteration.
#[derive(Debug, Clone)]
pub struct RadialStrideArray<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
    center_r: usize,
    center_c: usize,
}

impl<T: Clone + Default> RadialStrideArray<T> {
    /// Create a new RSA filled with default values, center auto-computed.
    /// For 0×0 grids, center defaults to (0, 0) but no elements exist.
    pub fn new(rows: usize, cols: usize) -> Self {
        Self {
            data: vec![T::default(); rows.checked_mul(cols).expect("grid size overflow")],
            rows,
            cols,
            center_r: if rows > 0 { rows / 2 } else { 0 },
            center_c: if cols > 0 { cols / 2 } else { 0 },
        }
    }

    /// Create from existing data (row-major order).
    pub fn from_vec(rows: usize, cols: usize, data: Vec<T>) -> Self {
        let expected = rows.checked_mul(cols).expect("grid size overflow");
        assert_eq!(data.len(), expected, "Data length must match rows * cols");
        Self {
            data,
            rows,
            cols,
            center_r: if rows > 0 { rows / 2 } else { 0 },
            center_c: if cols > 0 { cols / 2 } else { 0 },
        }
    }

    /// Create with a custom center point.
    /// Panics if center is outside the grid, or if rows/cols are 0.
    pub fn with_center(rows: usize, cols: usize, center_r: usize, center_c: usize) -> Self {
        assert!(rows > 0 && cols > 0, "with_center requires non-empty grid");
        assert!(center_r < rows && center_c < cols, "Center out of bounds");
        Self {
            data: vec![T::default(); rows.checked_mul(cols).expect("grid size overflow")],
            rows,
            cols,
            center_r,
            center_c,
        }
    }

    pub fn rows(&self) -> usize { self.rows }
    pub fn cols(&self) -> usize { self.cols }
    pub fn center(&self) -> (usize, usize) { (self.center_r, self.center_c) }
    pub fn data(&self) -> &[T] { &self.data }

    /// Set center point.
    pub fn set_center(&mut self, r: usize, c: usize) {
        assert!(r < self.rows && c < self.cols, "Center out of bounds");
        self.center_r = r;
        self.center_c = c;
    }

    /// Flat index from (row, col). Returns None if out of bounds.
    #[inline(always)]
    pub fn index(&self, r: usize, c: usize) -> Option<usize> {
        if r < self.rows && c < self.cols {
            Some(r * self.cols + c)
        } else {
            None
        }
    }

    /// Flat index from (row, col) without bounds checking.
    ///
    /// # Safety
    /// Caller must ensure `r < self.rows` and `c < self.cols`.
    /// Using the returned index on an out-of-bounds (r, c) will cause
    /// a panic or out-of-bounds read when used to index `self.data`.
    #[inline(always)]
    pub unsafe fn index_unchecked(&self, r: usize, c: usize) -> usize {
        r * self.cols + c
    }

    /// Get element at (r, c).
    #[inline(always)]
    pub fn get(&self, r: usize, c: usize) -> Option<&T> {
        self.index(r, c).map(|i| &self.data[i])
    }

    /// Get mutable element at (r, c).
    #[inline(always)]
    pub fn get_mut(&mut self, r: usize, c: usize) -> Option<&mut T> {
        self.index(r, c).map(|i| &mut self.data[i])
    }

    /// Set element at (r, c). Returns false if out of bounds.
    #[inline(always)]
    pub fn set(&mut self, r: usize, c: usize, val: T) -> bool {
        if let Some(i) = self.index(r, c) {
            self.data[i] = val;
            true
        } else {
            false
        }
    }

    /// Walk along a spoke from the current center in the given direction.
    /// Returns elements at steps 1, 2, 3... until hitting a boundary.
    /// stride controls how many direction-steps per element (default 1).
    pub fn walk_spoke(&self, dir: Direction, stride: usize) -> Vec<&T> {
        if self.rows == 0 || self.cols == 0 {
            return Vec::new();
        }
        let stride = stride.max(1);
        let mut results = Vec::new();
        let mut k: usize = 1;
        loop {
            // Use checked arithmetic to prevent overflow
            let step = match k.checked_mul(stride) {
                Some(s) => s,
                None => break,
            };
            let dr_total = (step as i64) * (dir.dr as i64);
            let dc_total = (step as i64) * (dir.dc as i64);
            let r = self.center_r as i64 + dr_total;
            let c = self.center_c as i64 + dc_total;
            if r < 0 || c < 0 || r >= self.rows as i64 || c >= self.cols as i64 {
                break;
            }
            let (ru, cu) = (r as usize, c as usize);
            results.push(&self.data[ru * self.cols + cu]);
            k += 1;
        }
        results
    }

    /// Walk from a specific origin (not center) in a direction.
    pub fn walk_from(&self, origin_r: usize, origin_c: usize, dir: Direction, stride: usize, max_steps: usize) -> Vec<&T> {
        if self.rows == 0 || self.cols == 0 {
            return Vec::new();
        }
        let stride = stride.max(1);
        let mut results = Vec::new();
        for k in 0..max_steps {
            let step = match k.checked_mul(stride) {
                Some(s) => s,
                None => break,
            };
            let dr_total = (step as i64) * (dir.dr as i64);
            let dc_total = (step as i64) * (dir.dc as i64);
            let r = origin_r as i64 + dr_total;
            let c = origin_c as i64 + dc_total;
            if r < 0 || c < 0 || r >= self.rows as i64 || c >= self.cols as i64 {
                break;
            }
            let (ru, cu) = (r as usize, c as usize);
            results.push(&self.data[ru * self.cols + cu]);
        }
        results
    }

    /// Collect values along all 8 directions from center.
    pub fn all_spokes(&self, stride: usize) -> Vec<(Direction, Vec<&T>)> {
        Direction::ALL_8
            .iter()
            .map(|&dir| (dir, self.walk_spoke(dir, stride)))
            .collect()
    }

    /// Set values along a spoke from center.
    pub fn set_spoke(&mut self, dir: Direction, stride: usize, values: &[T]) {
        if self.rows == 0 || self.cols == 0 {
            return;
        }
        let stride = stride.max(1);
        for (k, val) in values.iter().enumerate() {
            let step = match (k + 1).checked_mul(stride) {
                Some(s) => s,
                None => break,
            };
            let dr_total = (step as i64) * (dir.dr as i64);
            let dc_total = (step as i64) * (dir.dc as i64);
            let r = self.center_r as i64 + dr_total;
            let c = self.center_c as i64 + dc_total;
            if r < 0 || c < 0 || r >= self.rows as i64 || c >= self.cols as i64 {
                break;
            }
            let (ru, cu) = (r as usize, c as usize);
            self.data[ru * self.cols + cu] = val.clone();
        }
    }

    /// Get all 8 neighbors of a cell (Game of Life pattern).
    pub fn neighbors(&self, r: usize, c: usize) -> Vec<&T> {
        let mut result = Vec::with_capacity(8);
        for dir in &Direction::ALL_8 {
            let nr = r as i64 + dir.dr as i64;
            let nc = c as i64 + dir.dc as i64;
            if nr >= 0 && nc >= 0 && (nr as usize) < self.rows && (nc as usize) < self.cols {
                result.push(&self.data[nr as usize * self.cols + nc as usize]);
            }
        }
        result
    }

    /// Iterate all elements in row-major order.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    /// Spiral traversal from center outward.
    /// Uses standard spiral expansion with BFS fallback for degenerate grid shapes.
    pub fn spiral_from_center(&self) -> Vec<&T> {
        let total = self.rows * self.cols;
        if total == 0 {
            return Vec::new();
        }

        let mut result = Vec::with_capacity(total);
        let mut visited = vec![false; total];
        let (mut r, mut c) = (self.center_r, self.center_c);

        // Directions: right, down, left, up
        let dirs: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];
        let mut dir_idx = 0;
        let mut steps_in_dir = 1;
        let mut steps_taken = 0;
        let mut turns = 0;

        let idx = r * self.cols + c;
        result.push(&self.data[idx]);
        visited[idx] = true;

        while result.len() < total {
            let (dr, dc) = dirs[dir_idx];
            let nr = r as i64 + dr as i64;
            let nc = c as i64 + dc as i64;

            // Try to move in the current spiral direction
            let moved = if nr >= 0 && nc >= 0 && (nr as usize) < self.rows && (nc as usize) < self.cols {
                let (nru, ncu) = (nr as usize, nc as usize);
                let ni = nru * self.cols + ncu;
                if !visited[ni] {
                    r = nru;
                    c = ncu;
                    result.push(&self.data[ni]);
                    visited[ni] = true;
                    steps_taken += 1;

                    if steps_taken == steps_in_dir {
                        steps_taken = 0;
                        dir_idx = (dir_idx + 1) % 4;
                        turns += 1;
                        if turns % 2 == 0 {
                            steps_in_dir += 1;
                        }
                    }
                    true
                } else {
                    false
                }
            } else {
                false
            };

            if !moved {
                // Spiral path blocked — try turning to find an unvisited neighbor
                let mut found = false;
                for _attempt in 0..4 {
                    steps_taken = 0;
                    dir_idx = (dir_idx + 1) % 4;
                    turns += 1;
                    if turns % 2 == 0 {
                        steps_in_dir += 1;
                    }

                    let (tdr, tdc) = dirs[dir_idx];
                    let tr = r as i64 + tdr as i64;
                    let tc = c as i64 + tdc as i64;
                    if tr >= 0 && tc >= 0 && (tr as usize) < self.rows && (tc as usize) < self.cols {
                        let (tru, tcu) = (tr as usize, tc as usize);
                        let ti = tru * self.cols + tcu;
                        if !visited[ti] {
                            r = tru;
                            c = tcu;
                            result.push(&self.data[ti]);
                            visited[ti] = true;
                            steps_taken = 1;
                            found = true;
                            break;
                        }
                    }
                }

                if !found {
                    // All 4 adjacent cells are visited or OOB — scan for nearest
                    // unvisited cell by expanding ring distance from current position.
                    // This handles pathological cases like 1×N grids where the spiral
                    // reaches an edge and needs to backtrack.
                    let mut nearest: Option<(usize, usize, usize)> = None; // (dist, row, col)
                    for ri in 0..self.rows {
                        for ci in 0..self.cols {
                            let vi = ri * self.cols + ci;
                            if !visited[vi] {
                                let dist = (r as i64 - ri as i64).unsigned_abs() as usize
                                         + (c as i64 - ci as i64).unsigned_abs() as usize;
                                if nearest.is_none() || dist < nearest.unwrap().0 {
                                    nearest = Some((dist, ri, ci));
                                }
                            }
                        }
                    }
                    match nearest {
                        Some((_, nr, nc)) => {
                            r = nr;
                            c = nc;
                            let ni = r * self.cols + c;
                            result.push(&self.data[ni]);
                            visited[ni] = true;
                            // Reset spiral state from new position
                            steps_taken = 0;
                            steps_in_dir = 1;
                            turns = 0;
                            dir_idx = 0;
                        }
                        None => break, // Truly no unvisited cells left
                    }
                }
            }
        }
        result
    }

    /// Memory usage in bytes (approximate).
    pub fn memory_bytes(&self) -> usize {
        std::mem::size_of::<Self>() + self.data.len() * std::mem::size_of::<T>()
    }
}

impl<T: Clone + Default + fmt::Display> fmt::Display for RadialStrideArray<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for r in 0..self.rows {
            for c in 0..self.cols {
                let val = &self.data[r * self.cols + c];
                if r == self.center_r && c == self.center_c {
                    write!(f, "[{:>3}]", val)?;
                } else {
                    write!(f, " {:>3} ", val)?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_and_access() {
        let mut rsa = RadialStrideArray::<i32>::new(5, 5);
        assert_eq!(rsa.rows(), 5);
        assert_eq!(rsa.cols(), 5);
        assert_eq!(rsa.center(), (2, 2));

        rsa.set(0, 0, 42);
        assert_eq!(rsa.get(0, 0), Some(&42));
        assert_eq!(rsa.get(5, 5), None);
    }

    #[test]
    fn test_from_vec() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        assert_eq!(rsa.get(0, 0), Some(&1));
        assert_eq!(rsa.get(1, 1), Some(&5)); // center
        assert_eq!(rsa.get(2, 2), Some(&9));
    }

    #[test]
    fn test_walk_spoke() {
        let data: Vec<i32> = (1..=25).collect();
        let rsa = RadialStrideArray::from_vec(5, 5, data);
        // Center is (2,2) = value 13
        // Walk right: (2,3)=14, (2,4)=15
        let spoke = rsa.walk_spoke(Direction::RIGHT, 1);
        assert_eq!(spoke, vec![&14, &15]);

        // Walk down: (3,2)=18, (4,2)=23
        let spoke = rsa.walk_spoke(Direction::DOWN, 1);
        assert_eq!(spoke, vec![&18, &23]);

        // Walk diagonal down-right: (3,3)=19, (4,4)=25
        let spoke = rsa.walk_spoke(Direction::DOWN_RIGHT, 1);
        assert_eq!(spoke, vec![&19, &25]);
    }

    #[test]
    fn test_walk_spoke_stride2() {
        let data: Vec<i32> = (1..=25).collect();
        let rsa = RadialStrideArray::from_vec(5, 5, data);
        // Center (2,2), stride=2 going right: (2, 2+2)=(2,4)=15
        let spoke = rsa.walk_spoke(Direction::RIGHT, 2);
        assert_eq!(spoke, vec![&15]);
    }

    #[test]
    fn test_set_spoke() {
        let mut rsa = RadialStrideArray::<i32>::new(5, 5);
        rsa.set_spoke(Direction::RIGHT, 1, &[10, 20]);
        assert_eq!(rsa.get(2, 3), Some(&10));
        assert_eq!(rsa.get(2, 4), Some(&20));
    }

    #[test]
    fn test_neighbors() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        let nbrs = rsa.neighbors(1, 1);
        // 8 neighbors of center in a 3x3 = all 8 surrounding cells
        assert_eq!(nbrs.len(), 8);
        let mut vals: Vec<i32> = nbrs.iter().map(|&&v| v).collect();
        vals.sort();
        assert_eq!(vals, vec![1, 2, 3, 4, 6, 7, 8, 9]);
    }

    #[test]
    fn test_all_spokes() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        let spokes = rsa.all_spokes(1);
        assert_eq!(spokes.len(), 8);
        // Each spoke should have exactly 1 element in a 3x3 from center
        for (_, spoke) in &spokes {
            assert_eq!(spoke.len(), 1);
        }
    }

    #[test]
    fn test_walk_from() {
        let data: Vec<i32> = (1..=25).collect();
        let rsa = RadialStrideArray::from_vec(5, 5, data);
        // Walk from (0,0) going right, 5 steps
        let walk = rsa.walk_from(0, 0, Direction::RIGHT, 1, 5);
        assert_eq!(walk, vec![&1, &2, &3, &4, &5]);
    }

    #[test]
    fn test_spiral() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        let spiral = rsa.spiral_from_center();
        // Should visit all 9 elements starting from center (5)
        assert_eq!(spiral.len(), 9);
        assert_eq!(*spiral[0], 5); // center
    }

    #[test]
    fn test_negative_direction() {
        let data: Vec<i32> = (1..=25).collect();
        let rsa = RadialStrideArray::from_vec(5, 5, data);
        // Walk up-left from center (2,2): (-1,-1) → (1,1)=7, (0,0)=1
        let spoke = rsa.walk_spoke(Direction::UP_LEFT, 1);
        assert_eq!(spoke, vec![&7, &1]);
    }

    #[test]
    fn test_custom_center() {
        let mut rsa = RadialStrideArray::<i32>::with_center(5, 5, 0, 0);
        assert_eq!(rsa.center(), (0, 0));
        // From (0,0), walk right should get all columns
        for c in 0..5 {
            rsa.set(0, c, (c + 1) as i32);
        }
        let spoke = rsa.walk_spoke(Direction::RIGHT, 1);
        assert_eq!(spoke, vec![&2, &3, &4, &5]);
    }

    #[test]
    fn test_memory_bytes() {
        let rsa = RadialStrideArray::<i32>::new(100, 100);
        let mem = rsa.memory_bytes();
        // Should be at least 100*100*4 bytes for the data
        assert!(mem >= 100 * 100 * 4);
    }

    // ===================== EDGE CASE TESTS =====================

    #[test]
    fn test_empty_grid_0x0() {
        let rsa = RadialStrideArray::<i32>::new(0, 0);
        assert_eq!(rsa.rows(), 0);
        assert_eq!(rsa.cols(), 0);
        assert_eq!(rsa.get(0, 0), None);
        assert!(rsa.walk_spoke(Direction::RIGHT, 1).is_empty());
        assert!(rsa.all_spokes(1).iter().all(|(_, s)| s.is_empty()));
        assert!(rsa.spiral_from_center().is_empty());
        assert_eq!(rsa.iter().count(), 0);
    }

    #[test]
    fn test_single_element_1x1() {
        let rsa = RadialStrideArray::from_vec(1, 1, vec![42]);
        assert_eq!(rsa.center(), (0, 0));
        assert_eq!(rsa.get(0, 0), Some(&42));
        // All spokes from center should be empty (no room to walk)
        assert!(rsa.walk_spoke(Direction::RIGHT, 1).is_empty());
        assert!(rsa.walk_spoke(Direction::DOWN, 1).is_empty());
        // Neighbors of only cell should be empty
        assert!(rsa.neighbors(0, 0).is_empty());
        // Spiral should return just the one element
        let spiral = rsa.spiral_from_center();
        assert_eq!(spiral.len(), 1);
        assert_eq!(*spiral[0], 42);
    }

    #[test]
    fn test_non_square_grid_3x7() {
        let data: Vec<i32> = (1..=21).collect();
        let rsa = RadialStrideArray::from_vec(3, 7, data);
        assert_eq!(rsa.center(), (1, 3)); // rows/2=1, cols/2=3
        // Walk right from center (1,3): (1,4)=12, (1,5)=13, (1,6)=14
        let spoke = rsa.walk_spoke(Direction::RIGHT, 1);
        assert_eq!(spoke, vec![&12, &13, &14]);
        // Walk left from center: (1,2)=10, (1,1)=9, (1,0)=8
        let spoke = rsa.walk_spoke(Direction::LEFT, 1);
        assert_eq!(spoke, vec![&10, &9, &8]);
    }

    #[test]
    fn test_non_square_grid_7x2() {
        let data: Vec<i32> = (1..=14).collect();
        let rsa = RadialStrideArray::from_vec(7, 2, data);
        assert_eq!(rsa.center(), (3, 1));
        // Walk down from center (3,1): (4,1)=10, (5,1)=12, (6,1)=14
        let spoke = rsa.walk_spoke(Direction::DOWN, 1);
        assert_eq!(spoke, vec![&10, &12, &14]);
    }

    #[test]
    fn test_center_at_corner_edge() {
        let rsa = RadialStrideArray::<i32>::with_center(5, 5, 4, 4);
        assert_eq!(rsa.data().len(), 25); // verify grid is properly allocated
        // From corner (4,4), only UP, LEFT, UP_LEFT have room
        let r = rsa.walk_spoke(Direction::RIGHT, 1);
        assert!(r.is_empty());
        let d = rsa.walk_spoke(Direction::DOWN, 1);
        assert!(d.is_empty());
        let up = rsa.walk_spoke(Direction::UP, 1);
        assert_eq!(up.len(), 4); // (3,4), (2,4), (1,4), (0,4)
    }

    #[test]
    fn test_stride_zero_treated_as_one() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        // stride=0 should be treated as stride=1
        let spoke = rsa.walk_spoke(Direction::RIGHT, 0);
        assert_eq!(spoke, vec![&6]); // center(1,1) → (1,2)=6
    }

    #[test]
    fn test_large_stride() {
        let data: Vec<i32> = (1..=100).collect();
        let rsa = RadialStrideArray::from_vec(10, 10, data);
        // stride=100, center (5,5): step=100 → way out of bounds
        let spoke = rsa.walk_spoke(Direction::RIGHT, 100);
        assert!(spoke.is_empty());
    }

    #[test]
    fn test_walk_from_edge_going_outward() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        // Walk from (0,0) going UP — immediately out of bounds
        let walk = rsa.walk_from(0, 0, Direction::UP, 1, 5);
        // k=0 gives (0,0) which is valid, k=1 gives (-1,0) which is out
        assert_eq!(walk, vec![&1]);
    }

    #[test]
    fn test_walk_from_max_steps_zero() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        let walk = rsa.walk_from(0, 0, Direction::RIGHT, 1, 0);
        assert!(walk.is_empty());
    }

    #[test]
    fn test_spiral_non_square_4x2() {
        let data: Vec<i32> = (1..=8).collect();
        let rsa = RadialStrideArray::from_vec(4, 2, data);
        let spiral = rsa.spiral_from_center();
        // Should visit all 8 elements, starting from center (2,1)
        assert_eq!(spiral.len(), 8);
        assert_eq!(*spiral[0], 6); // (2,1) = row2 * 2 + 1 + 1 = 6
    }

    #[test]
    fn test_spiral_1x5_single_row() {
        let data: Vec<i32> = (1..=5).collect();
        let rsa = RadialStrideArray::from_vec(1, 5, data);
        let spiral = rsa.spiral_from_center();
        assert_eq!(spiral.len(), 5);
        assert_eq!(*spiral[0], 3); // center at (0,2)
    }

    #[test]
    fn test_spiral_5x1_single_col() {
        let data: Vec<i32> = (1..=5).collect();
        let rsa = RadialStrideArray::from_vec(5, 1, data);
        let spiral = rsa.spiral_from_center();
        assert_eq!(spiral.len(), 5);
        assert_eq!(*spiral[0], 3); // center at (2,0)
    }

    #[test]
    fn test_n_spokes_no_duplicates() {
        let dirs = Direction::n_spokes(4);
        let mut seen = std::collections::HashSet::new();
        for d in &dirs {
            assert!(seen.insert((d.dr, d.dc)), "Duplicate direction: {:?}", d);
        }
    }

    #[test]
    fn test_n_spokes_large() {
        let dirs = Direction::n_spokes(100);
        // With integer rounding, we can only get max ~8 unique directions
        assert!(dirs.len() <= 100);
        assert!(dirs.len() >= 1);
        // All should be non-zero
        for d in &dirs {
            assert!(d.dr != 0 || d.dc != 0);
        }
    }

    #[test]
    fn test_neighbors_corner() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        // Corner (0,0) should have 3 neighbors
        let nbrs = rsa.neighbors(0, 0);
        assert_eq!(nbrs.len(), 3);
        let mut vals: Vec<i32> = nbrs.iter().map(|&&v| v).collect();
        vals.sort();
        assert_eq!(vals, vec![2, 4, 5]);
    }

    #[test]
    fn test_neighbors_edge() {
        let data: Vec<i32> = (1..=9).collect();
        let rsa = RadialStrideArray::from_vec(3, 3, data);
        // Edge (0,1) should have 5 neighbors
        let nbrs = rsa.neighbors(0, 1);
        assert_eq!(nbrs.len(), 5);
    }

    #[test]
    fn test_set_spoke_beyond_bounds() {
        let mut rsa = RadialStrideArray::<i32>::new(3, 3);
        // Try to set 10 values going right from center — only 1 fits
        rsa.set_spoke(Direction::RIGHT, 1, &[10, 20, 30, 40, 50]);
        assert_eq!(rsa.get(1, 2), Some(&10)); // (1,2) = one step right
        // (1,3) is out of bounds — should not have been set
    }

    #[test]
    #[should_panic(expected = "with_center requires non-empty grid")]
    fn test_with_center_on_empty_grid() {
        let _ = RadialStrideArray::<i32>::with_center(0, 0, 0, 0);
    }

    #[test]
    #[should_panic(expected = "Center out of bounds")]
    fn test_with_center_out_of_bounds() {
        let _ = RadialStrideArray::<i32>::with_center(3, 3, 5, 5);
    }

    #[test]
    #[should_panic(expected = "Center out of bounds")]
    fn test_set_center_out_of_bounds() {
        let mut rsa = RadialStrideArray::<i32>::new(3, 3);
        rsa.set_center(10, 10);
    }

    #[test]
    fn test_set_returns_false_on_oob() {
        let mut rsa = RadialStrideArray::<i32>::new(3, 3);
        assert!(!rsa.set(100, 100, 42));
        assert!(rsa.set(0, 0, 42));
    }
}
