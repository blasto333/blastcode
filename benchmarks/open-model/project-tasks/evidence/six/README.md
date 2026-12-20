# Six local models on three projects

Historical study using the earlier syntax. See [current project tasks](../../README.md).

These tables use one attempt per model and task in each mode. See [the setup and limits](../../README.md#six-model-results). The last tables show a separate trial with the right file supplied. CPU contention and prompt caching affected timing. Avoid ranking speeds.

## Project comparisons

Each table groups the same attempts. Correct counts all attempts, including missed lookups. Compiled counts only submissions sent to the compiler. A dash means no measurements. Other finishes include failed selections and all unfinished replies.

Located requires a successful exact file selection. Mentioned is a diagnostic only. It counts a first reply that names the expected file and no other .blasto file, even in prose, a path or an unfinished reply. It never changes the score.

Tokens include all prompt and completion tokens. Times are medians. Navigation, model and checking times include skipped stages as zero. Native and WASI cover programs that ran and are already included in checking.

### By model and skill

| Model | Skill | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| llama1 | read | 9 | 0/9 | 1/9 | 0/9 | — | 9/9 | 2860 | 1 | 2076 | 0 | — | — |
| llama1 | build | 3 | — | — | 0/3 | 0/3 | 0/3 | 3897 | 0 | 22303 | 37 | — | — |
| llama1 | repair | 9 | 0/9 | 2/9 | 0/9 | — | 9/9 | 2741 | 0 | 2048 | 0 | — | — |
| llama3 | read | 9 | 0/9 | 9/9 | 0/9 | — | 9/9 | 2491 | 0 | 2595 | 0 | — | — |
| llama3 | build | 3 | — | — | 0/3 | 0/3 | 0/3 | 3018 | 0 | 44721 | 98 | — | — |
| llama3 | repair | 9 | 6/9 | 6/9 | 0/9 | — | 3/9 | 7530 | 4 | 12232 | 0 | — | — |
| qwen05 | read | 9 | 6/9 | 6/9 | 0/9 | — | 0/9 | 4330 | 2 | 726 | 0 | — | — |
| qwen05 | build | 3 | — | — | 0/3 | 0/2 | 1/3 | 3391 | 0 | 4134 | 93 | — | — |
| qwen05 | repair | 9 | 4/9 | 4/9 | 0/9 | — | 0/9 | 6486 | 3 | 5881 | 0 | — | — |
| qwen15 | read | 9 | 7/9 | 7/9 | 0/9 | — | 2/9 | 5638 | 1 | 1699 | 0 | — | — |
| qwen15 | build | 3 | — | — | 0/3 | 0/2 | 1/3 | 3418 | 0 | 6157 | 98 | — | — |
| qwen15 | repair | 9 | 4/9 | 4/9 | 0/9 | — | 4/9 | 6099 | 0 | 3603 | 0 | — | — |
| smol036 | read | 9 | 0/9 | 3/9 | 0/9 | — | 9/9 | 2954 | 2 | 1232 | 0 | — | — |
| smol036 | build | 3 | — | — | 0/3 | 0/2 | 1/3 | 3661 | 0 | 2882 | 93 | — | — |
| smol036 | repair | 9 | 0/9 | 0/9 | 0/9 | — | 9/9 | 2891 | 0 | 803 | 0 | — | — |
| smol17 | read | 9 | 0/9 | 0/9 | 0/9 | — | 9/9 | 2594 | 1 | 1306 | 0 | — | — |
| smol17 | build | 3 | — | — | 0/3 | 1/3 | 0/3 | 2318 | 0 | 6677 | 94 | 100 | 4192 |
| smol17 | repair | 9 | 1/9 | 4/9 | 0/9 | — | 7/9 | 3401 | 0 | 2789 | 0 | — | — |

### By skill and mode

| Skill | Mode | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| read | files | 18 | 5/18 | 10/18 | 0/18 | — | 12/18 | 4622 | 0.0 | 1851.0 | 0.0 | — | — |
| read | saved | 18 | 4/18 | 8/18 | 0/18 | — | 13/18 | 8147 | 1.0 | 1924.0 | 0.0 | — | — |
| read | cli | 18 | 4/18 | 8/18 | 0/18 | — | 13/18 | 8098 | 7.0 | 786.5 | 0.0 | — | — |
| build | none | 18 | — | — | 0/18 | 1/15 | 3/18 | 19703 | 0.0 | 10839.0 | 93.5 | 100 | 4192 |
| repair | files | 18 | 7/18 | 8/18 | 0/18 | — | 8/18 | 8394 | 0.0 | 3604.5 | 0.0 | — | — |
| repair | saved | 18 | 4/18 | 6/18 | 0/18 | — | 12/18 | 10426 | 0.0 | 2723.5 | 0.0 | — | — |
| repair | cli | 18 | 4/18 | 6/18 | 0/18 | — | 12/18 | 10328 | 6.5 | 1260.5 | 0.0 | — | — |

### By skill and size

| Skill | Size | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| read | small | 18 | 4/18 | 10/18 | 0/18 | — | 14/18 | 2885 | 1.0 | 915.0 | 0.0 | — | — |
| read | medium | 18 | 6/18 | 9/18 | 0/18 | — | 12/18 | 5804 | 1.0 | 1455.5 | 0.0 | — | — |
| read | large | 18 | 3/18 | 7/18 | 0/18 | — | 12/18 | 12178 | 1.5 | 2061.5 | 0.0 | — | — |
| build | small | 6 | — | — | 0/6 | 1/6 | 0/6 | 3627 | 0.0 | 6311.0 | 128.0 | 100 | 4192 |
| build | medium | 6 | — | — | 0/6 | 0/6 | 0/6 | 4996 | 0.0 | 6209.0 | 96.0 | — | — |
| build | large | 6 | — | — | 0/6 | 0/3 | 3/6 | 11080 | 0.0 | 40339.5 | 16.5 | — | — |
| repair | small | 18 | 6/18 | 10/18 | 0/18 | — | 12/18 | 3863 | 0.0 | 1672.0 | 0.0 | — | — |
| repair | medium | 18 | 3/18 | 3/18 | 0/18 | — | 10/18 | 7741 | 0.0 | 2989.5 | 0.0 | — | — |
| repair | large | 18 | 6/18 | 7/18 | 0/18 | — | 10/18 | 17544 | 1.0 | 6518.0 | 0.0 | — | — |


# Reading with the right file supplied

## Project comparisons

Each table groups the same attempts. Correct counts all attempts, including missed lookups. Compiled counts only submissions sent to the compiler. A dash means no measurements. Other finishes include failed selections and all unfinished replies.

Located requires a successful exact file selection. Mentioned is a diagnostic only. It counts a first reply that names the expected file and no other .blasto file, even in prose, a path or an unfinished reply. It never changes the score.

Tokens include all prompt and completion tokens. Times are medians. Navigation, model and checking times include skipped stages as zero. Native and WASI cover programs that ran and are already included in checking.

### By model and skill

| Model | Skill | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| llama1 | read | 3 | — | — | 0/3 | — | 1/3 | 1799 | 0 | 7959 | 0 | — | — |
| llama3 | read | 3 | — | — | 0/3 | — | 0/3 | 1246 | 0 | 12953 | 0 | — | — |
| qwen05 | read | 3 | — | — | 0/3 | — | 0/3 | 1217 | 1 | 1267 | 0 | — | — |
| qwen15 | read | 3 | — | — | 0/3 | — | 0/3 | 1229 | 0 | 9084 | 0 | — | — |
| smol036 | read | 3 | — | — | 0/3 | — | 2/3 | 1851 | 0 | 4227 | 0 | — | — |
| smol17 | read | 3 | — | — | 0/3 | — | 0/3 | 1397 | 0 | 19153 | 0 | — | — |

### By skill and mode

| Skill | Mode | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| read | direct | 18 | — | — | 0/18 | — | 3/18 | 8739 | 0.0 | 8521.5 | 0.0 | — | — |

### By skill and size

| Skill | Size | Attempts | Located | Mentioned | Correct | Compiled | Other finishes | Tokens | Navigation ms | Model ms | Checking ms | Native ms | WASI ms |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| read | small | 6 | — | — | 0/6 | — | 1/6 | 1263 | 0.0 | 6990.0 | 0.0 | — | — |
| read | medium | 6 | — | — | 0/6 | — | 1/6 | 2044 | 0.0 | 8319.0 | 0.0 | — | — |
| read | large | 6 | — | — | 0/6 | — | 1/6 | 5432 | 0.0 | 16814.0 | 0.0 | — | — |
