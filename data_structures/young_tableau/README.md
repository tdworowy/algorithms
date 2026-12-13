# Young tableau

An `m × n` matrix in which each row and column is sorted from top-left to bottom-right. The smallest remaining value is at the top-left. Insertion starts at the bottom-right and moves a key upward/leftward; `extract_min` replaces the top-left value with the empty sentinel and moves the next smallest value downward/rightward.

The implementation provides construction from an integer slice, insertion, minimum extraction, and sorting by repeatedly extracting the minimum. Insert and extract each take `O(rows + columns)` time; sorting `N` stored values takes `O(N(rows + columns))`. `i32::MAX` marks an empty cell, so it is reserved as a sentinel and cannot be represented as an ordinary stored value. The executable builds and prints a sample tableau and its sorted output.

## Run

```sh
cargo run
```
