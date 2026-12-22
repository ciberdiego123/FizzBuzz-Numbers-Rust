# FizzBuzz Numbers in Rust

![Rust 2024](https://img.shields.io/badge/Rust-2024%20edition-orange)

A small Rust application that prints the FizzBuzz numbers from 1 to 100, with a twist: a number also counts if it **contains** the digit, not only if it is a multiple.

It is a Rust version of [FizzBuzz-Numbers](https://github.com/ciberdiego123/FizzBuzz-Numbers), written in Java, and prints exactly the same output.

## Rules

| Condition | Output | Examples |
|---|---|---|
| Multiple of 3, or contains a 3 | `Fizz` | 9, 31 |
| Multiple of 5, or contains a 5 | `Buzz` | 10, 52 |
| Both | `FizzBuzz` | 15, 51 |
| Neither | the number itself | 7, 22 |

The results are printed on one line with no separators. For 1 to 15:

```text
12Fizz4BuzzFizz78FizzBuzz11FizzFizz14FizzBuzz
```

## Getting started

You need a recent stable [Rust](https://rustup.rs) toolchain (1.87 or later).

```shell
cargo run   # build and run
cargo test  # test
```

## Structure

| File | Responsibility |
|---|---|
| [`converter.rs`](src/converter.rs) | Applies the rules to one number |
| [`sequence.rs`](src/sequence.rs) | Builds the text for a range of numbers |
| [`main.rs`](src/main.rs) | Entry point: prints 1 to 100 |

Each module contains its own tests, and the expected values for 1 to 100 are in [`resources/fizzbuzz100.txt`](resources/fizzbuzz100.txt).
