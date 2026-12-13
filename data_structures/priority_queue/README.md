# Max-priority queue

An array-backed max binary heap stored in a `Vec<T>`. The active heap occupies a prefix of the vector, and parent/child positions are computed from array indices. The implementation provides construction from a vector, maximum lookup, maximum extraction, insertion, and key increase.

| Operation | Complexity |
| --- | --- |
| `maximum` | `O(1)` |
| `insert`, `extract_max`, `increase_key` | `O(log n)` |
| `from_vec` heap construction | `O(n)` |

Implementation note: `extract_max` retains the removed item in the inactive vector suffix. As currently written, `len()` and `is_empty()` inspect the backing vector rather than the active heap size, so after extraction they do not report the number of queued elements. The executable itself is a small placeholder; the queue implementation is in `src/main.rs`.

## Run

```sh
cargo run
```
