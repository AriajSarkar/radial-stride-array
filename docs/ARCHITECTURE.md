# Architecture — Radial Stride Array

## Memory Layout

RSA stores all elements in a **single contiguous `Vec<T>`** in row-major order — identical to how C stores 2D arrays:

```
Logical Grid (4 rows x 5 cols):

         col 0   col 1   col 2   col 3   col 4
       +-------+-------+-------+-------+-------+
row 0  |   0   |   1   |   2   |   3   |   4   |
       +-------+-------+-------+-------+-------+
row 1  |   5   |   6   |   7   |   8   |   9   |
       +-------+-------+-------+-------+-------+
row 2  |  10   |  11   | [12]* |  13   |  14   |
       +-------+-------+-------+-------+-------+
row 3  |  15   |  16   |  17   |  18   |  19   |
       +-------+-------+-------+-------+-------+

       * = center at (2, 2)
       [12] = index = 2 x 5 + 2 = 12
```

The same data in memory as a flat `Vec<T>` (one contiguous block):

```
+---+---+---+---+---+---+---+---+---+---+
| 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | ...
+---+---+---+---+---+---+---+---+---+---+
|     row 0         |     row 1         |

... +----+----+----+----+----+----+----+----+----+----+
    | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 |
    +----+----+----+----+----+----+----+----+----+----+
    |      row 2         |      row 3         |

Each row is stored back-to-back. No gaps, no pointers.

Formula:  index(r, c) = r x cols + c
Example:  index(2, 3) = 2 x 5 + 3 = 13
```

This gives:
- **O(1) random access** — one multiply, one add
- **Perfect cache locality** for row-major scans
- **Zero pointer indirection** — unlike `Vec<Vec<T>>`
- **Allocator-friendly** — single allocation, no fragmentation

## Direction System

Directions are encoded as `(dr, dc)` vectors — row delta and column delta:

```
Direction      (dr, dc)    Memory stride
---------------------------------------------------
RIGHT          (0, +1)     +1               <-- cache-optimal (sequential)
LEFT           (0, -1)     -1
DOWN           (+1, 0)     +cols             <-- column stride
UP             (-1, 0)     -cols
DOWN_RIGHT     (+1, +1)    +cols + 1         <-- diagonal stride
DOWN_LEFT      (+1, -1)    +cols - 1
UP_RIGHT       (-1, +1)    -cols + 1
UP_LEFT        (-1, -1)    -cols - 1
```

The `n_spokes(n)` function generates arbitrary directions using angular subdivision:
```
angle_k = k × (2π / n)
dr = round(sin(angle_k))
dc = round(cos(angle_k))
```

Duplicate directions (from rounding) are deduplicated via HashSet.

## Spoke Traversal

`walk_spoke(dir, stride)` walks from the center outward:

```
Center = (2, 2), Direction = DOWN_RIGHT, Stride = 1

Step 0: (2,2) → skipped (center itself)
Step 1: (2 + 1×1, 2 + 1×1) = (3, 3) → index 18
Step 2: (2 + 2×1, 2 + 2×1) = (4, 4) → out of bounds, stop

Result: [grid[18]]
```

With stride = 2:
```
Step 1: (2 + 1×2, 2 + 1×2) = (4, 4) → out of bounds immediately
Result: []
```

All arithmetic uses `i64` internally to prevent overflow on large grids.

## Spiral Algorithm

`spiral_from_center()` visits all cells in outward-expanding spiral order:

```
Visit order for 5×5 grid with center (2,2):

        13  12  11  10  25
        14   3   2   9  24
        15   4   *   1   8
        16   5   6   7  23
        17  18  19  20  21

    * = center (visited first)
    Numbers show visit order
```

**Algorithm**: Standard spiral expansion (right → down → left → up, increasing radius) with a BFS fallback for degenerate grid shapes (1×N, N×1). When the spiral gets stuck at an edge with no adjacent unvisited cells, it scans for the nearest unvisited cell by Manhattan distance and jumps to it.

- **Normal grids**: O(N) time, O(N) space (visited bitmap)
- **Pathological shapes**: O(N × D) worst case (BFS fallback triggers)

## Heterogeneous Storage

Rust's `enum` is a tagged union with compiler-enforced exhaustive matching:

```rust
enum Cell {
    Empty,              // 0 bytes data + 1 byte tag
    Int(i32),           // 4 bytes data + 1 byte tag
    Float(f64),         // 8 bytes data + 1 byte tag
    Text(String),       // 24 bytes data + 1 byte tag
    Bool(bool),         // 1 byte data + 1 byte tag
    Coord(usize, usize) // 16 bytes data + 1 byte tag
}
// Actual size: 24 bytes per Cell (padded to largest variant + alignment)
```

A `Vec<Cell>` is still a flat contiguous array — every element is exactly 24 bytes, maintaining cache-friendly access patterns. The trade-off: a `Cell::Bool(true)` uses 24 bytes instead of 1 byte.

### Why this is impossible in C/C++

```c
// C: Cannot have mixed types in an array
int arr[100]; // All int — no mixing

// Workaround: manual tagged union (error-prone, no compiler safety)
struct Cell {
    enum { INT, FLOAT, STRING } tag;
    union { int i; float f; char* s; } data;
};
```

Rust's `match` forces you to handle every variant — the compiler prevents accessing the wrong type.

## Safety Guarantees

All traversal methods use `i64` arithmetic internally to prevent:
- **Signed/unsigned overflow**: `usize` → `i64` before arithmetic, checked before casting back
- **Out-of-bounds access**: Every step checks `r >= 0 && c >= 0 && r < rows && c < cols`
- **Multiplication overflow**: `checked_mul()` in stride calculations
- **Constructor overflow**: `rows.checked_mul(cols)` prevents `Vec` allocation panic

## Test Coverage

65 tests covering:
- 0×0, 1×1, non-square, single-row, single-col grids
- Center at corners and edges
- Stride = 0 (coerced to 1), stride > grid dimension
- Empty word search, single char, word longer than grid
- Game of Life still life, blinker, 1×1, 0×0
- Sobel on grids < 3×3 (graceful fallback)
- N-Queens safety across both RSA and FlatGrid
- Spiral completeness on all grid shapes
