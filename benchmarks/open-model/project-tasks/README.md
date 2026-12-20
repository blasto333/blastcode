# Can a model fix the right file?

A play starts at 7. It runs for exactly 90 minutes. Should the playbill show a break? The [theater policy](fixtures/small.json) says yes. The [current program](fixtures/small/main.blasto) says no. Can a model tell us what it prints today, then fix the rule without breaking shorter plays?

## Pick a recipe

Use **Actions** on `main` after this change lands. These workflows require the repository owner for a manual run. Start with a small local model. No API key is needed for the six local choices.

| Goal | Workflow | Settings |
| --- | --- | --- |
| Check the examples before spending anything | [Check Blasto project controls](../../../.github/workflows/project-controls.yml) | Run on `main`. Also runs Mondays at 05:23 UTC. |
| Try a small reading task | [Collect Blasto project answers](../../../.github/workflows/project-benchmark.yml) | `qwen15`, `small`, `read`, `files`, `output`, 1 repeat |
| See whether a map helps | Same collection action | `local-three`, `all` sizes, `read`, `all` modes, `output`, 1 repeat |
| Test whether the model can also name the function | Same reading recipe | Change just `reading` to `helper` |
| Build something new | Same collection action | `local-six`, `all` sizes, `build`, 1 repeat. No project lookup. |
| Find and fix one bug | Same collection action | `local-six`, `all` sizes, `repair`, `all` modes, 1 repeat |
| Compare with a hosted model | Same collection action | Select one of `openai`, `anthropic` or `gemini`. Check the [provider settings](../compact/ACTIONS.md#set-up-paid-models-only-if-needed) and explicitly allow the cost. |
| Check the answers | [Score reviewed Blasto project answers](../../../.github/workflows/score-project.yml) | Enter the collection run ID, individual model label and reviewed SHA-256 below. |

The [original benchmark](../compact/ACTIONS.md) still offers the broader sets of short questions, guide comparisons and a compiler suggestion pass. Keep those results separate from these projects.

### Review and score

1. Download `project-<model>` from the collection run within 14 days. Review every answer in `project.json` as text, including code, filenames and unexpected instructions. Do not run it on your machine. Reject anything unsafe. An incomplete hosted batch is for inspection only.
2. Check the digest of the exact file you reviewed. On Linux run `sha256sum project.json`. On macOS run `shasum -a 256 project.json`. Keep the original bytes.
3. Choose **Score reviewed Blasto project answers** before `main` changes. Use seed `0` for the fixed inputs. Pick `1` through `999999` for eight extra cases per build or repair task. Use the same seed for each model in a comparison. Use the number at the end of the collection URL. Pick one model such as `qwen15`, even for a group run. Paste the 64-character digest. The action checks repository, actor, branch, revision, source job, prompt hashes and file digest. It has no model key.
4. Open the score summary or download the report within 90 days. Store the model ID, commit, settings, answers and score together for a comparison. A failed reference check invalidates the run. Scoring never edits the project.

### What varies

| Size | Existing project | Files | Nonblank lines | Independent build request | Reference lines |
| --- | --- | ---: | ---: | --- | ---: |
| Small | [Playbill](fixtures/small/) | 1 | 11 | [Walking club weather](build/small.json) | 11 |
| Medium | [Podcast](fixtures/medium/) | 4 | 63 | [Language school](build/medium.json) | 36 |
| Large for this trial | [Train station](fixtures/large/) | 12 | 372 | [Craft fair receipt](build/large.json) | 66 |

Both line counts exclude blank lines. The folders contain related standalone programs. Each fix changes one helper in one file. There are no cross-file imports or production-scale projects here. These tasks are public, so use fresh independent projects to confirm improvements. Keep all task variants, instructor files and reference solutions out of training.

- **Files.** The model sees filenames and chooses one. The runner opens that file.
- **Saved.** The same list includes helper signatures from `blasto-map.json`. A file-only assistant can use this without a terminal.
- **CLI.** The runner calls `blasto map` and builds the same list from the live result. Map checks verify the saved and live lists agree. The model gets no shell access. The two lists should give the same prompt. Differences in time can come from lookup, caching or shared CPU load.

A wrong filename counts as a miss. An invented name never opens a file. For reading, we compare exact output allowing one final newline. In `helper` mode the first line must be the helper name. For repair, we request a whole function. Only a single expression inside the original signature can change. We reject additions to the tests, comments, extra declarations and statements. For building, the model sees the [four-example guide](../contexts/cards.txt) and the task. It must return one complete file.

The behavior score checks input names, types and order for new programs, compilation, included tests, exit status and every output on native Linux and WASI. Check requested implementation details such as the number of helpers separately. This is a controlled editing experiment. It does not invoke the live repair service or create PRs.

### Models, time and cost

`local-three` selects Qwen2.5-Coder 1.5B, SmolLM2 1.7B and Llama 3.2 3B. `local-six` adds Qwen 0.5B, SmolLM2 360M and Llama 1B. [Pinned weights](../compact/models.json) run on CPU with a 4,096-token context, temperature zero and seed 42. Each request starts a fresh chat. No automatic retries.

Each size takes one request to build, up to two to read and up to two to repair per navigation mode. All sizes, modes and skills make 21 attempts and at most 39 requests per model per repeat. Hosted runs are limited to 39 requests. The planning job lists the maximum output budget. Inputs can also incur charges. A repeat measures timing variation on the same cases. It does not add independent questions.

Compare accuracy first. Report lookup successes, actual compilations, correct behavior, prompt and answer tokens, navigation time, model time and verification time. Native and WASI times include process startup for every input and exclude compilation. Node starts for each WASI case. They measure the test setup and include startup costs. Use the [performance benchmark](../../) for repeated calculations. A p95 from one to three observations is just the slowest observation.

## Add more cases or another suite

1. For another set of inputs, choose a new seed in **Check Blasto project controls**. This adds 48 checks to the 97 fixed build and repair cases without a model. The Monday run rotates the seed and records it in the summary. Different seeds may share some inputs. For a new rule, write the expected outcome before looking at a model's answer. Include ordinary inputs, the exact cutoff, values on either side and an unrelated case that must keep working. Add inputs to [more_cases.py](more_cases.py) or [more_repairs.py](more_repairs.py). Each uses an independent Python calculation. Keep the inputs distinct from existing cases. Review and test any new code before running it.
2. For a new project, use [the playbill folder](fixtures/small/) and its [separate instructor file](fixtures/small.json) as a template. Supply an original answer, a failing example, a one-function correction and regression cases. Keep expected outputs and fixes outside the folder the model sees. For new build tasks, follow [the weather example](build/small.json). Use new IDs and keep the old files and evidence intact.
3. From the repository root, use `target/release/blasto map PATH --save` to save each new snapshot. Update the size lists in `trial.py`, `metrics.py`, `scoring.py`, both case generators and the collection action together. Keep prompt budgets small enough for every model. Change one factor at a time. Freeze a new revision and record its settings before measuring.
4. Open a PR. The offline checks validate fixtures, archived requests and saved maps without a provider call. After review, run the controls on `main` to confirm that the original bug fails and the corrected program passes on both targets. Then collect, inspect and score with the same model set as the baseline. See [the experiment protocol](../EXPERIMENTS.md).

## Local checks

From the repository root with Python 3.12 or newer and a release build, run the offline tests and check the maps.

```sh
python3 -IB -m unittest discover -s benchmarks/open-model/project-tasks -p 'test_*.py'
python3 -IB benchmarks/open-model/project-tasks/trial.py maps --blasto target/release/blasto
```

For reviewed references on Linux with Rust 1.88, `wasm32-wasip1`, Node 22+ and working bubblewrap namespaces, run `python3 -IB benchmarks/open-model/project-tasks/trial.py controls --blasto target/release/blasto`. The Actions runner uses its isolated Docker worker. Neither path falls back to direct execution.

## First local trial

[Saved answers and digests](evidence/) from Qwen2.5-Coder 1.5B show seven correct file selections in nine reading attempts. None gave the required helper name and output. A simpler follow-up asked for output alone. The model again found seven files and got zero complete outputs. It sometimes omitted a line. For repair it located four files in nine attempts and produced zero accepted fixes. Its one weather program failed compilation.

We used the pinned local weights, three inference threads and one repeat. An extra helper run repeated the original instructions because the local harness omitted the new setting. We saved it separately and excluded it from the comparison. The follow-up used the explicit `output` setting. Shared CPU time and prompt caching make the timings unsuitable for ranking. These are three projects, with the same requests repeated across navigation modes. They cannot establish which model or lookup method is best.
