"""Train one small CPU adapter offline from the frozen multiline practice set."""
import argparse
import hashlib
import json
import mmap
import os
from pathlib import Path
import random
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT), str(ROOT / "training-v2")]
import export_pool
from generate import bound_prompt


# Pin the TypeScript-style training inventory at 0f5a573. New practice batches need a new trial.
FILES = (
    "train.json", "read-train.json", "text-train.json", "focus-train.json",
    "training-v2/helpers/decisions.json", "training-v2/helpers/namespaces.json",
    "training-v2/helpers/pure.json", "training-v2/helpers/text.json",
    "training-v2/loops/read-train.json", "training-v2/mixed/programs.json",
    *(f"training-v2/generated/train_{name}.json" for name in
      ("books", "bus", "clocks", "groups", "laps", "pencils", "shelf", "tiles")),
)
DATA = "22c7171a1a535486e5227166e6db69d9f1aee87802b5b4a0399576ef217acaeb"
GUIDE = "8ce60c560564c8ee1d0a21f2ba946d4ce647072badb57b2f63e7384aad461ed5"
WEIGHTS = "1d9614638d18024d0fbb36575a15f1302a3adf044df10345688ec4f6e1c4ff32"
TOKENIZER = {
    "tokenizer.json": "c0382117ea329cdf097041132f6d735924b697924d6f6fc3945713e96ce87539",
    "tokenizer_config.json": "959e7f1d9a1b7641a6d6ce05ca97b75c7894fcb66cbe5a040406458fb1128ee4",
}


def verify(path, digest):
    with path.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != digest:
            raise ValueError(f"Unexpected SHA-256 for {path.name}")


def practice():
    for name in FILES:
        path = ROOT / name
        export_pool.check_links(path)
        for item in json.loads(path.read_bytes(), object_pairs_hook=export_pool.unique):
            yield name, export_pool.normalize(item, name)


def select(records):
    """First multiline case in file order, once per program."""
    for name, row in records:
        for index, (args, output) in enumerate(row["cases"]):
            if "\n" in output:
                yield [name, row["id"], index, bound_prompt(row["source"], args), output]
                break


def pairs():
    guide = ROOT / "evaluation/focus.txt"
    verify(guide, GUIDE)
    system = {"role": "system", "content": guide.read_bytes().decode()}
    rows = list(select(practice()))
    raw = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode()
    if hashlib.sha256(raw).hexdigest() != DATA:
        raise ValueError("Training prompts or answers changed")
    for _, _, _, question, answer in rows:
        yield [system, {"role": "user", "content": question},
               {"role": "assistant", "content": answer}]


def encode(tokenizer, pair):
    prefix = tokenizer.apply_chat_template(pair[:-1], add_generation_prompt=True)
    tokens = tokenizer.apply_chat_template(pair, add_generation_prompt=False)
    if tokens[:len(prefix)] != prefix or not 0 < len(prefix) < len(tokens) <= 512:
        raise ValueError("Invalid answer boundary or context length")
    return tokens, [-100] * len(prefix) + tokens[len(prefix):]


def load_tokenizer(directory):
    from transformers import AutoTokenizer

    # No other local overrides, templates or custom code from the supplied folder.
    with tempfile.TemporaryDirectory() as tmp:
        for name, digest in TOKENIZER.items():
            path = Path(tmp) / name
            path.write_bytes((directory / name).read_bytes())
            verify(path, digest)
        return AutoTokenizer.from_pretrained(tmp, local_files_only=True, trust_remote_code=False)


