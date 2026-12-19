# Check two cart rules with Rattle

Put a $5 mug in your cart. You owe $5. Take it out. You owe $0. Does that work for every price?

Open [Verify Blasto cart rules with Rattle](https://github.com/blasto333/blasto/actions/workflows/rattle.yml) to see the latest result. The owner can select **Run workflow** on `main`. No API key or AI model is involved.

## What a green check means

| Check | What it covers |
| --- | --- |
| [Rattle’s AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt) | In the [math model](Cart.antt), any nonnegative whole-number price times zero is zero. That price times one is the original price. |
| `antt-core` | A second checker rechecks both named proofs from the fresh proof cache. We require both reports to list no axioms. |
| [Blasto](../../examples/empty-cart.blasto) | [The script](check.py) looks for the reviewed multiplication in the Blasto helper and its generated Rust. It compares all generated cases with the expected answers and checks the number of calls at runtime. |
| Native Linux and WebAssembly (WASI) | Both run the same 41 cases. We try 20 prices at both zero and one item, then two $2 items. Prices include 0 through 16, 65,535, 2,147,483,648 and 4,294,967,295. |

The proof covers the model. The connection to Blasto relies on human review, exact code checks and tests. Zero and one keep the result within the unsigned 32-bit range. Larger quantities can overflow. This does not verify all Blasto programs, the compiler, the generated binaries or the rest of an application.

The workflow builds only the proof checker from [Anthropic’s research preview](https://github.com/anthropics/rattle#rattle). It does not compile Blasto with Rattle. Review any change to the pinned commit, Rust toolchain, model or expected statements together. Run only on trusted inputs.

## What runs and when

- On pull requests, the Linux build runs the Blasto checks without fetching Rattle.
- On protected `main`, changes to the compiler, Cargo files, example, proof or workflow run the [full check](../../.github/workflows/rattle.yml). A failed run on `main` reports a problem after merge. It cannot edit code, approve a change, publish a release or roll one back.
- If the helper or emitted code changes, review the calculation before updating the expected text. A proof error means the checker could not establish the rule. A missing theorem, build error or timeout also fails the job. The check deliberately tries addition in a temporary copy. Both proofs must fail with a type mismatch.

## Run locally on Linux x64

Use a checkout after Blasto 0.4.0 with Rust 1.88, a C compiler, Python 3 and Node.js 22 or later. Run from the Blasto repository root. The first command group checks just the compiled examples.

```sh
rustup target add wasm32-wasip1
cargo build --release --locked
python3 -I verification/rattle/check.py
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
python3 -I verification/rattle/check.py --antt target/rattle/antt
```

Look for both `blasto.empty_cart` and `blasto.one_item` followed by `AnTT rejected addition in the broken model.` The [trusted base](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/antt#trusted-base) includes the proof tools and their dependencies.
