//! # Heterogeneous Radial Stride Array
//!
//! Demonstrates RSA's unique ability (via Rust enums) to store MULTIPLE TYPES
//! in the same contiguous flat array — something standard C/C++ arrays cannot do.

use crate::radial_stride_array::{Direction, RadialStrideArray};
use std::fmt;

/// A cell that can hold different types — all stored in the same contiguous array.
/// In C/C++, you'd need void pointers, unions, or separate arrays for this.
/// Rust enums keep them in a single flat allocation with type safety.
#[derive(Debug, Clone)]
pub enum Cell {
    Empty,
    Int(i32),
    Float(f64),
    Text(String),
    Bool(bool),
    /// A pair of coordinates — useful for storing pointers/references within the grid
    Coord(usize, usize),
}

impl Default for Cell {
    fn default() -> Self {
        Cell::Empty
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Cell::Empty => write!(f, "  _"),
            Cell::Int(v) => write!(f, "{:>3}", v),
            Cell::Float(v) => write!(f, "{:.1}", v),
            Cell::Text(v) => write!(f, "{:>3}", &v[..v.len().min(3)]),
            Cell::Bool(v) => write!(f, "{:>3}", if *v { " T" } else { " F" }),
            Cell::Coord(r, c) => write!(f, "({},{})", r, c),
        }
    }
}

impl Cell {
    pub fn is_empty(&self) -> bool {
        matches!(self, Cell::Empty)
    }

    pub fn as_int(&self) -> Option<i32> {
        if let Cell::Int(v) = self { Some(*v) } else { None }
    }

    pub fn as_float(&self) -> Option<f64> {
        if let Cell::Float(v) = self { Some(*v) } else { None }
    }

    pub fn as_text(&self) -> Option<&str> {
        if let Cell::Text(v) = self { Some(v) } else { None }
    }

    pub fn as_bool(&self) -> Option<bool> {
        if let Cell::Bool(v) = self { Some(*v) } else { None }
    }

    /// Get a numeric value regardless of stored type (for arithmetic operations).
    pub fn to_numeric(&self) -> Option<f64> {
        match self {
            Cell::Int(v) => Some(*v as f64),
            Cell::Float(v) => Some(*v),
            Cell::Bool(v) => Some(if *v { 1.0 } else { 0.0 }),
            _ => None,
        }
    }

    /// Type name for display.
    pub fn type_name(&self) -> &'static str {
        match self {
            Cell::Empty => "Empty",
            Cell::Int(_) => "Int",
            Cell::Float(_) => "Float",
            Cell::Text(_) => "Text",
            Cell::Bool(_) => "Bool",
            Cell::Coord(_, _) => "Coord",
        }
    }
}

/// Type alias for a heterogeneous RSA.
pub type HeteroRSA = RadialStrideArray<Cell>;

/// Create a demo heterogeneous RSA with mixed types.
pub fn create_mixed_demo(rows: usize, cols: usize) -> HeteroRSA {
    let mut rsa = RadialStrideArray::<Cell>::new(rows, cols);

    // Fill with mixed types in a pattern
    for r in 0..rows {
        for c in 0..cols {
            let val = match (r + c) % 5 {
                0 => Cell::Int((r * cols + c) as i32),
                1 => Cell::Float((r as f64 + c as f64) * 1.5),
                2 => Cell::Text(format!("{}x{}", r, c)),
                3 => Cell::Bool((r + c) % 2 == 0),
                _ => Cell::Empty,
            };
            rsa.set(r, c, val);
        }
    }
    rsa
}

/// Sum all numeric values along a spoke — works across Int, Float, and Bool types.
pub fn sum_spoke_numeric(rsa: &HeteroRSA, dir: Direction, stride: usize) -> f64 {
    rsa.walk_spoke(dir, stride)
        .iter()
        .filter_map(|cell| cell.to_numeric())
        .sum()
}

/// Count types along a spoke.
pub fn count_types_on_spoke(rsa: &HeteroRSA, dir: Direction, stride: usize) -> std::collections::HashMap<&'static str, usize> {
    let mut counts = std::collections::HashMap::new();
    for cell in rsa.walk_spoke(dir, stride) {
        *counts.entry(cell.type_name()).or_insert(0) += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mixed_types_in_one_array() {
        let mut rsa = RadialStrideArray::<Cell>::new(3, 3);
        rsa.set(0, 0, Cell::Int(42));
        rsa.set(0, 1, Cell::Float(3.14));
        rsa.set(0, 2, Cell::Text("hi".into()));
        rsa.set(1, 0, Cell::Bool(true));
        rsa.set(1, 1, Cell::Empty);
        rsa.set(1, 2, Cell::Coord(5, 10));

        // All different types coexist in the same contiguous array
        assert_eq!(rsa.get(0, 0).unwrap().as_int(), Some(42));
        assert_eq!(rsa.get(0, 1).unwrap().as_float(), Some(3.14));
        assert_eq!(rsa.get(0, 2).unwrap().as_text(), Some("hi"));
        assert_eq!(rsa.get(1, 0).unwrap().as_bool(), Some(true));
        assert!(rsa.get(1, 1).unwrap().is_empty());
    }

    #[test]
    fn test_numeric_operations_across_types() {
        let mut rsa = RadialStrideArray::<Cell>::new(5, 5);
        // Set values along right spoke from center: Int, Float, Int
        rsa.set(2, 3, Cell::Int(10));
        rsa.set(2, 4, Cell::Float(2.5));

        let sum = sum_spoke_numeric(&rsa, Direction::RIGHT, 1);
        assert!((sum - 12.5).abs() < f64::EPSILON);
    }

    #[test]
    fn test_mixed_demo_creation() {
        let rsa = create_mixed_demo(5, 5);
        // Verify different types are present
        let cell_00 = rsa.get(0, 0).unwrap();
        assert!(matches!(cell_00, Cell::Int(_)));

        let cell_01 = rsa.get(0, 1).unwrap();
        assert!(matches!(cell_01, Cell::Float(_)));

        let cell_02 = rsa.get(0, 2).unwrap();
        assert!(matches!(cell_02, Cell::Text(_)));
    }

    #[test]
    fn test_cell_size() {
        // Show that Cell enum has a fixed size regardless of variant
        let size = std::mem::size_of::<Cell>();
        println!("Cell enum size: {} bytes", size);
        // All variants occupy the same amount of space in the array
        // This is how Rust keeps it contiguous
        assert!(size > 0);
    }

    #[test]
    fn test_spoke_traversal_mixed_types() {
        let rsa = create_mixed_demo(7, 7);
        let spokes = rsa.all_spokes(1);
        for (dir, spoke) in &spokes {
            let types: Vec<&str> = spoke.iter().map(|c| c.type_name()).collect();
            println!("Direction {}: types = {:?}", dir, types);
        }
        // All 8 directions should be traversable
        assert_eq!(spokes.len(), 8);
    }
}
