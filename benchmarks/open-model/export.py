"""Convert a Qwen2.5-Coder-1.5B-Instruct PEFT adapter for llama.cpp b8076.

Usage: python export.py ADAPTER_DIR OUTPUT.gguf
Requires gguf==0.17.1, numpy and safetensors.
"""
import argparse
import json
from pathlib import Path
import re

import gguf
import numpy as np
from safetensors import deserialize


KEY = re.compile(r"base_model\.model\.model\.layers\.(\d+)\.self_attn\.([qv])_proj\.lora_([AB])\.weight")


def weights(tensor):
    # Handle PEFT's usual float32 and optional bfloat16 without PyTorch.
    dtype, data = tensor["dtype"], tensor["data"]
    if dtype == "BF16":
        bits = np.frombuffer(data, dtype="<u2").astype(np.uint32)
        values = (bits << 16).view(np.float32)
    elif dtype in ("F16", "F32"):
        values = np.frombuffer(data, dtype={"F16": "<f2", "F32": "<f4"}[dtype]).astype(np.float32)
    else:
        raise ValueError(f"Unsupported tensor type {dtype}")
    if not np.isfinite(values).all():
        raise ValueError("Adapter contains a nonfinite value")
    return values.reshape(tensor["shape"])


def export(directory, output):
    config = json.loads((directory / "adapter_config.json").read_text(encoding="utf-8"))
    if (config["peft_type"] != "LORA" or config["r"] != 8 or config["lora_alpha"] != 16
            or set(config["target_modules"]) != {"q_proj", "v_proj"}
            or config.get("bias", "none") != "none"
            or any(config.get(key) for key in ("use_rslora", "use_dora", "fan_in_fan_out",
                                               "rank_pattern", "alpha_pattern", "modules_to_save",
                                               "lora_bias", "alora_invocation_tokens"))):
        raise ValueError("Expected a standard rank 8, alpha 16 query and value adapter")
    if output.exists():
        raise FileExistsError(output)
    writer = gguf.GGUFWriter(output, arch="qwen2")
    writer.add_type(gguf.GGUFType.ADAPTER)
    writer.add_string(gguf.Keys.Adapter.TYPE, "lora")
    writer.add_float32(gguf.Keys.Adapter.LORA_ALPHA, 16.0)
    seen = set()
    for name, tensor in sorted(deserialize((directory / "adapter_model.safetensors").read_bytes())):
        match = KEY.fullmatch(name)
        if not match:
            raise ValueError(f"Unsupported tensor {name}")
        layer, proj, part = match.groups()
        expected = (8, 1536) if part == "A" else (1536 if proj == "q" else 256, 8)
        if int(layer) >= 28 or tuple(tensor["shape"]) != expected:
            raise ValueError(f"Unexpected layer or shape for {name}")
        seen.add((layer, proj, part))
        # Qwen2ForCausalLM keeps the PEFT matrix layout for both projections.
        writer.add_tensor(f"blk.{layer}.attn_{proj}.weight.lora_{part.lower()}", weights(tensor))
    layers = {layer for layer, _, _ in seen}
    if not layers or len(seen) != 4 * len(layers):
        raise ValueError("Every adapted layer needs both A and B for query and value")
    try:
        writer.write_header_to_file()
        writer.write_kv_data_to_file()
        writer.write_tensors_to_file()
    finally:
        writer.close()
    print(f"Wrote {len(seen)} adapter tensors across {len(layers)} layers to {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    export(args.directory, args.output)
