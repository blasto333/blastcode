"""Fetch only the three public, checksum-pinned inputs for the CPU reading adapter."""
import argparse
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "compact")]
import fit
import server

TOKENIZER_URL = ("https://huggingface.co/Qwen/Qwen2.5-Coder-1.5B-Instruct/"
                 "resolve/2e1fd397ee46e1388853d2af2c993145b0f1098a/")
SIZES = {"tokenizer.json": 7_031_645, "tokenizer_config.json": 7_305}


def fetch(output):
    spec = server.MODELS["qwen05"]
    if spec["sha256"] != fit.WEIGHTS or fit.TOKENIZER.keys() != SIZES.keys():
        raise ValueError("The training and download manifests disagree")
    fit.export_pool.check_links(output)
    output.mkdir(exist_ok=False)
    tokenizer = output / "tokenizer"
    tokenizer.mkdir()
    # Reuse the benchmark's HTTPS-only downloader. It checks length and SHA-256
    # while streaming, without reading model credentials or proxy configuration.
    for name, size in SIZES.items():
        server._download(TOKENIZER_URL + name, tokenizer / name, size, fit.TOKENIZER[name])
    url = f"https://huggingface.co/{spec['repo']}/resolve/{spec['commit']}/{spec['file']}?download=true"
    server._download(url, output / "qwen05.gguf", spec["bytes"], fit.WEIGHTS)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New directory for weights and tokenizer files")
    fetch(parser.parse_args().output)
