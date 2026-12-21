"""In-memory regressions for Linux cart instruction inspection. No program execution."""

from pathlib import Path
import runpy
import struct
import unittest

M = runpy.run_path(str(Path(__file__).with_name("machine.py")))

# Two short extracts of the reviewed release build. Deliberately omit other
# code, including the input parser's own multiplications. The full surrounding
# code fingerprint is checked by check.py against the freshly built program.
BLOCK = """89d8 41f7e6 0f8019020000 8944244c 488d44244c 4889442478
488d05b7c70300 4889842480000000 488d0598bf0400 4889442410
48c744241802000000 48c744243000000000 488d442478 4889442420
48c744242801000000 488d7c2410 ff15bbeb0400"""
FAIL = "488d3d74bd0400 ff15c6e80400 0f0b"

# Synthetic file positions deliberately differ from the virtual addresses.
META = """cart: file format elf64-x86-64
architecture: i386:x86-64, flags 0x00000150:
 1 .text 3e000 7000 7000 0 2**4
 2 .data.rel.ro 80 53de8 53de8 40000 2**3
 3 .got 800 56780 56780 40100 2**3
 4 .rodata 100 45000 45000 40900 2**4
7e49 l F .text 64 blasto_main::main
44620 g F .text 14 core::fmt::num::imp::<impl core::fmt::Display for u32>::fmt
76e0 g F .text 37 core::panicking::panic_const::panic_const_mul_overflow
25140 g F .text e8 std::io::stdio::_print
53de8 R_X86_64_RELATIVE *ABS*+0x45000
53e20 R_X86_64_RELATIVE *ABS*+0x4502a
56940 R_X86_64_RELATIVE *ABS*+0x76e0
56a68 R_X86_64_RELATIVE *ABS*+0x25140
"""


def snippet(start, encoded):
    words = {}
    for part in encoded.split():
        words[start] = bytes.fromhex(part)
        start += len(words[start])
    return words


