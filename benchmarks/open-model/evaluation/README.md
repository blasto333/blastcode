# Current benchmark inputs

Use [the benchmark workflow](../compact/ACTIONS.md) to test the source compiler. Start with two questions and a local model. A reading request includes the program and inputs. A writing request includes the requirements. It never includes the reference solution or hidden cases.

These are TypeScript-style versions of the earlier tasks. **They are evaluation data.** Keep all of them out of training. Their answers were already known before this migration. See the [separate matched comparison](../typescript/) for the new tasks frozen before collecting replies.

- Five workflow suites use `*-read.json` and `*-write.json` here. The [multiline suite](../lines/) keeps its `read.json` and `write.json` with its map. [Checksums](sha256.txt) pin all twelve files, four guides and six model settings. An intentional change requires a fresh comparison.
- The other JSON files serve the standalone generation and scoring commands. The live tools select the same fixtures for generation and scoring. Existing observation files and archived prompts retain their original checksums.
- [The full guide](llms.txt) was generated from this source checkout. [The small reading guide](focus.txt), [reading examples](reading.txt) and [writing examples](cards.txt) are frozen for the same comparison.
- For each writing answer, record compilation, the requested parameter names and types, tests and exact output separately. Only run reviewed Blasto replies under isolation. Use the TypeScript compiler for static checks only.
