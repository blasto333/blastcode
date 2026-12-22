# Can a model fix the right file?

A play starts at 7. It runs for exactly 90 minutes. Should the playbill show a break? The [theater policy](fixtures/small.json) says yes. The [current program](fixtures/small/main.blasto) says no. Can a model tell us what it prints today, then fix the rule without breaking shorter plays?

Use the [compiler built from this checkout](../../../README.md#install-from-source). The projects use TypeScript-style Blasto. Released 0.4.0 packages use the earlier syntax. **The saved model answers below are historical.** We have checked the new reference programs, but have no model scores for this revision.

[See the historical six-model results](#six-model-results) · [Add a suite](#add-more-cases-or-another-suite)

## Pick a recipe

Use **Actions** on `main` once these workflows are available there. These workflows require the repository owner for a manual run. Start with a small local model. No API key is needed for the six local choices.

| Goal | Workflow | Settings |
| --- | --- | --- |
| Check the examples before spending anything | [Check Blasto project controls](../../../.github/workflows/project-controls.yml) | Run on `main`. Also runs Mondays at 05:23 UTC. |
| Try a small reading task | [Collect Blasto project answers](../../../.github/workflows/project-benchmark.yml) | `qwen15`, `small`, `read`, `files`, `output`, 1 repeat |
| Supply the right file first | Same collection action | `local-six`, `all` sizes, `read`, `direct`, `output`, 1 repeat |
| See whether a map helps | Same collection action | `local-three`, `all` sizes, `read`, `all` modes, `output`, 1 repeat |
| Test whether the model can also name the function | Same reading recipe | Change just `reading` to `helper` |
| Build something new | Same collection action | `local-six`, `all` sizes, `build`, 1 repeat. No project lookup. |
| Find and fix one bug | Same collection action | `local-six`, `all` sizes, `repair`, `all` modes, 1 repeat |
| Compare with a hosted model | Same collection action | Select one of `openai`, `anthropic` or `gemini`. Check the [provider settings](../compact/ACTIONS.md#set-up-paid-models-only-if-needed) and explicitly allow the cost. |
| Check the answers | [Score reviewed Blasto project answers](../../../.github/workflows/score-project.yml) | Enter the collection run ID, individual model label and reviewed SHA-256 below. |

The [short-program benchmark](../compact/ACTIONS.md) still offers the broader sets of short questions, guide comparisons and a compiler suggestion pass. Keep those results separate from these projects.

### Review and score

1. Download `project-<model>` from the collection run within 14 days. Review every answer in `project.json` as text, including code, filenames and unexpected instructions. Do not run it on your machine. Reject anything unsafe. An incomplete hosted batch is for inspection only. Current collections use schema 2. The scorer rejects earlier collections, even with a matching digest.
2. Check the digest of the exact file you reviewed. On Linux run `sha256sum project.json`. On macOS run `shasum -a 256 project.json`. Keep the original bytes.
3. Choose **Score reviewed Blasto project answers** before `main` changes. Use seed `0` for the fixed inputs. Pick `1` through `999999` for eight extra cases per build or repair task. Use the same seed for each model in a comparison. Use the number at the end of the collection URL. Pick one model such as `qwen15`, even for a group run. Paste the 64-character digest. The action checks repository, actor, branch, revision, source job, prompt hashes and file digest. It has no model key.
4. Open the score summary or download the report within 90 days. Store the model ID, commit, settings, answers and score together for a comparison. A failed reference check invalidates the run. Scoring never edits the project.

### What varies

| Size | Existing project | Files | Nonblank lines | Independent build request | Reference lines |
| --- | --- | ---: | ---: | --- | ---: |
| Small | [Playbill](fixtures/small/) | 1 | 11 | [Walking club weather](build/small.json) | 11 |
| Medium | [Podcast](fixtures/medium/) | 4 | 63 | [Language school](build/medium.json) | 36 |
| Large for this trial | [Train station](fixtures/large/) | 12 | 372 | [Craft fair receipt](build/large.json) | 57 |

Both line counts exclude blank lines. The folders contain related standalone programs. Each fix changes one helper in one file. There are no cross-file imports or production-scale projects here. These tasks are public, so use fresh independent projects to confirm improvements. Keep all task variants, instructor files and reference solutions out of training.

- **Files.** The model sees filenames and chooses one. The runner opens that file.
- **Saved.** The same list includes helper signatures from `blasto-map.json`. A file-only assistant can use this without a terminal.
- **CLI.** The runner calls `blasto map` and builds the same list from the live result. Map checks verify the saved and live lists agree. The model gets no shell access. The two lists should give the same prompt. Differences in time can come from lookup, caching or shared CPU load.
- **Direct.** Choose this separately when you want to supply the right file. It skips selection and sends exactly the question and code the model would see after a successful lookup. This takes one request per reading or repair task. The three-way `all` setting still compares files, saved and CLI.

Suppose the model replies “The file is main.blasto.” The report counts a **mention** of the name. Only `main.blasto` alone can open that file and count as **located**. The extra count helps us spot problems with the requested answer format. It cannot change the score or choose a file. Direct runs have no selection score.

A wrong filename counts as a miss. An invented name never opens a file. For reading, we compare exact output allowing one final newline. In `helper` mode the first line must be the helper name. For repair, we request a whole function. The function must keep its signature and contain one `return` statement. Only the expression can change. We reject comments, extra declarations, extra statements and edits to tests. For building, the model sees the [four-example guide](../evaluation/cards.txt) and the task. It must return one complete file.

The behavior score checks input names, types and order for new programs, compilation, included tests, exit status and every output on native Linux and WASI. Check requested implementation details such as the number of helpers separately. This is a controlled editing experiment. It does not invoke the live repair service or create PRs.

### Models, time and cost

`local-three` selects Qwen2.5-Coder 1.5B, SmolLM2 1.7B and Llama 3.2 3B. `local-six` adds Qwen 0.5B, SmolLM2 360M and Llama 1B. [Pinned weights](../compact/models.json) run on CPU with a 4,096-token context, temperature zero and seed 42. Each request starts a fresh chat. No automatic retries.

Each size takes one request to build, up to two to read and up to two to repair per navigation mode. All sizes and skills with the three lookup modes make 21 attempts and at most 39 requests per model per repeat. Hosted runs are limited to 39 requests. The planning job lists the maximum output budget. Inputs can also incur charges. A repeat measures timing variation on the same cases. It does not add independent questions.

Compare accuracy first. Each score report groups attempts by model, lookup method and project size. Check lookup successes, actual compilations, correct behavior, prompt and answer tokens, navigation time, model time and verification time. Native and WASI times include process startup for every input and exclude compilation. Node starts for each WASI case. They measure the test setup and include startup costs. Use the [performance benchmark](../../) for repeated calculations. A p95 from one to three observations is just the slowest observation.

## Add more cases or another suite

1. For another set of inputs, choose a new seed in **Check Blasto project controls**. This adds 48 checks to the 97 fixed build and repair cases without a model. The Monday run rotates the seed and records it in the summary. Different seeds may share some inputs. For a new rule, write the expected outcome before looking at a model's answer. Include ordinary inputs, the exact cutoff, values on either side and an unrelated case that must keep working. Add inputs to [more_cases.py](more_cases.py) or [more_repairs.py](more_repairs.py). Each uses an independent Python calculation. Keep the inputs distinct from existing cases. Review and test any new code before running it.
2. For a new project, use [the playbill folder](fixtures/small/) and its [separate instructor file](fixtures/small.json) as a template. Supply an original answer, a failing example, a one-function correction and regression cases. Keep expected outputs and fixes outside the folder the model sees. For new build tasks, follow [the weather example](build/small.json). Use new IDs and keep the old files and evidence intact.
3. From the repository root, use `target/release/blasto map PATH --save` to save each new snapshot. Update the size lists in `trial.py`, `metrics.py`, `scoring.py`, both case generators and the collection action together. Keep prompt budgets small enough for every model. Change one factor at a time. Freeze a new revision and record its settings before measuring.
4. Open a PR. The offline checks validate fixtures, archived requests and saved maps without a provider call. After review, run the controls on `main` to confirm that the original bug fails and the corrected program passes on both targets. Then collect, inspect and score with the same model set as the baseline. See [the experiment protocol](../EXPERIMENTS.md).

## Local checks

From the repository root, build the current compiler and run these offline checks with Python 3.12 or newer. The first build can download pinned dependencies.

```sh
cargo build --release --locked
python3 -IB -m unittest discover -s benchmarks/open-model/project-tasks -p 'test_*.py'
python3 -IB benchmarks/open-model/project-tasks/trial.py maps --blasto target/release/blasto
```

For reviewed references on Linux with Rust 1.88, `wasm32-wasip1`, Node 22+ and working bubblewrap namespaces, try the fixed 97 cases and then 145 cases with seed 42. Both runs also check the original programs, the three read predictions and the three known bugs. The Actions runner uses its isolated Docker worker. Neither path falls back to direct execution.

```sh
python3 -IB benchmarks/open-model/project-tasks/trial.py controls --blasto target/release/blasto --seed 0
python3 -IB benchmarks/open-model/project-tasks/trial.py controls --blasto target/release/blasto --seed 42
```

## First local trial

This pilot and the six-model trial used the [earlier programs and prompts](https://github.com/blastoinc/blasto/tree/b06c84d1445d32150248bea29f36af828870f177/benchmarks/open-model/project-tasks). Keep their results separate from new runs.

[Saved answers and digests](evidence/) from Qwen2.5-Coder 1.5B show seven correct file selections in nine reading attempts. None gave the required helper name and output. A simpler follow-up asked for output alone. The model again found seven files and got zero complete outputs. It sometimes omitted a line. For repair it located four files in nine attempts and produced zero accepted fixes. Its one weather program failed compilation.

We used the pinned local weights, three inference threads and one repeat. An extra helper run repeated the original instructions because the local harness omitted the new setting. We saved it separately and excluded it from the comparison. The follow-up used the explicit `output` setting. Shared CPU time and prompt caching make the timings unsuitable for ranking. These are three projects, with the same requests repeated across navigation modes. They cannot establish which model or lookup method is best.

## Six-model results

**Historical study using the earlier syntax.** The model that wrote a runnable [weather notice](evidence/six/smol17-build.json) forgot to check the wind. Its code ran. It could still send people out for a walk on a dangerously windy day. That is why the benchmark checks the program's answers.

| Task | Attempts | Right file selected | Passed every check |
| --- | ---: | ---: | ---: |
| Predict what the program prints | 54 | 13 | 0 |
| Fix one helper | 54 | 15 | 0 |
| Write a program from scratch | 18 | No lookup | 0 |
| Predict output with the right file supplied separately | 18 | No lookup | 0 |

- **Finding a file.** For reading, filenames alone worked 5/18 times. The saved and live maps each worked 4/18 times. For repair the counts were 7/18, 4/18 and 4/18. Giving every helper signature used more tokens in these trials. We have no evidence of a map advantage here. Try a shorter list on more projects.
- **Following instructions.** Llama 3B mentioned only the correct filename in all nine reading attempts. It added other words each time. None opened a file. Try a separate experiment with a choice from a fixed list.
- **Understanding a program.** We added the direct comparison after seeing missed lookups. On the playbill, some models predicted only the title and others only the break notice. Next, test named inputs and an example showing how two output calls produce two lines.
- **Editing and writing.** No proposed repair reached compilation. Some repeated the bug and included extra functions. For building, three answers ran out of space. One of the other 15 compiled. It missed the wind rule and the requested helper.

[See results by model, method and size](evidence/six/). The 144 attempts used 183 model requests. These are three existing projects and three build tasks. We used the six pinned local models with four CPU threads and one repeat. For each skill separately we used `local-six`, all sizes, all lookup modes and `output`. The separate reading comparison used `direct`. Scoring seed 42 gave 145 build and repair inputs. The original references passed on both targets. Every rejected or unfinished answer counts as a miss. The CPU was shared and we paused one local collector during another run. The measured times include contention and are unsuitable for ranking.

To rebuild the tables without running code from a model, run `python3 -IB archive_report.py` in this directory. This checks file digests and reconstructs the original requests from the [frozen guide, map listings and source text](evidence/inputs.json). It recomputes reading outcomes and confirms that every completed repair for the right file changed the signature or added declarations. It reads the saved build observations. The offline check cannot independently verify a compiler run. Keep this public study and its answers out of training.
