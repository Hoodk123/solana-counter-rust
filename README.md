# Solana counter in Rust

A small, beginner-friendly program for the Solana blockchain. It stores a number
that anyone can read but **only its owner can change**, and it comes with a web
page that lets you watch the Rust code work.

![The visual demo: the count is 2, and Rust has just rejected a change from Bob, who is not the owner](docs/visual.png)

## Try it

You need [Rust](https://rustup.rs). You don't need a wallet, any money, or the
Solana tools.

```sh
git clone https://github.com/Hoodk123/solana-counter-rust.git
cd solana-counter-rust
cargo run --example visual
```

Open <http://localhost:8080>, then:

1. Create the counter as Alice and add 1 a few times.
2. Switch to Bob and try to add 1. Rust rejects it, because Alice is the owner.
3. Watch the coloured boxes. They are the exact bytes Solana would store.

The page is a local simulation. Its buttons call the same Rust function that
Solana calls, but the data stays in your computer's memory.

## How it works

```mermaid
flowchart LR
    A[User sends one byte] --> B{Known instruction?}
    B -- no --> X[Rejected, nothing changes]
    B -- yes --> C{Signed by the owner?}
    C -- no --> X
    C -- yes --> D{Does the new number fit?}
    D -- no --> X
    D -- yes --> E[New count is saved]
```

| Bytes sent | What it does |
| --- | --- |
| none | Logs a greeting |
| `0` | Creates a counter at zero |
| `1` | Adds one |
| `2` | Takes away one |

## Why Rust matters here

Blockchain programs often guard things of value, and anyone can send them any
input. A small bug can be expensive. Rust helps in ways you can see in this code:

| Rust feature | What it does in this project | Where |
| --- | --- | --- |
| **Enums and `match`** | If I add an instruction and forget to handle it, the code does not compile. | [`src/lib.rs`](src/lib.rs) |
| **`Result` and `?`** | Errors are values that can't be quietly ignored. A failed check stops the program. | [`src/lib.rs`](src/lib.rs) |
| **`Option` and checked maths** | `checked_sub` returns `None` below zero, so the count never wraps round to a huge number. | [`src/lib.rs`](src/lib.rs) |
| **Ownership and borrowing** | Memory is managed safely without a garbage collector. | [`src/state.rs`](src/state.rs) |
| **Small, fast output** | The same code compiles to a compact file that Solana can run. | `cargo build-sbf` |

Rust does not do everything. It can't know that only the owner should change
the counter. I had to write that check, and the tests prove it works.

## Find your way around

| File | What is in it |
| --- | --- |
| [`src/instruction.rs`](src/instruction.rs) | What users can ask for (**start here**) |
| [`src/state.rs`](src/state.rs) | What the program remembers |
| [`src/lib.rs`](src/lib.rs) | The rules and safety checks |
| [`tests/counter.rs`](tests/counter.rs) | Fast tests of each rule |
| [`onchain-test/`](onchain-test) | Test of the compiled program in a Solana virtual machine |
| [`examples/visual.rs`](examples/visual.rs) | The web page's server, using only Rust's standard library |

## Run the tests

```sh
cargo test
```

To also test the compiled program with real transactions and signatures, install
the [Solana tools](https://solana.com/docs/intro/installation), then run the
commands below. The first run takes a few minutes to compile.

```sh
cargo build-sbf
cd onchain-test
cargo test
```

## Live on devnet

The program is deployed on devnet, Solana's free test network:

- [Program `4vBFaEiaXoyaQjBhhRNvPkFCvPwR5vPPCDfeSVRkmDDJ`](https://explorer.solana.com/address/4vBFaEiaXoyaQjBhhRNvPkFCvPwR5vPPCDfeSVRkmDDJ?cluster=devnet)
- [Transaction that created a counter](https://explorer.solana.com/tx/4EGQzx5Rw2YitPVmT1WaJtnMN6ewTcqP1So5YBr1XFsypDQdwmmHGWeJxoXdoMMnNcJUZQU95gx77Ccn3aeqxCoT?cluster=devnet)
- [Transaction that added one](https://explorer.solana.com/tx/4BjHF9m8qYRabEUsJANCBPXwhzpC6bzfQbBWaXoqaaAP9tzKNWa7zEkuq9DS5B5mQmShwA7oeDWJM7qkXnvtizJq?cluster=devnet)

Devnet can be reset from time to time, so these links may stop working.

## Status

This is a learning project. It has not been security audited, and it has not
been deployed to mainnet, where real money is used.
