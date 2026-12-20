"""Local CPU experiment. Train on verified examples only, score on separate data."""
import argparse
import hashlib
import json
from pathlib import Path
import random
import time

from generate import INSTRUCTION, reading_prompt, bound_prompt


def messages(row, reading):
    if row["kind"] == "read":
        args, answer = row["cases"][0]
        question = (bound_prompt if reading else reading_prompt)(row["source"], args)
    else:
        assert row["kind"] == "write"
        question = INSTRUCTION + row["task"]
        answer = row["source"].strip()
    return [{"role": "user", "content": question}, {"role": "assistant", "content": answer}]


def focus_pairs(rows):
    # Keep related inputs together in the data split. Train on every case
    # with exactly the same public guide as the untuned comparison. Only the
    # fixed guide is shared. Do not load benchmark tasks, replies or cases.
    guide = (Path(__file__).resolve().parent / "evaluation/reading.txt").read_bytes()
    if hashlib.sha256(guide).hexdigest() != "15ea3910ce3ad11375861a1d0124c35281062d99f860bbfcffe50b2e05fb5416":
        raise ValueError("Reading guide differs from the verified trial")
    system = {"role": "system", "content": guide.decode()}
    for row in rows:
        for args, answer in row["cases"]:
            question = bound_prompt(row["source"], args)
            yield [system, {"role": "user", "content": question},
                   {"role": "assistant", "content": answer}]


def encode_pair(tokenizer, pair, *, focus=False):
    # The two examples in the frozen reading guide make the longest pair
    # 299 tokens with the pilot Qwen tokenizer. Never truncate an answer.
    limit = 320 if focus else 256
    prefix = tokenizer.apply_chat_template(pair[:-1], add_generation_prompt=True)
    tokens = tokenizer.apply_chat_template(pair, add_generation_prompt=False)
    if tokens[:len(prefix)] != prefix or not len(prefix) < len(tokens) <= limit:
        raise ValueError(f"Invalid answer boundary or context length (limit {limit} tokens)")
    return tokens, [-100] * len(prefix) + tokens[len(prefix):]


def main():
    from peft import LoraConfig, get_peft_model
    import torch
    from transformers import AutoModelForCausalLM, AutoTokenizer

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path)
    parser.add_argument("output", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--focus", action="store_true", help="Train on each case of the varied reading set")
    mode.add_argument("--text", action="store_true", help="Train the text writer")
    mode.add_argument("--reading", action="store_true", help="Train a separate output predictor")
    args = parser.parse_args()
    filename, digest = ("train.json", "d4b220c0f9597545925714b0d97846dd8826b1189536af7193a6835e1195dc58")
    if args.focus:
        filename, digest = ("focus-train.json", "6c14b64c6a63ed09eefadd010094351b3e136fcfc49fecb6f515d2f64b150824")
    if args.reading:
        filename, digest = ("read-train.json", "1d42567130943698826d2008e78695735a57ff77affbc78aeb3e440966aaad87")
    if args.text:
        filename, digest = ("text-train.json", "0a8595dd5bb18ccc57ff2af866843f817247e95d1741ce0298981cc1a13dbdf8")
    data = Path(__file__).with_name(filename).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("Training file differs from the verified pilot")
    torch.set_num_threads(4)
    torch.manual_seed(42)
    rng = random.Random(42)
    tokenizer = AutoTokenizer.from_pretrained(args.base, local_files_only=True)
    examples = []
    rows = json.loads(data)
    pairs = focus_pairs(rows) if args.focus else (messages(row, args.reading) for row in rows)
    for pair in pairs:
        examples.append(encode_pair(tokenizer, pair, focus=args.focus))
    args.output.mkdir(exist_ok=False)
    base = AutoModelForCausalLM.from_pretrained(
        args.base, dtype=torch.bfloat16, use_safetensors=True, local_files_only=True,
        attn_implementation="sdpa")
    base.config.use_cache = False
    config = LoraConfig(
        r=8, lora_alpha=16, lora_dropout=0, bias="none", target_modules=["q_proj", "v_proj"],
        layers_to_transform=list(range(20, 28)), task_type="CAUSAL_LM")
    model = get_peft_model(base, config)
    model.train()
    model.print_trainable_parameters()
    trainable = [p for p in model.parameters() if p.requires_grad]
    reader = args.reading or args.focus
    optimizer = torch.optim.AdamW(trainable, lr=0.0002 if reader or args.text else 0.0005, weight_decay=0)
    start = time.monotonic()
    for epoch in range(1 if reader else 2):
        rng.shuffle(examples)
        if args.focus:
            # Minimize padding on CPU, then randomize the order of batches.
            examples.sort(key=lambda pair: len(pair[0]))
        batches = [examples[i:i+4] for i in range(0, len(examples), 4)]
        if args.focus:
            rng.shuffle(batches)
        for step, batch in enumerate(batches, start=1):
            width = max(len(x) for x, _ in batch)
            ids = torch.full((len(batch), width), tokenizer.pad_token_id)
            labels = torch.full_like(ids, -100)
            mask = torch.zeros_like(ids)
            for j, (x, y) in enumerate(batch):
                ids[j, :len(x)] = torch.tensor(x)
                labels[j, :len(x)] = torch.tensor(y)
                mask[j, :len(x)] = 1
            optimizer.zero_grad(set_to_none=True)
            if args.focus:
                # Qwen predicts each answer token from its predecessor.
                # Skip the large vocabulary projection over the masked prefix.
                start_at = int((labels != -100).any(dim=0).nonzero()[0, 0]) - 1
                loss = model(input_ids=ids, attention_mask=mask, labels=labels[:, start_at:],
                             logits_to_keep=width - start_at).loss
            else:
                loss = model(input_ids=ids, attention_mask=mask, labels=labels).loss
            loss.backward()
            torch.nn.utils.clip_grad_norm_(trainable, 1.0, error_if_nonfinite=True)
            optimizer.step()
            print(epoch + 1, step, round(loss.item(), 4), round(time.monotonic() - start, 1), flush=True)
            del loss
    model.save_pretrained(args.output, safe_serialization=True, save_embedding_layers=False)


if __name__ == "__main__":
    main()
