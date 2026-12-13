# Basic algorithm analysis

This program estimates the largest input size that fits into time budgets from one second through one century, assuming one operation per microsecond. It compares these growth rates:

- `log₂(n)`, `√n`, `n`, and `n log₂(n)`
- `n²`, `n³`, `2ⁿ`, and `n!`

The `n log₂(n)` bound is found by binary search; the factorial bound is computed iteratively. Other bounds use integer square roots or floating-point logarithm and cube-root estimates. Results are illustrative estimates, especially for the floating-point and rapidly growing functions.

## Run

```sh
cargo run
```