def load(path):
    """Expand this Q4_K_M checkpoint into frozen BF16 weights, 1,024 rows at a time."""
    import gguf
    import torch
    from accelerate import init_empty_weights
    from transformers import AutoModelForCausalLM, Qwen2Config
    from transformers.modeling_gguf_pytorch_utils import get_gguf_hf_weights_map

    verify(path, WEIGHTS)
    # From the pinned GGUF. This file has a separate output head.
    config = Qwen2Config(
        vocab_size=151936, hidden_size=896, intermediate_size=4864, num_hidden_layers=24,
        num_attention_heads=14, num_key_value_heads=2, rms_norm_eps=1e-6, rope_theta=1000000.0,
        max_position_embeddings=32768, bos_token_id=151643, eos_token_id=151645,
        pad_token_id=151643, use_cache=False, tie_word_embeddings=False)
    with init_empty_weights():
        model = AutoModelForCausalLM.from_config(config, dtype=torch.bfloat16,
                                                 attn_implementation="sdpa")
    names = get_gguf_hf_weights_map(model)
    weights = dict(model.named_parameters())
    reader = gguf.GGUFReader(path)
    for tensor in reader.tensors:
        name = names[tensor.name]
        module, attr = name.rsplit(".", 1)
        param = weights.pop(name)
        if tuple(param.shape) != tuple(tensor.shape[::-1]):
            raise ValueError(f"Unexpected shape for {name}")
        value = torch.empty(param.shape, dtype=torch.bfloat16, device="cpu")
        for start in range(0, value.shape[0], 1024):
            part = slice(start, start + 1024)
            chunk = gguf.dequantize(tensor.data[part], tensor.tensor_type)
            value[part].copy_(torch.from_numpy(chunk.copy()))
        setattr(model.get_submodule(module), attr, torch.nn.Parameter(value, requires_grad=False))
        reader.data._mmap.madvise(mmap.MADV_DONTNEED)
    if weights:
        raise ValueError("Incomplete model")
    return model


def batches(examples):
    rng = random.Random(42)
    ordered = list(examples)
    rng.shuffle(ordered)
    ordered.sort(key=lambda pair: len(pair[0]))
    groups = [ordered[i:i + 4] for i in range(0, len(ordered), 4)]
    rng.shuffle(groups)
    return groups


def train(base, examples, pad_token, output):
    import torch
    from peft import LoraConfig, get_peft_model

    config = LoraConfig(r=8, lora_alpha=16, lora_dropout=0, bias="none",
                        target_modules=["q_proj", "v_proj"],
                        layers_to_transform=list(range(16, 24)), task_type="CAUSAL_LM")
    model = get_peft_model(base, config).train()
    trainable = [p for p in model.parameters() if p.requires_grad]
    if sum(p.numel() for p in trainable) != 180224:
        raise ValueError("Unexpected trainable parameter count")
    model.print_trainable_parameters()
    optimizer = torch.optim.AdamW(trainable, lr=0.0002, weight_decay=0)
    start = time.monotonic()
    for step, batch in enumerate(batches(examples), 1):
        width = max(len(tokens) for tokens, _ in batch)
        ids = torch.full((len(batch), width), pad_token)
        labels = torch.full_like(ids, -100)
        mask = torch.zeros_like(ids)
        for j, (tokens, targets) in enumerate(batch):
            ids[j, :len(tokens)] = torch.tensor(tokens)
            labels[j, :len(tokens)] = torch.tensor(targets)
            mask[j, :len(tokens)] = 1
        optimizer.zero_grad(set_to_none=True)
        # Predict the first answer token from the last token in the prompt.
        offset = int((labels != -100).any(dim=0).nonzero()[0, 0]) - 1
        loss = model(input_ids=ids, attention_mask=mask, labels=labels[:, offset:],
                     logits_to_keep=width - offset).loss
        loss.backward()
        torch.nn.utils.clip_grad_norm_(trainable, 1.0, error_if_nonfinite=True)
        optimizer.step()
        print(step, round(loss.item(), 5), round(time.monotonic() - start, 1), flush=True)
        del loss
    output.mkdir(exist_ok=False)
    model.save_pretrained(output, safe_serialization=True, save_embedding_layers=False)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("weights", type=Path)
    parser.add_argument("tokenizer", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    if args.output.exists() or args.output.is_symlink():
        parser.error("Choose a new output directory")
    os.environ.update(HF_HUB_OFFLINE="1", TOKENIZERS_PARALLELISM="false")
    import torch

    torch.set_num_threads(4)
    torch.manual_seed(42)
    tokenizer = load_tokenizer(args.tokenizer)
    examples = [encode(tokenizer, pair) for pair in pairs()]
    print(f"{len(examples)} pairs, {sum(len(x) for x, _ in examples)} tokens, "
          f"longest {max(len(x) for x, _ in examples)} tokens, digest {DATA}", flush=True)
    train(load(args.weights), examples, tokenizer.pad_token_id, args.output)


if __name__ == "__main__":
    main()
