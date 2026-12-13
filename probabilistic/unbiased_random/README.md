# Unbiased random bits

This package demonstrates the von Neumann extractor for turning biased coin flips into fair bits. It generates pairs of independent flips and rejects matching pairs; one outcome from `01` and the opposite outcome from `10` ensures the accepted bit is fair, regardless of the shared bias (provided it is strictly between zero and one).

`unbiased_random` uses a fixed flip bias of `0.7`. `extract_unbiased(p)` accepts a bias parameter, and `unbiased_random_different_bias` combines fair outputs generated from biases `0.2` and `0.8`. Statistical tests sample each method over many trials; the executable prints one extracted bit.

## Run

```sh
cargo run
```

Run the statistical checks with `cargo test`.
