# A fully verified Blasto compiler in Rattle

**Long-term goal.** Write a Blasto compiler in [Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) and prove that compiling a program preserves what it means. If a program prints the total for two $3 mugs, its executable should print $6. If a number is too large, the executable must follow the same overflow rule as the language.

**Today.** The [cart experiment](README.md) extracts the calculation from a Blasto helper and its generated Rust. Nineteen proofs check those calculations and three ways of detecting overflow in a math model. We still trust the extractor, the mapping to whole numbers and the proof tools. Compiler correctness remains open. Keep the Rust compiler usable and spend roughly 70% of development effort on syntax, functions and Rust-backed libraries. Write down each new feature’s behavior as we build it.

## What we would have to prove

1. **Specify a tiny language first.** Start with whole numbers, multiplication, checked overflow and printing. Write a reference interpreter in Rattle. Define expected output, exit status, traps, allowed side effects and resource assumptions. Review these rules independently of the compiler.
2. **Start at the source file.** Prove that the parser reads the intended expression from the actual `.blasto` bytes. Prove name resolution and type checking, including rejection of invalid programs with the specified diagnostic and source location. Prove that every valid program in scope compiles under the stated assumptions.
3. **Follow the calculation to executable bytes.** Prove that translation to typed instructions, each optimization, machine code generation and linking preserve behavior. Include the compiler driver and the runtime. Show that loading and running the emitted file matches the interpreter under the target model.
4. **Expand one feature at a time.** Cover functions, control flow, records, lists, libraries and effects. Track every unsupported feature. Give each Rust-backed function a precise contract. A trusted foreign implementation remains a gap until verified or replaced.

## What we have checked by target

| Target | Evidence from the cart job | Still open |
| --- | --- | --- |
| x86-64 Linux | Compares two release programs byte for byte with direct Rust builds. Inspects [one build’s multiplication, error jump and print path](README.md#check-the-linux-instructions). Runs the demo, 41 helper calls, two boundary tests and 16 calls with command-line inputs. | Prove the parser, lowering, overflow behavior, toolchain, linker and executable under the Linux machine model. Inspection trusts objdump, ELF metadata, loading and the Rust runtime. |
| WebAssembly with WASI | Compares both WebAssembly files with direct Rust builds and checks the same cases in Node’s WASI runtime. | A proof for those compiler steps, the WebAssembly module and the host calls. |
| Browser WebAssembly and Workers | No cart proof or execution in this job. | Define the host interface and its guarantees, then test and prove each path. |
| Other processors and operating systems | No target-specific evidence in this job. | Specify and verify each target separately. |

These build comparisons use the same Rust toolchain on both sides in one job. A shared bug can survive both builds. The proof of checked multiplication uses ordinary whole numbers and a chosen limit. It returns the exact product up to that limit and no result above it. Splitting the product into high and low parts and checking for a nonzero high part gives the same decision. A third check divides the limit by the item count to find the highest safe price. An empty cart allows every valid price. We prove the three checks agree for 32-bit inputs in AnTT. We also prove that a double-width product preserves every bit, so a 64-bit intermediate works for unsigned 32-bit inputs in the model. The Python test code uses the price rule but remains outside the proof. No proof connects these operations to registers, flags or machine instructions yet. We still need to prove that the generated code implements it and that an overflow actually stops the program with the specified error on each target.

## When we can claim verification

Start with x86-64 Linux. [Rattle’s example compiler](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/examples/exprc/README.md) proves a result starting from an expression. Its command-line parser and file writer lack functional contracts. Blasto must close those gaps. Track WASI, browser WebAssembly, other operating systems and processors separately. Each needs its own execution model and proof.

Require reproducible whole-program proofs from pinned sources and fresh trusted caches, independent execution tests and deliberate mistakes that fail verification. Publish the covered language version, target, assumptions and remaining gaps. Reserve “fully verified” for a complete source-to-executable proof covering that entire language version on the named target.

Review [Rattle’s threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md). The frontend, proof checker, bootstrap and machine model require trust. Rattle is an unaudited research preview. Keep it isolated from untrusted inputs and production deployment.
