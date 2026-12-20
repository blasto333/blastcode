# Check one cart calculation with Rattle

Put a $5 mug in your cart. You owe $5. Take it out. You owe $0. Can we check those two rules for every price and catch a compiler that turns multiplication into addition?

Open [Verify Blasto cart rules with Rattle](https://github.com/blasto333/blasto/actions/workflows/rattle.yml) to see the latest result. The owner can select **Run workflow** on `main`. No API key or AI model is involved.

## What a green check means

The [check](check.py) asks Blasto to type-check [the cart](../../examples/empty-cart.blasto) and emit Rust from the same source bytes. It reads the calculation from each language separately. The example must have one pure helper with two unsigned 32-bit inputs and the same result type. Its whole body must multiply those two inputs in order. A change to the types, a new statement or an unfamiliar expression stops the check.

The script generates a pair of calculations using ordinary whole numbers, then adds a limit check to the Rust calculation in the model. It checks the complete generated proof file against the reviewed [Cart.antt](Cart.antt). Only fixed symbols enter the proof. Parameter names stay local to each language.

| Check | What it covers |
| --- | --- |
| `same_product` | Both extracted expressions have the same mathematical result for every nonnegative price and quantity. |
| `empty_cart` and `one_item` | Zero items cost zero. One item costs its price. |
| `empty_fits` and `one_fits` | If the price fits a limit, both totals fit that limit too. This includes the largest unsigned 32-bit value, 4,294,967,295. |
| `product_fits` and `product_overflows` | For every price, quantity and limit, the checked model returns the exact total if it fits, including equality. It returns no value above the limit. |
| `split_product` | Multiplying the high part by the base and adding the low part recovers the exact total. |
| `lower_fits` and `upper_fits` | The low part always fits. The high part fits whenever both inputs fit. |
| `branch_agrees` | Returning the low part only when the high part is zero gives exactly the same answer as checking the full total against the limit. |
| `unsigned_base` and `price_in_range` | The maximum unsigned value plus one is two raised to the bit width. The calculated price limit always fits. |
| `safe_prices` and `higher_prices` | Prices through the calculated limit give exact totals. Every higher price that fits the input type causes overflow. |
| `guard_agrees` and `u32_rule` | When the price fits the input type, checking it first agrees with checking the full product. For 32-bit inputs, both checks agree with checking the high and low parts of the product too. |
| `wide_exact` and `wide_u32_rule` | Doubling the input width preserves the full product. Checking the high and low parts of that 64-bit result for 32-bit inputs agrees with the price rule. |
| `antt-core` | A second checker rechecks all nineteen named proofs from a fresh cache. We require reports with no axioms or answers from native extensions. |
| Native Linux and WebAssembly (WASI) | Each must print exactly `0` and a newline from the original release build. Each also runs 41 test calls with coverage. We check 20 prices at both zero and one item, then two $2 items. Prices include 0 through 16, 65,535, 2,147,483,648 and 4,294,967,295. |
| Release builds on both targets | Two items at 2,147,483,647 each give 4,294,967,294. At the next price, the program must report overflow. These are two execution tests. |

### How does the model catch overflow?

Imagine a display with one digit. Three $3 mugs cost $9 and fit on the display. Four cost $12. Showing just the last digit would tell the customer to pay $2. To catch that mistake, we check whether any digits were left off.

The model works in any positive base. Choose a limit and set the base to one more than the limit. Divide the product by the base. The quotient is the high part and the remainder is the low part. In the display example, 12 divided by 10 gives a high part of 1 and a low part of 2. The high part is nonzero, so the model reports overflow. For `u32` the base is 2³². These are arithmetic proofs. They do not inspect processor instructions.

Why keep both digits? Even 9 times 9 fits in two digits. In binary, multiplying two unsigned 32-bit numbers needs at most 64 bits. The model takes the remainder after division by 2⁶⁴. The proof shows that the product is always smaller than that divisor, so the remainder is the entire product.

Can we spot trouble before multiplying? For four mugs and a $9 display limit, divide 9 by 4 and round down. At $2 each the total fits. At $3 it overflows. With no mugs, every valid price gives a total of zero. The model divides by at least one to handle an empty cart.

We prove this price check for any unsigned bit width. For a 32-bit price, `u32_rule` connects it to the high and low parts calculated in base 2³². The Python tests use the same formula. We check that implementation against direct multiplication for every pair of inputs from one to eight bits and several 32-bit boundaries. The proof covers the formula in AnTT. The Python implementation and the behavior of the executable still need independent checks.

### How do we know what ran?

A release compiler can work out that five times zero is zero before the program starts. To exercise multiplication at runtime, we make a second copy that reads the price and quantity from the command line. The helper and tests stay the same. We check the original Blasto tests and entry point, then require the generated Rust to change only in the reviewed entry point.

For each version we compare the release output from Blasto with a direct build of the inspected Rust. Both use the same Rust compiler, linker and build settings on one machine. For each target, the file built by Blasto must match its direct Rust build byte for byte. We print a SHA-256 digest for each match. This check does not establish reproducibility between machines or prove the tools are correct.

One more check multiplies the largest possible inputs together. Each target must report overflow. Keeping only the low 32 bits would print 1.

For the second copy we try seven quantities. They are zero through three, then 65,535, 65,536 and 4,294,967,295. We calculate the largest safe price independently using Python integers. Each target must produce seven exact totals. For the five quantities where a higher price fits the input type, that next price must cause an overflow error with no total printed. We also check three invalid calls, with an oversized price, negative quantity or extra argument.

### Check the Linux instructions

For the command-line copy, the [Linux x86-64 check](machine.py) inspects the same file before running it. The cart has **three** multiplications in its main function. Two help read decimal input. Only the third multiplies the price by the quantity. The check requires the unsigned multiply, a jump on overflow to Rust’s multiplication error handler and a path that passes the low 32 bits to the unsigned number formatter and prints a newline. It checks the panic location against the multiplication in `input.rs`.

This is a regression test for one reviewed build with Rust 1.88.0 and GNU binutils. It also compares a fingerprint of the surrounding instructions after removing selected address offsets. When the compiler, linker or output changes, inspect the new instructions and repeat the negative tests before changing that fingerprint. A different valid build can fail this check. It trusts GNU objdump, the executable metadata, the loader, Rust calling conventions and the named functions. The [formal proofs](Cart.antt) do not cover these bytes. The WASI job checks outputs and rebuilds only.

**Scope.** The proofs cover two extracted natural-number calculations and three ways of checking overflow written in AnTT. The check uses `some` for a result and `none` for overflow. Choosing 4,294,967,295 as the limit describes the range of `u32`. The extraction, type checker and mapping from unsigned integers to natural numbers still require review. Multiplying larger quantities may overflow. The proofs leave actual runtime overflow behavior, the Rust compiler, machine code, output and the rest of the application open. See the [compiler goal](COMPILER.md) for those gaps.

The workflow builds the proof tools from [Anthropic’s research preview](https://github.com/anthropics/rattle#rattle). Blasto still compiles through Rust. Review any change to the pinned commit, Rust toolchain, model or expected statements together. Run only on trusted inputs.

## What runs and when

- On pull requests, the Linux build runs the Blasto checks without fetching Rattle.
- On protected `main`, changes to the compiler, Cargo files, example, WASI runner, proof or workflow run the [full check](../../.github/workflows/rattle.yml). A failed run on `main` reports a problem after merge. It cannot edit code, approve a change, publish a release or roll one back.
- If the helper or emitted code changes, review the calculation before updating the expected text. A proof error means the checker could not establish the rule. A missing theorem, build error or timeout also fails the job. In one temporary copy, the script changes only the Rust multiplication to addition. The two models must then disagree. In another, both sides add. The two cart rules must fail. A third copy returns zero on overflow. It must fail the overflow rule. Three more copies use the wrong high part, the wrong low part or reverse the overflow decision. Three more use a limit one too large, allow one more dollar per item or remove the safeguard for zero items. A tenth copy cuts the product to the input width before the overflow check. This must break `wide_exact`. Each negative check requires the expected theorem names and type errors in a fresh cache.

## Run locally on Linux x64

Use a checkout after Blasto 0.4.0 with Rust 1.88, a C compiler, GNU objdump, Python 3 and Node.js 22 or later. Run from the Blasto repository root. The first command group checks the extraction, proof file and compiled examples. It does not run the prover.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I verification/rattle/test_mapping.py
python3 -I verification/rattle/test_machine.py
python3 -I verification/rattle/check.py --machine
```

For the full job, use an empty directory for the pinned Rattle source. Build with overflow checks enabled. These settings reduce memory use compared with the default AnTT release build.

```sh
git clone --filter=blob:none --sparse --no-checkout https://github.com/anthropics/rattle.git target/rattle
git -C target/rattle sparse-checkout set antt
git -C target/rattle checkout --detach 3237c1496bb7566637d2bacf51c67d8c984d4e56
(
  cd target/rattle/antt
  export RUSTUP_TOOLCHAIN=nightly-2026-08-15
  rustup toolchain install "$RUSTUP_TOOLCHAIN" --profile minimal --no-self-update
  export CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=true CARGO_PROFILE_RELEASE_OPT_LEVEL=1
  export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_LTO=false
  cargo build --release --locked -j 3 -p antt -p antt-core
)
python3 -I verification/rattle/check.py --machine --antt target/rattle/antt
```

Look for all nineteen theorem names and ten `AnTT rejected` messages for `wrong-lowering`, `both-add`, `silent-zero`, `wrong-upper`, `wrong-lower`, `reversed-branch`, `wrong-limit`, `one-too-many`, `zero-divisor` and `narrow-product`. The [trusted base](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt#trusted-base) includes the proof tools and their dependencies.
