"""Check the public training downloads without a model, network or credentials."""
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fetch


class PublicInputs(unittest.TestCase):
    def test_only_pinned_training_files(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(fetch.server, "_download") as get:
            out = Path(tmp) / "inputs"
            fetch.fetch(out)
            self.assertEqual(get.call_count, 3)
            a, b, c = [call.args for call in get.call_args_list]
            for request, name, size in ((a, "tokenizer.json", 7_031_645),
                                        (b, "tokenizer_config.json", 7_305)):
                self.assertEqual(request, (fetch.TOKENIZER_URL + name, out / "tokenizer" / name,
                                           size, fetch.fit.TOKENIZER[name]))
            self.assertEqual(c, ("https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF/"
                                 "resolve/ebb2015119c907b064c512bf053e945850b5875f/"
                                 "qwen2.5-coder-0.5b-instruct-q4_k_m.gguf?download=true",
                                 out / "qwen05.gguf", 491_400_064, fetch.fit.WEIGHTS))

    def test_no_overwrite_or_mismatch(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(fetch.server, "_download") as get:
            with self.assertRaises(FileExistsError):
                fetch.fetch(Path(tmp))
            with patch.object(fetch.fit, "WEIGHTS", "0" * 64), self.assertRaises(ValueError):
                fetch.fetch(Path(tmp) / "inputs")
            get.assert_not_called()

    def test_stop_at_first_failed_download(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(fetch.server, "_download",
                                                               side_effect=ValueError) as get:
            with self.assertRaises(ValueError):
                fetch.fetch(Path(tmp) / "inputs")
            get.assert_called_once()


if __name__ == "__main__":
    unittest.main()
