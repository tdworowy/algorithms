# Sorting visualizer

A terminal application that animates sorting algorithms over a randomly generated array of 60 unsigned integers. Use **Up/Down** to choose an algorithm, **Enter** to start, **r** to return to the menu, and **q** or **Esc** to quit. The Ratatui interface displays the array and counts comparisons, swaps, and writes; counting and bucket sorts also emit events for their intermediate structures.

## Algorithms

| Algorithm | Main idea | Typical time | Extra space |
| --- | --- | --- | --- |
| Bubble sort | Repeated adjacent swaps; exits early if a pass makes no swaps | `O(n²)`; best `O(n)` | `O(1)` |
| Insertion sort | Inserts each item into the sorted prefix | `O(n²)`; best `O(n)` | `O(1)` |
| Selection sort | Selects the minimum for each next output position | `O(n²)` | `O(1)` |
| Quicksort | Partitions around the last element, then recurses | Average `O(n log n)`, worst `O(n²)` | Recursion stack |
| Heapsort | Builds a max heap, then repeatedly moves its maximum to the end | `O(n log n)` | `O(1)` |
| Merge sort | Recursively sorts halves and merges them through a buffer | `O(n log n)` | `O(n)` |
| Counting sort | Counts integer keys, prefix-sums counts, and places items stably | `O(n + k)` | `O(n + k)` |
| Radix sort | Applies stable base-10 counting sort to each digit | `O(d(n + 10))` | `O(n + 10)` |
| Bucket sort | Distributes nonnegative integer keys into buckets and insertion-sorts each | Average `O(n)` for a suitable distribution; worst `O(n²)` | `O(n)` buckets |

Here `k` is one greater than the maximum key and `d` is the number of decimal digits. Counting sort and bucket sort expect values convertible to nonnegative `usize`; radix sort expects unsigned values convertible to `u64`.

The code also includes an insertion/merge threshold helper and an insertion sort used inside buckets. The visualizer's menu uses the nine algorithms listed above.

## Design and run

Sorting implementations report comparisons, swaps, writes, and counting/bucket operations through a `SortObserver`. The terminal observer records these as events, and the renderer replays them one step at a time.

```sh
cargo run
```
