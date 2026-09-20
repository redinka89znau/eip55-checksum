# eip55-checksum

EIP-55 checksum casing for Ethereum hex addresses. The CLI accepts a single address, a file of addresses, or lines on standard input.

## Quick start

```
cargo run -- 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

Batch input from a file:

```
cargo run -- --file addresses.txt
```

Where addresses.txt contains one address per line:

```
0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
0xdbf03b407c01e7cd3cbea99509d93f8dddc8c6fb
```

## Input modes

- `checksum ADDRESS` checks each argument.
- `checksum --file PATH` reads addresses from a file.
- `checksum` with no arguments reads standard input.

Addresses may include a `0x` or `0X` prefix. The prefix is optional and is always written as `0x` in the output. Empty input lines are ignored.

## How it works

1. Validate that the address contains exactly 40 hexadecimal characters.
2. Normalize the address to lowercase ASCII.
3. Hash the lowercase ASCII bytes with Keccak-256.
4. Uppercase each hexadecimal letter whose corresponding hash nibble is 8 or greater.

Decimal digits are copied unchanged. The output is always a 42-character string beginning with `0x`.

## Output and exit codes

Valid addresses are printed one per line. Invalid input is reported on standard error and does not stop later addresses from being processed.

- `0` all inputs were valid.
- `1` one or more inputs were invalid or could not be read.
- `2` command-line usage was invalid.

## Project layout

- `src/keccak.rs` contains the Keccak-256 permutation and sponge.
- `src/eip55.rs` validates addresses and applies checksum casing.
- `src/main.rs` handles arguments, files, and standard input.
- `tests/vectors.rs` covers published EIP-55 examples and invalid input.

## Development and tests

```
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

The crate uses only the Rust standard library and has no build script. The `[dependencies]` table is intentionally empty.

## Limits

The tool checksum-cases addresses; it does not verify that an address exists on a chain. It also does not perform ENS resolution or any network access.

## License

MIT. See `LICENSE`.
