# Binary search tree

A generic set implemented with boxed nodes and ordinary binary-search-tree ordering. It supports insertion, membership checks, removal, minimum/maximum removal, and ascending in-order iteration. Duplicate inserts return `false` and leave the set unchanged.

Operations take `O(h)`, where `h` is the tree height. Since this tree does not rebalance, sorted or otherwise unfavorable insertions can make `h = O(n)`, so operations can take `O(n)` in the worst case. Iteration uses an explicit stack; destruction is also iterative to avoid deep recursive drops on a skewed tree.

The data structure is exported from the library crate as `BinarySearchTree<T>`. The executable is a small placeholder.

## Run

```sh
cargo run
```

Use `cargo test` to run the library's unit tests.