class CartMachine(unittest.TestCase):
    def setUp(self):
        self.words = {**snippet(0x7e49, BLOCK), **snippet(0x806d, FAIL)}
        self.data = bytearray(0x40a00)
        for pc, raw in self.words.items():
            self.data[pc - 0x7000:pc - 0x7000 + len(raw)] = raw
        struct.pack_into("<QQII", self.data, 0x40000, 0x45000, 8, 5, 1)
        struct.pack_into("<4Q", self.data, 0x40028, 1, 0, 0x4502a, 1)
        self.data[0x40900:0x40908] = b"input.rs"
        self.data[0x4092a] = 10

    def check(self, words=None, metadata=META):
        return M["inspect_block"](M["Image"](self.data, metadata), words or self.words)

    def test_low_word_and_overflow_path(self):
        self.assertEqual(self.check(), 0x7e4b)

    def test_wrong_operand_signed_multiply_and_inverted_branch(self):
        for pc, value in [(0x7e49, "89c8"), (0x7e4b, "41f7ee"), (0x7e4b, "41f7e7"),
                          (0x7e4e, "0f8119020000"), (0x7e4e, "0f801a020000"),
                          (0x7e54, "8954244c"), (0x7e58, "488d442448"),
                          (0x7e62, "488d05b8c70300"), (0x7e8f, "488d442470"),
                          (0x7ea2, "488d7c2418"), (0x807a, "9090")]:
            with self.subTest(pc=pc, value=value), self.assertRaises(SystemExit):
                self.check({**self.words, pc: bytes.fromhex(value)})

    def test_missing_or_duplicate_instruction(self):
        for pc in self.words:
            with self.subTest(pc=pc), self.assertRaises(SystemExit):
                self.check({p: raw for p, raw in self.words.items() if p != pc})
        with self.assertRaises(SystemExit):
            self.check({**self.words, 0x8100: bytes.fromhex("41f7e6")})

    def test_symbols_and_relocations(self):
        for old, new in [("elf64-x86-64", "elf32-i386"), ("mul_overflow", "add_overflow"),
                         ("*ABS*+0x76e0", "*ABS*+0x25140"), ("*ABS*+0x25140", "*ABS*+0x76e0"),
                         ("Display for u32", "Display for i32"), ("56940", "56938"),
                         ("R_X86_64_RELATIVE", "R_X86_64_64"), (".got", ".data")]:
            with self.subTest(old=old), self.assertRaises(SystemExit):
                self.check(metadata=META.replace(old, new))
        for duplicate in ["56a68 R_X86_64_RELATIVE *ABS*+0x25140", "25140 g F .text e8 " + M["PRINT"]]:
            with self.subTest(duplicate=duplicate), self.assertRaises(SystemExit):
                self.check(metadata=META + duplicate + "\n")

    def test_wrong_format_and_panic_location(self):
        for offset in (0x40010, 0x40014, 0x40030, 0x40040, 0x40900, 0x4092a):
            self.data[offset] ^= 1
            with self.subTest(offset=offset), self.assertRaises(SystemExit):
                self.check()
            self.data[offset] ^= 1

    def test_instruction_boundaries_match_the_file(self):
        words = snippet(0x7e49, BLOCK)
        listing = [f" {pc:x}:\t{raw.hex(' ')} \tdecoded" for pc, raw in words.items()]
        image = M["Image"](self.data, META)
        self.assertEqual(M["instructions"](image, "\n".join(listing)), words)
        for altered in (listing[:-1], listing[1:], list(reversed(listing)), listing + listing):
            with self.assertRaises(SystemExit):
                M["instructions"](image, "\n".join(altered))
        self.data[0xe49] ^= 1
        with self.assertRaises(SystemExit):
            M["instructions"](image, "\n".join(listing))

    def test_surrounding_operands_are_preserved(self):
        shape = M["shape"]
        original = shape(snippet(0x100, "89c3 ff1511111111 41f7e6 0f8019020000"))
        self.assertEqual(shape(snippet(0x200, "89c3 ff1522222222 41f7e6 0f8019020000")), original)
        for changed in ("89cb ff1511111111 41f7e6 0f8019020000",
                        "89c3 ffc3 ff1511111111 41f7e6 0f8019020000",
                        "89c3 ff1511111111 41f7e6 0f8018020000"):
            self.assertNotEqual(shape(snippet(0x100, changed)), original)

    def test_input_calls_cannot_be_redirected(self):
        metadata = META + """293d0 g F .text 181 std::panicking::take_hook
8720 g F .text 5 __rustc::__rust_alloc
291d0 g F .text 1f5 std::panicking::set_hook
83e0 l F .text 310 blasto_main::blasto_operator_hook::{{closure}}
56800 R_X86_64_RELATIVE *ABS*+0x293d0
56808 R_X86_64_RELATIVE *ABS*+0x8720
56810 R_X86_64_RELATIVE *ABS*+0x291d0
53e50 R_X86_64_RELATIVE *ABS*+0x83e0
53e58 R_X86_64_RELATIVE *ABS*+0x83e0
23550 g F .text 239 std::env::args_os
8120 g F .text 5 __rustc::__rust_dealloc
428b0 g F .text 208 core::str::converts::from_utf8
56f78 R_X86_64_RELATIVE *ABS*+0x23550
56d08 R_X86_64_RELATIVE *ABS*+0x428b0
56ce8 R_X86_64_RELATIVE *ABS*+0x8120
"""
        words = {0x7a60: bytes.fromhex("ff159aed0400"), 0x7a80: bytes.fromhex("ff1582ed0400"),
                 0x7a90: bytes.fromhex("488d3599c30400"), 0x7aa0: bytes.fromhex("ff156aed0400"),
                 0x7b36: bytes.fromhex("ff153cf40400"), 0x7b70: bytes.fromhex("4c8d25a9050000"),
                 0x7be5: bytes.fromhex("ff151df10400"), 0x7cd2: bytes.fromhex("ff1510f00400"),
                 0x7d2b: bytes.fromhex("ff15d7ef0400"), 0x7e16: bytes.fromhex("ff15ccee0400")}
        image = M["Image"](self.data, metadata)
        check = M["check_input_calls"]
        check(image, words, 0x7e4b)
        with self.assertRaisesRegex(SystemExit, "Unexpected panic hook"):
            check(M["Image"](self.data, metadata.replace("*ABS*+0x83e0", "*ABS*+0x8120")), words, 0x7e4b)
        for pc, raw in words.items():
            replacement = {**words, pc: raw[:-4] + bytes(4)}
            self.assertEqual(M["shape"](words), M["shape"](replacement))
            with self.subTest(pc=pc), self.assertRaises(SystemExit):
                check(image, replacement, 0x7e4b)


if __name__ == "__main__":
    unittest.main()
