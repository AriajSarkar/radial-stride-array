//! # Radial Stride Array (RSA)
//!
//! A data structure concept inspired by the Ashoka Chakra wheel — a flat 2D array
//! with a center point, where traversal can happen in any angular direction using
//! a (dr, dc) direction vector and stride-based access.
//!
//! ## Core Formula
//! From center (r0, c0), element at step k along direction (dr, dc):
//! ```text
//! row = r0 + k * dr
//! col = c0 + k * dc
//! Address = base + (row * total_cols + col) * element_size
//! ```

pub mod radial_stride_array;
pub mod heterogeneous;
pub mod comparison;
pub mod algorithms;
