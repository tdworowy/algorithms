# Red-black tree

A generic set implemented as a binary search tree whose nodes store a red/black color. Insertions repair color and shape with recoloring and rotations; removals repair black-height deficits. These invariants keep the tree height logarithmic, so search, insertion, and removal take `O(log n)` time.

The API includes insertion, membership checks, removal, minimum/maximum removal, length/emptiness checks, and ascending in-order iteration. Duplicate inserts return `false`. Nodes are boxed, and the iterator uses an explicit stack. The library exports `BinarySearchTree<T>`; the executable is a small placeholder.

## Run

```sh
cargo run
```

Use `cargo test` to run the library's unit tests.
