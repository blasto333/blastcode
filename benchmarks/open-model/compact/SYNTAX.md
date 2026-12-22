# Repeat the 16 syntax experiments

> Historical study using earlier syntax. See the [current language comparison](../typescript/) and [current examples](../evaluation/) for new runs. Use the [original snapshot](https://github.com/blastoinc/blasto/tree/2c0977c/benchmarks/open-model) for historical commands.

Can a different model use the same spelling more reliably? Start with the
[original assignments](https://github.com/blastoinc/blasto/blob/56cfc71e8ceee6073866d686245b7d7a865c6d12/benchmarks/syntax-lab/README.md#session-prompts)
from [#95](https://github.com/blastoinc/blasto/pull/95). Each Syntax link below
opens a fixed copy of the review. Its folder contains the plan
and scores. The coordinator's separate experiment on explicit returns sits
outside these 16.

**Before** shows selected first-attempt scores from untuned Qwen2.5-Coder 1.5B
Instruct (Q4_K_M). Follow each row from left to right. Read means exact
output, write means a complete working program, and repair means restored
behavior within the allowed edit. Each fraction counts tasks per option.
The public exercises overlap and the allowed edits differ. Compare within a
row and skill. The compact guide trial tests different prompts. **After** stays pending
until both options have been tried again.

| Study | What changed | Before | What to watch | After |
| --- | --- | --- | --- | --- |
| [Syntax 01](https://github.com/blastoinc/blasto/blob/6aee9f20a7e5a0af246b54b764fda042bb29f4fc/benchmarks/syntax-lab/01/REVIEW.md) [#96](https://github.com/blastoinc/blasto/pull/96) | Print with commas → braces | Write 6/10 → 0/10 · Repair 2/10 → 4/10 | No writing reply used the requested braces. | Pending |
| [Syntax 02](https://github.com/blastoinc/blasto/blob/abe00ba7655f07fc6095f4e2b9da504675740c0b/benchmarks/syntax-lab/02/REVIEW.md) [#111](https://github.com/blastoinc/blasto/pull/111) | `text.trim(name)` → `name.trim()` | Write 8/32 → 10/32 · Repair 19/32 → 14/32 | The receiver gained five writes and lost three. | Pending |
| [Syntax 03](https://github.com/blastoinc/blasto/blob/95894f0a6efb77b7b1b2dcab0fdc4a51638a3695/benchmarks/syntax-lab/03/REVIEW.md) [#109](https://github.com/blastoinc/blasto/pull/109) | `fn` → `function` | Read 5/32 → 6/32 · Write 13/32 → 13/32 | Both fixed every guided typo. | Pending |
| [Syntax 04](https://github.com/blastoinc/blasto/blob/08641d370042afb9259ad69b3fbb1ce83cc92378/benchmarks/syntax-lab/04/REVIEW.md) [#98](https://github.com/blastoinc/blasto/pull/98) | `str`, `bool` → `string`, `boolean` | Write 16/32 → 17/32 · Repair 21/32 → 3/32 | All 12 boolean-only repairs kept `bool`. | Pending |
| [Syntax 05](https://github.com/blastoinc/blasto/blob/7c057865bc5aa77e1eda4fff3f425152eb4cb6d2/benchmarks/syntax-lab/05/REVIEW.md) [#103](https://github.com/blastoinc/blasto/pull/103) | `let mut` → `var` | Read 12/32 → 11/32 · Write 10/19 → 2/19 | Reading here covers one mutable scalar per task. | Pending |
| [Syntax 06](https://github.com/blastoinc/blasto/blob/aa64f4cd23250cfbee7c261d4352fe0ce0d217bc/benchmarks/syntax-lab/06/REVIEW.md) [#106](https://github.com/blastoinc/blasto/pull/106) | `n = n + x` → `n += x` | Write 8/11 → 8/11 · Repair 2/29 → 1/29 | The same eight programs worked. | Pending |
| [Syntax 07](https://github.com/blastoinc/blasto/blob/9fbacb4c25cb523988bf3e97b83674070ba7cdae/benchmarks/syntax-lab/07/REVIEW.md) [#99](https://github.com/blastoinc/blasto/pull/99) | Semicolons → newlines | Read 8/32 → 8/32 · Write 10/32 → 12/32 | Both gains came from output choices. | Pending |
| [Syntax 08](https://github.com/blastoinc/blasto/blob/0ca352daf2ba08fa5039f189c62eb20958a8dcc3/benchmarks/syntax-lab/08/REVIEW.md) [#101](https://github.com/blastoinc/blasto/pull/101) | `if ready` → `if (ready)` | Write 14/32 → 13/32 · Repair 1/32 → 3/32 | Parentheses gained one write and lost two. | Pending |
| [Syntax 09](https://github.com/blastoinc/blasto/blob/3eca7edbd9a85582587bb8f564698ef9c6761637/benchmarks/syntax-lab/09/REVIEW.md) [#110](https://github.com/blastoinc/blasto/pull/110) | `if … else` → `? :` | Read 19/32 → 16/32 · Write 0/32 → 0/32 | No first program built. | Pending |
| [Syntax 10](https://github.com/blastoinc/blasto/blob/3d6e980eb6b0edc3ca6ef456086e40c068d04f6c/benchmarks/syntax-lab/10/REVIEW.md) [#104](https://github.com/blastoinc/blasto/pull/104) | `a..b` → `range(a, b)` | Read 4/9 → 4/9 · Write 3/10 → 5/10 | Every writing difference involved an inclusive loop. | Pending |
| [Syntax 11](https://github.com/blastoinc/blasto/blob/68920322112672614e7c39fe068fc59902546af3/benchmarks/syntax-lab/11/REVIEW.md) [#102](https://github.com/blastoinc/blasto/pull/102) | List loops with `in` → `of` | Write 2/10 → 0/10 · Repair 31/31 → 0/31 | Every repair supplied `in` for the missing word. | Pending |
| [Syntax 12](https://github.com/blastoinc/blasto/blob/af774658b9a67d420dab287378f8e9f179619e70/benchmarks/syntax-lab/12/REVIEW.md) [#97](https://github.com/blastoinc/blasto/pull/97) | Trailing `!pure` → leading `pure` | Read 14/32 → 13/32 · Write 18/32 → 18/32 | Both solved the same 18 writing tasks. | Pending |
| [Syntax 13](https://github.com/blastoinc/blasto/blob/fbb28e3fb1ebdb6882403a655a111b42ad522205/benchmarks/syntax-lab/13/REVIEW.md) [#105](https://github.com/blastoinc/blasto/pull/105) | Result type after `->` → after `:` | Read 15/32 → 14/32 · Write 16/32 → 0/32 | No reply put a colon on the required helper. | Pending |
| [Syntax 14](https://github.com/blastoinc/blasto/blob/76e7c852c9ce2922dab42c4800983aa0b3c45d39/benchmarks/syntax-lab/14/REVIEW.md) [#100](https://github.com/blastoinc/blasto/pull/100) | Checked `items[i]` → `items.get(i)` | Write 0/2 → 0/2 · Repair 2/4 → 1/4 | One task family. Preserve the missing-item branch. | Pending |
| [Syntax 15](https://github.com/blastoinc/blasto/blob/028c5bfafaf21e837146a8becb903cbf6c18084b/benchmarks/syntax-lab/15/REVIEW.md) [#108](https://github.com/blastoinc/blasto/pull/108) | Reply with a whole function → one expression | Repair 19/21 → 0/21 · Exact restoration 13/21 → 0/21 | Only the same expression could change. | Pending |
| [Syntax 16](https://github.com/blastoinc/blasto/blob/fbb8340b5e05d9c2c88680002fd830fedf1cf31b/benchmarks/syntax-lab/16/REVIEW.md) [#107](https://github.com/blastoinc/blasto/pull/107) | Blasto, Python, TypeScript, Rust in order | Read 8/32, 4/32, 5/32, 2/32 · Write 5/32, 22/32, 24/32, 22/32 | Language familiarity also varies. | Pending |

## Before and after each repeat

- [ ] **Freeze the comparison.** Save the study revision, task IDs, prompts,
  examples, tests, edit limits and scoring rules. Reproduce the original
  pair first. Pin model files, runtime, seed, temperature, context and answer
  limits. Give each side one fresh attempt. Keep answers out of prompts.
- [ ] **Separate new models from new programs.** Run each added model on
  the original pairs. Then run the original and added models on the same
  unseen task families, held out from training. Aim for 32 suitable tasks
  per skill. Keep all failures and report any shortfall.
- [ ] **Check quality.** Verify equivalent references first. Review replies
  before running them in isolation without credentials or network access.
  Check Blasto on native Linux and WASI. Report builds, complete writes,
  compiler corrections, safe repairs and exact restorations separately.
- [ ] **Measure speed separately.** On the same hardware and thread count,
  record warm-up policy, elapsed time, tokens per second and total prompt
  plus reply tokens per success, including failed attempts.
- [ ] **Fill in After.** Link the saved results by model, skill and task set.
  Show both fractions, paired gains and losses, and uncertainty. Keep the
  original numbers visible and flag any changed settings.

[Fixed function headers (#112)](https://github.com/blastoinc/blasto/pull/112)
and [complete functions across six models (#113)](https://github.com/blastoinc/blasto/pull/113)
use separate tasks and rules. Keep their scores separate.
