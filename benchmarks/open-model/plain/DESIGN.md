# Can a familiar spelling help?

Before asking a model, freeze all 1,312 requests and the rules below. Each question starts a fresh chat with one answer, no feedback and no model retries. Use llama.cpp b8076, Q4_K_M, a 4,096 token context, one slot and four CPU threads. Seed 42, temperature zero. Allow 64 output tokens to read and 384 to write. Verify all model and adapter hashes. Include unfinished replies as failures. Record wall time, input and output tokens. Time includes prompt processing, completion, cache effects and local communication. It excludes startup and compilation.

## Comparisons

- Ask six untuned models to predict 32 outputs and write 32 programs with just the saved public llms.txt and the task. Compare with short instructions and named inputs for reading, and the earlier four examples for writing.
- Test the revised four examples against the earlier four on the same 32 requests. Count literal `" #"` use, successful builds, individual cases, programs with every output correct, type and name matches, and complete successes. Break out the two-line number problems. We changed multiple examples, wording and a small text library list, so this measures the package together.
- Compare the revised guide with a TypeScript-style spelling. Hold Blasto semantics, task, library and test cases fixed. Both use the same language name. Compare on **24 non-loop questions per skill**. The prototype has no loops. Check paired gains and losses per model and skill. Report prototype rejections as failures. Reading gets the same short instructions and named values with each spelling. Use first attempts to compare syntax, before compiler help.
- Compare the existing Qwen 1.5B reading adapter with its base on the exact same 64 revised requests. Use the same types and compiler. No training on any of these tasks.

## Checks

Give credit for exact predicted output with up to one optional final newline. For writing, allow one outer Markdown fence. Check complete programs inside offline sandboxes only after reviewing replies, including lowered source. Reject unsupported TypeScript-style syntax. Use the same compiler for both spellings. Require five outputs on **both** native and WASI with status zero, the requested parameter types and names in order and passing inline tests. Count one input once. No particular implementation is required.

Measure one additional pass of compiler suggestions for ordinary Blasto separately, after review. No changes to tests, prompt or output. Report successes, gains, losses and remaining failures. Keep the language and guide defaults unchanged. These exercises are too few to identify a best syntax for all models.
