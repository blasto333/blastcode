"""Offline tests for the manual benchmark's server lifecycle."""
import hashlib
import io
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import Mock, patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import server


class Server(unittest.TestCase):
    def test_only_pinned_models(self):
        with patch.object(server, "_download") as download:
            for alias in ("--host", "../other.gguf", "qwen15 --port 9000"):
                with self.assertRaises(ValueError), server.running(alias):
                    self.fail("Accepted an unknown alias")
            download.assert_not_called()

    def test_download_integrity(self):
        digest = hashlib.sha256(b"data").hexdigest()
        with patch.object(server, "build_opener") as opener, tempfile.TemporaryDirectory() as tmp:
            for data in (b"da", b"more", b"data!", b"data"):
                path = Path(tmp) / data.decode()
                opener.return_value.open.return_value = io.BytesIO(data)
                if data == b"data":
                    server._download(server.ARCHIVE, path, 4, digest)
                    self.assertEqual(path.read_bytes(), data)
                else:
                    with self.assertRaises(ValueError):
                        server._download(server.ARCHIVE, path, 4, digest)
                    self.assertLessEqual(path.stat().st_size, 4)
        with self.assertRaises(ValueError):
            server._SecureRedirect().redirect_request(None, None, 302, "", {}, "http://example.org")

    def test_cleanup_on_error(self):
        with (patch.object(server, "_download") as download,
              patch.object(server.tarfile, "open") as archive,
              patch.object(server.socket, "socket") as socket,
              patch.object(server.subprocess, "Popen") as start,
              patch.object(server, "_wait_ready") as ready):
            process = start.return_value
            process.wait.side_effect = [subprocess.TimeoutExpired("server", 10), 0]
            with self.assertRaisesRegex(RuntimeError, "interrupted"):
                with server.running("qwen15") as port:
                    self.assertEqual(port, 18437)
                    raise RuntimeError("interrupted")
            ready.assert_called_once_with(process)
            process.terminate.assert_called_once()
            process.kill.assert_called_once()
            self.assertEqual(process.wait.call_count, 2)
            command, = start.call_args.args
            root = start.call_args.kwargs["cwd"]
            binaries = root / "llama-b8076"
            self.assertFalse(root.exists())
            self.assertEqual(start.call_args.kwargs["env"],
                             {"HOME": str(root), "LD_LIBRARY_PATH": str(binaries)})
            self.assertEqual(command, [binaries / "llama-server", "-m", root / "model.gguf",
                                       "-c", "4096", "-np", "1", "-t", "4", "-ngl", "0",
                                       "--host", "127.0.0.1", "--port", "18437", "--no-webui",
                                       "--alias", "qwen15"])
            probe = socket.return_value.__enter__.return_value
            probe.bind.assert_called_once_with(("127.0.0.1", port))
            package = archive.return_value.__enter__.return_value
            package.extractall.assert_called_once_with(root, filter="data")
            spec = server.MODELS["qwen15"]
            url = (f"https://huggingface.co/{spec['repo']}/resolve/{spec['commit']}/"
                   f"{spec['file']}?download=true")
            self.assertEqual(download.call_args.args,
                             (url, root / "model.gguf", spec["bytes"], spec["sha256"]))

    def test_checked_offline_weights_and_adapter(self):
        with (tempfile.TemporaryDirectory() as tmp,
              patch.object(server, "_download") as download,
              patch.object(server.tarfile, "open"),
              patch.object(server.socket, "socket"),
              patch.object(server.subprocess, "Popen") as start,
              patch.object(server, "_wait_ready")):
            model, archive, adapter = (Path(tmp) / name for name in ("model", "archive", "reader"))
            archive.write_bytes(b"archive")
            model.write_bytes(b"weights")
            adapter.write_bytes(b"adapter")
            opts = dict(local_weights=model, local_archive=archive, adapter=adapter)
            with self.assertRaisesRegex(ValueError, "runtime"), server.running("qwen05", **opts):
                self.fail("Accepted a different runtime")
            with patch.object(server, "SHA256", hashlib.sha256(b"archive").hexdigest()):
                with self.assertRaisesRegex(ValueError, "model"), server.running("qwen05", **opts):
                    self.fail("Accepted a different model")
                start.assert_not_called()
                with patch.dict(server.MODELS["qwen05"], bytes=7,
                                sha256=hashlib.sha256(b"weights").hexdigest()):
                    with server.running("qwen05", threads=1, **opts):
                        command, = start.call_args.args
                        self.assertEqual(command[command.index("-t") + 1], "1")
                        self.assertEqual(command[-2:], ["--lora", adapter.resolve()])
                        self.assertEqual(command[2], model.resolve())
                    with server.running("qwen05", **dict(opts, adapter=None)):
                        self.assertNotIn("--lora", start.call_args.args[0])
                download.assert_not_called()

    def test_health_check(self):
        process = Mock()
        process.poll.return_value = None
        with (patch.object(server.http.client, "HTTPConnection") as connect,
              patch.object(server.time, "sleep")):
            conn = connect.return_value
            conn.getresponse.side_effect = [Mock(status=503), Mock(status=200)]
            server._wait_ready(process)
            connect.assert_called_with("127.0.0.1", 18437, timeout=2)
            conn.request.assert_called_with("GET", "/health")
            self.assertEqual(conn.close.call_count, 2)

    def test_failed_startup(self):
        process = Mock()
        process.poll.return_value = 1
        with self.assertRaises(RuntimeError):
            server._wait_ready(process)


if __name__ == "__main__":
    unittest.main()
