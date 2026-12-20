"""Check offline training inputs without touching test questions or loading model weights."""
from collections import Counter
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest
from unittest import mock

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fit


class Practice(unittest.TestCase):
    def test_only_allowlisted_files_and_one_example_per_program(self):
        allowed = {path.relative_to(fit.ROOT).as_posix()
                   for _, path in fit.export_pool.inputs(fit.ROOT)}
        self.assertTrue(set(fit.FILES) <= allowed)
        inventory = list(fit.practice())
        self.assertEqual(len(inventory), 516)
        entries = list(fit.select(inventory))
        self.assertEqual(len(entries), 177)
        self.assertEqual(len({item[1] for item in entries}), 177)
        self.assertEqual(len({item[3] for item in entries}), 177)
        self.assertEqual(sum("loops/" in item[0] for item in entries), 31)
        self.assertEqual(sum("helpers/" in item[0] for item in entries), 7)
        pairs = list(fit.pairs())
        self.assertEqual(len(pairs), 177)
        guide = (fit.ROOT / "evaluation/focus.txt").read_text()
        for system, question, answer in pairs:
            self.assertEqual([system["role"], question["role"], answer["role"]],
                             ["system", "user", "assistant"])
            self.assertEqual(system["content"], guide)
            self.assertIn("function main(", question["content"])
            self.assertTrue(question["content"].endswith("Output:"))
            self.assertIn("\n", answer["content"])

    def test_first_multiline_ignores_writing_request_and_single_line(self):
        row = {"id": "demo", "source": "function main(n: i32): void {}", "task": "Never send this",
               "cases": [[["1"], "one"], [["2"], "a\nb"], [["3"], "c\nd"]]}
        other = dict(row, id="skip", cases=row["cases"][:1])
        selected = list(fit.select([("file", row), ("file", other)]))
        self.assertEqual(selected, [["file", "demo", 1, "function main(n: i32): void {}\nn = 2\nOutput:", "a\nb"]])

    def test_modified_training_prompts_fail_before_use(self):
        with mock.patch.object(fit, "bound_prompt", return_value="changed"):
            with self.assertRaisesRegex(ValueError, "Training prompts or answers"):
                next(fit.pairs())

    def test_data_pins_and_guide(self):
        with self.assertRaisesRegex(ValueError, "SHA-256"):
            fit.verify(Path(__file__), fit.WEIGHTS)
        with mock.patch.object(fit, "GUIDE", "0" * 64):
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                next(fit.pairs())

    def test_token_boundary_is_exact_and_only_answers_contribute(self):
        tokenizer = mock.Mock()
        tokenizer.apply_chat_template.side_effect = [[1, 2], [1, 2, 3, 4]]
        self.assertEqual(fit.encode(tokenizer, ["guide", "question", "answer"]),
                         ([1, 2, 3, 4], [-100, -100, 3, 4]))
        self.assertEqual(tokenizer.apply_chat_template.call_args_list, [
            mock.call(["guide", "question"], add_generation_prompt=True),
            mock.call(["guide", "question", "answer"], add_generation_prompt=False),
        ])
        for bad in ([2, 3], [1], [1] * 513):
            tokenizer.apply_chat_template.side_effect = [[1], bad]
            with self.assertRaises(ValueError):
                fit.encode(tokenizer, ["question", "answer"])

    def test_reproducible_batches_use_every_example(self):
        items = [([x] * (1 + x % 8), x) for x in range(177)]
        groups = fit.batches(items)
        self.assertEqual(groups, fit.batches(items))
        self.assertEqual(Counter(map(len, groups)), {4: 44, 1: 1})
        self.assertEqual(sorted(x for batch in groups for _, x in batch), list(range(177)))

    def test_new_destination_required_before_importing_training_libraries(self):
        with TemporaryDirectory() as folder:
            result = subprocess.run([sys.executable, "-IB", HERE / "fit.py", "w", "t", folder],
                                    capture_output=True, text=True, timeout=15)
            self.assertEqual(result.returncode, 2)
            self.assertIn("new output directory", result.stderr)
            self.assertEqual(list(Path(folder).iterdir()), [])


@unittest.skipUnless(all(importlib.util.find_spec(name) for name in ("gguf", "numpy", "safetensors")),
                     "Export test needs the training environment")
class Export(unittest.TestCase):
    def test_shape_and_layer_guards_for_both_models(self):
        import numpy as np
        from safetensors.numpy import save_file
        import export

        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            config = dict(peft_type="LORA", r=8, lora_alpha=16, target_modules=["q_proj", "v_proj"])
            (root / "adapter_config.json").write_text(json.dumps(config))
            for small, depth, width, value in [(True, 24, 896, 128), (False, 28, 1536, 256)]:
                for layer in (depth - 1, depth):
                    state = {}
                    for proj, dim in [("q", width), ("v", value)]:
                        prefix = f"base_model.model.model.layers.{layer}.self_attn.{proj}_proj."
                        state[prefix + "lora_A.weight"] = np.zeros((8, width), dtype=np.float32)
                        state[prefix + "lora_B.weight"] = np.zeros((dim, 8), dtype=np.float32)
                    save_file(state, root / "adapter_model.safetensors")
                    out = root / f"trial-{layer}.gguf"
                    with self.assertRaises(ValueError):
                        export.export(root, out, small=not small)
                    if layer == depth:
                        with self.assertRaises(ValueError):
                            export.export(root, out, small=small)
                        continue
                    if small:
                        export.export(root, out, small=True)
                    else:
                        export.export(root, out)
                    self.assertEqual(out.read_bytes()[:4], b"GGUF")
                    with self.assertRaises(FileExistsError):
                        export.export(root, out, small=small)


if __name__ == "__main__":
    unittest.main()
