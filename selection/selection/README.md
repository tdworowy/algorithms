# Deterministic selection

This package implements the median-of-medians (BFPRT) selection algorithm. It sorts groups of five, recursively selects a pivot from their medians, partitions the slice around that pivot, and continues only in the side containing the requested order statistic. This gives worst-case linear time, `O(n)`, with in-place partitioning and recursion-stack space.

The requested rank is **one-based**: rank `1` is the smallest element and rank `n` is the largest. The executable demonstrates the third-smallest value, minimum, maximum, and median on a sample vector. The selection function is currently private to the binary.

## Run

```sh
cargo run
```
