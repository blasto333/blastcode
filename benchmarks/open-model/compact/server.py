"""Run one pinned CPU model in a disposable directory on Linux x86-64."""
from contextlib import contextmanager
import hashlib
import http.client
import json
from pathlib import Path
import socket
import subprocess
import tarfile
import tempfile
import time
from urllib.request import HTTPRedirectHandler, ProxyHandler, build_opener

MODELS = json.loads(Path(__file__).with_name("models.json").read_bytes())
ARCHIVE = "https://github.com/ggml-org/llama.cpp/releases/download/b8076/llama-b8076-bin-ubuntu-x64.tar.gz"
SHA256 = "76ea35f22639c3bdf4524f0e1248d6bad0b2e758c0f898bc29611b9bdcc73e44"
HOST, PORT = "127.0.0.1", 18437


class _SecureRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        if not newurl.startswith("https://"):
            raise ValueError("Expected an HTTPS redirect")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def _download(url, path, size, sha256):
    # Public artifacts only. Ignore proxy settings and never send a token.
    opener = build_opener(ProxyHandler({}), _SecureRedirect())
    digest = hashlib.sha256()
    remaining = size
    deadline = time.monotonic() + 900
    with opener.open(url, timeout=60) as src, path.open("xb") as dest:
        while chunk := src.read(min(1024 * 1024, remaining + 1)):
            if time.monotonic() > deadline:
                raise TimeoutError(f"Download timed out for {path.name}")
            remaining -= len(chunk)
            if remaining < 0:
                raise ValueError(f"Oversized download for {path.name}")
            digest.update(chunk)
            dest.write(chunk)
    if remaining or digest.hexdigest() != sha256:
        raise ValueError(f"Unexpected size or SHA-256 for {path.name}")


def _wait_ready(process):
    deadline = time.monotonic() + 180
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"llama-server exited during startup ({process.returncode})")
        conn = http.client.HTTPConnection(HOST, PORT, timeout=2)
        try:
            conn.request("GET", "/health")
            if conn.getresponse().status == 200:
                return
        except (OSError, http.client.HTTPException):
            pass  # The server may still be loading the model.
        finally:
            conn.close()
        time.sleep(0.5)
    raise TimeoutError("llama-server did not become ready")


@contextmanager
def running(model, *, threads=4, local_weights=None, adapter=None, local_archive=None):
    if threads not in (1, 4):
        raise ValueError("Expected one or four CPU threads")
    if model not in MODELS:
        raise ValueError("Unknown model")
    spec = MODELS[model]
    url = (f"https://huggingface.co/{spec['repo']}/resolve/{spec['commit']}/"
           f"{spec['file']}?download=true")
    with tempfile.TemporaryDirectory(prefix="blasto-model-") as directory:
        root = Path(directory)
        archive, weights = root / "llama.tgz", root / "model.gguf"
        if local_archive is None:
            _download(ARCHIVE, archive, 24_652_280, SHA256)
        else:
            archive = local_archive.resolve(strict=True)
            with archive.open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != SHA256:
                    raise ValueError("Incorrect local inference runtime")
        if local_weights is None:
            _download(url, weights, spec["bytes"], spec["sha256"])
        else:
            weights = local_weights.resolve(strict=True)
            with weights.open("rb") as stream:
                if (weights.stat().st_size != spec["bytes"]
                        or hashlib.file_digest(stream, "sha256").hexdigest() != spec["sha256"]):
                    raise ValueError("Incorrect local model")

        with tarfile.open(archive, "r:gz") as package:
            package.extractall(root, filter="data")
        binaries = root / "llama-b8076"
        command = [binaries / "llama-server", "-m", weights, "-c", "4096", "-np", "1",
                   "-t", str(threads), "-ngl", "0", "--host", HOST, "--port", str(PORT),
                   "--no-webui", "--alias", model]
        if adapter is not None:
            if model != "qwen05" or not adapter.is_file():
                raise ValueError("Expected a locally trained Qwen 0.5B adapter")
            command += ["--lora", adapter.resolve(strict=True)]
        # Refuse to send prompts to an existing listener on the study's port.
        with socket.socket() as probe:
            probe.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            probe.bind((HOST, PORT))
        process = subprocess.Popen(
            command, cwd=root, env={"HOME": directory, "LD_LIBRARY_PATH": str(binaries)},
            stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        try:
            _wait_ready(process)
            yield PORT
        finally:
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait(timeout=10)
