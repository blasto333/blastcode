# Teach a small model to read several printed lines

If a program prints a song and then an album, the model needs to return both lines in order. Here we teach a small add-on called a LoRA adapter using practice programs with more than one line of output. Keep the original model for comparison.

## What goes into training?

[The trainer](fit.py) reads a frozen list of 516 verified TypeScript-style Blasto practice programs from [this revision](https://github.com/blasto333/blasto/commit/0f5a573ca64d7cb242bc242105ea84fdc24f7a4c). For each program, it takes the first input whose answer contains a line break. This gives 177 examples. The [duplicate check](../training-v2/diversity.py) estimates 89 different code patterns. Related examples share logic.

| Practice source | Examples |
| --- | ---: |
| Earlier reading, writing and mixed pilots | 138 |
| Loops | 31 |
| Helpers | 7 |
| Mixed practice in the second collection | 1 |

Each question uses the [short reading guide](../evaluation/focus.txt), the original source and named inputs. The model learns to produce the exact answer. The lesson includes no benchmark questions, writing instructions or additional test cases. A SHA-256 check fixes the order, source file names, IDs, case numbers, prompts and answers. The guide has its own check. Future practice batches need their own comparison.

## Prepare once

Use Linux x86-64 with CPU support for BF16 and Python 3.12. The earlier trial used PyTorch 2.8.0+cpu, Transformers 4.57.3, PEFT 0.17.1, Accelerate 1.11.0, gguf 0.17.1, NumPy 2.5.5, safetensors 0.8.0 and tokenizers 0.22.2. Keep dependencies and model files on a trusted machine. You need only these inputs for the trainer.

1. Save the [pinned Qwen2.5-Coder 0.5B Instruct Q4_K_M checkpoint](https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF/resolve/ebb2015119c907b064c512bf053e945850b5875f/qwen2.5-coder-0.5b-instruct-q4_k_m.gguf) as `qwen05.gguf`. Its size and checksum match `qwen05` in [the model list](../compact/models.json).
2. Save `tokenizer.json` and `tokenizer_config.json` from [the earlier Qwen tokenizer](https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/tree/2e1fd397ee46e1388853d2af2c993145b0f1098a) in a directory called `tokenizer`. We checked all 151,665 token IDs against the smaller checkpoint and compared the chat templates. They match. The trainer checks both file hashes and reads only those two files.

## Run offline

From the repository root, with the training environment active, run the following commands. The first check can also run with Python alone. It skips the optional export test when the libraries are missing. Training and export need the full environment. No model API, network or GPU is needed for these steps.

```sh
set -eu
b=benchmarks/open-model
out=$(mktemp -d)
export HF_HUB_OFFLINE=1 TOKENIZERS_PARALLELISM=false
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=4 MKL_NUM_THREADS=4 MALLOC_ARENA_MAX=2
python3 -IB "$b/lines/test_fit.py"
python3 -IB "$b/lines/fit.py" qwen05.gguf tokenizer "$out/adapter" > "$out/train.log"
python3 -IB "$b/export.py" --small "$out/adapter" "$out/reader.gguf"
sha256sum "$out/reader.gguf" "$out/adapter/adapter_model.safetensors"
```

Use new output paths each time. The trainer expands the pinned checkpoint in small chunks and keeps the base weights fixed in BF16. It learns 180,224 parameters on the query and value projections in layers 16 through 23. It uses rank 8, alpha 16, no dropout, a single pass, four CPU threads and seed 42. AdamW uses learning rate 0.0002, zero weight decay and gradient clipping at 1. The trainer groups examples of similar length, shuffles the batches and uses four examples per update, with one example in the final short group. Only the answer and its end tokens contribute to the loss.

The trainer rejects sequences over 512 tokens and any answer that changes the prompt prefix. The 45 expected log rows show the update number, training loss and elapsed seconds. Different CPU math libraries may affect the adapter bytes. Save the hashes, log and software versions for each run.

## Earlier run

The [earlier trial](evidence/) used the previous grammar and guide. Its [log](evidence/training.txt) records 21,954 tokens before padding, a longest example of 180 tokens and 45 updates. That run exported 32 tensors. The following fingerprints belong only to that run. Save new fingerprints and token counts after training with the current prompts.

```text
9ba4c43d8eb1f6e7a07825eebff21cca6ec35d5599e03f3d8e7038c591052f00  adapter/adapter_model.safetensors
09f7c8fc6ae81f7c00922028ee067ef6d9a6473c664ef95ea712f36335671a96  reader.gguf
```

## Check on new programs

Compare the untouched checkpoint with the same checkpoint plus `--lora "$out/reader.gguf"` in llama.cpp. Keep the question, guide, token limits, seed and decoding settings identical. Count the exact answers gained and lost on independent programs. Check writing separately before using a reading adapter for anything else. Falling training loss alone cannot tell us whether the adapter helps.
