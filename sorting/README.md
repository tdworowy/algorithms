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

## How the algorithms work

- **Bubble sort** scans adjacent pairs from right to left, swapping an inverted pair. Each pass moves the smallest unsorted value to the front. It stops early when a pass makes no swaps.
- **Insertion sort** grows a sorted prefix. It holds the next key aside, shifts larger prefix values one place right, and writes the key into the gap.
- **Selection sort** scans the unsorted suffix for its minimum, then swaps that value into the next final position. It does the same number of comparisons regardless of input order.
- **Quicksort** uses the last element as a Lomuto partition pivot. Values less than or equal to the pivot go to its left; the two resulting ranges are sorted recursively.
- **Heapsort** builds a max heap in the input slice. It swaps the maximum at the root into the final unsorted position, shrinks the heap, and restores the heap property.
- **Merge sort** splits the range in half until each part has at most one value. It merges sorted halves through a reusable temporary buffer, choosing the left value first on ties to preserve stability.
- **Counting sort** builds a frequency array indexed by key, changes frequencies into cumulative end positions, then places values into a separate output vector from right to left. The reverse placement keeps equal keys in their original order. Its memory use depends on the largest key, so it suits compact nonnegative integer ranges.
- **Radix sort** processes decimal digits from least significant to most significant. Each pass uses a stable counting sort, preserving the order established by earlier digit passes.
- **Bucket sort** maps the input range across `n` buckets, puts each value into its bucket, insertion-sorts each bucket, and writes the buckets back in order. Evenly spread values keep the buckets small; a crowded bucket can make the insertion-sort work quadratic.

The source also contains an insertion/merge threshold dispatcher: it runs insertion sort for a whole slice shorter than the supplied threshold and merge sort otherwise. It is not listed in the menu. Bucket sort uses a separate insertion-sort routine to order individual buckets.

## Visualization

Each sorting function reports operations through `SortObserver`. The visualizer's observer records comparisons, swaps, overwrites, counting-sort phases, and bucket operations as `SortEvent` values. The sort runs first and creates the event log; the animation then replays one event per frame.

For comparison-based sorts, the terminal shows the current array as a bar chart and updates comparison, swap, and write totals. For counting sort and each radix digit pass, it shows the input, count array, and output, with the current phase in the title; radix sort also displays the digit exponent. Bucket assignment, bucket comparison, and bucket write events are recorded. The current renderer shows the array as buckets are copied back, but does not draw the individual buckets in a separate panel.

The event log uses memory proportional to the number of recorded operations. Quadratic sorts can therefore produce long animations and large logs for large inputs. The visualizer currently uses 60 random values in the range `1..20`.

## Run

Use the arrow keys to select an algorithm, **Enter** to start, **r** to return to the menu, and **q** or **Esc** to quit.

```sh
cargo run
```
