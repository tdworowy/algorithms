# Randomized selection

This package implements randomized quickselect. Each partition chooses a uniformly random pivot, places it in its final sorted position, then recurses into only the partition containing the requested item. Its expected running time is `O(n)`; its worst case is `O(n²)`. It rearranges the input slice in place, using recursion-stack space.

The requested rank is **one-based** (`1` means the minimum). The sample executable prints the active slice at each recursive step and demonstrates the third-smallest value, minimum, maximum, and median.

## Run

```sh
cargo run
```
