"""Inspect one Linux x86-64 cart build with GNU objdump. Never run the file.

This is regression evidence for rustc 1.88.0's release layout. We trust the
ELF metadata, disassembler, loader, Rust ABI and named routines. There is no
machine semantics proof here. Review a changed layout before accepting it.
"""

import hashlib
import os
import re
import struct
import subprocess


MAIN = "blasto_main::main"
PANIC = "core::panicking::panic_const::panic_const_mul_overflow"
PRINT = "std::io::stdio::_print"
DISPLAY = "core::fmt::num::imp::<impl core::fmt::Display for u32>::fmt"

# Additional guard against bypasses or register changes elsewhere in main,
# including both decimal parsers. Ignore only external address displacements.
# Retain every local jump, register, constant and stack slot. The cart block
# and its external destinations receive separate checks below.
MAIN_SHAPE = "983884fafc84d06370cf5253abf14d606b8310d914082092e2616b4896805e09"


def require(ok, message):
    if not ok:
        raise SystemExit("Cart machine check failed. " + message)


def single(items, label):
    require(len(items) == 1, f"Expected one {label}.")
    return items[0]


class Image:
    def __init__(self, data, metadata):
        require("file format elf64-x86-64\narchitecture: i386:x86-64," in metadata,
                "Expected an x86-64 ELF file.")
        self.data = data
        self.metadata = metadata
        self.relocations = {}
        for address, kind, value in re.findall(
                r"^([0-9a-f]+)\s+(R_X86_64_\w+)\s+(\S+)", metadata, re.M):
            addr = int(address, 16)
            require(addr not in self.relocations, "Ambiguous dynamic relocation.")
            self.relocations[addr] = (kind, value)

    def function(self, name):
        rows = re.findall(r"^([0-9a-f]+)\s+[lg]\s+F\s+\.text\s+([0-9a-f]+)\s+"
                          + re.escape(name) + r"$", self.metadata, re.M)
        address, size = single(rows, f"function {name}")
        require(int(size, 16) > 0, f"Empty function {name}.")
        self.read(".text", int(address, 16), int(size, 16))
        return int(address, 16), int(size, 16)

    def read(self, section, address, length):
        rows = re.findall(r"^\s*\d+\s+" + re.escape(section)
                          + r"\s+([0-9a-f]+)\s+([0-9a-f]+)\s+[0-9a-f]+\s+([0-9a-f]+)\s+",
                          self.metadata, re.M)
        size, vma, offset = (int(x, 16) for x in single(rows, section))
        delta = address - vma
        require(0 <= delta and delta + length <= size and offset + size <= len(self.data),
                f"Unexpected address or size in {section}.")
        return self.data[offset + delta:offset + delta + length]

    def pointer(self, slot):
        kind, value = self.relocations.get(slot, ("", ""))
        require(kind == "R_X86_64_RELATIVE" and re.fullmatch(r"\*ABS\*\+0x[0-9a-f]+", value),
                "Expected a relative relocation.")
        return int(value.split("+")[1], 16)

    def call(self, slot, name):
        self.read(".got", slot, 8)
        require(self.pointer(slot) == self.function(name)[0], f"Expected a call to {name}.")


def instructions(image, listing):
    start, size = image.function(MAIN)
    code = image.read(".text", start, size)
    require(not any(start <= p < start + size for p in image.relocations),
            "Unexpected dynamic relocation inside main.")
    words = {}
    offset = 0
    for row in listing.splitlines():
        # GNU objdump -w prints one complete instruction per line.
        match = re.fullmatch(r"\s*([0-9a-f]+):\s+((?:[0-9a-f]{2} )+)\s+.+", row)
        if match:
            pc, raw = int(match[1], 16), bytes.fromhex(match[2])
            require(pc == start + offset and code[offset:offset + len(raw)] == raw,
                    "Disassembly does not match main.")
            words[pc] = raw
            offset += len(raw)
    require(offset == size, "Incomplete disassembly of main.")
    return words


def relative_target(pc, raw):
    return pc + len(raw) + int.from_bytes(raw[-4:], "little", signed=True)


def shape(words):
    normalized = bytearray()
    for raw in words.values():
        # call rel32, call *disp32(%rip), lea disp32(%rip),%reg
        if (raw[:1] == b"\xe8" or raw[:2] == b"\xff\x15"
                or raw[:3] in (b"\x48\x8d\x05", b"\x48\x8d\x35", b"\x48\x8d\x3d",
                               b"\x4c\x8d\x25", b"\x4c\x8d\x35")):
            raw = raw[:-4] + bytes(4)
        normalized.extend(raw)
    return hashlib.sha256(normalized).hexdigest()


def check_input_calls(image, words, mul):
    # Do not allow linker-specific addresses masked by shape() to redirect
    # earlier calls that provide inputs or preserve the operand registers.
    before = [(pc, raw) for pc, raw in words.items() if pc < mul]
    slots = [relative_target(pc, raw) for pc, raw in before if raw.startswith(b"\xff\x15")]
    free = "__rustc::__rust_dealloc"
    decode = "core::str::converts::from_utf8"
    operations = ["std::panicking::take_hook", "__rustc::__rust_alloc", "std::panicking::set_hook",
                  "std::env::args_os", decode, free, decode, free]
    require(len(slots) == len(operations), "Unexpected calls before the cart multiplication.")
    for slot, name in zip(slots, operations):
        image.call(slot, name)
    # The inlined hook setup loads its trait object's vtable into RSI.
    table = single([relative_target(pc, raw) for pc, raw in before
                    if raw.startswith(b"\x48\x8d\x35")], "panic hook table")
    image.read(".data.rel.ro", table, 48)
    hook = image.function("blasto_main::blasto_operator_hook::{{closure}}")[0]
    require(image.pointer(table + 32) == image.pointer(table + 40) == hook,
            "Unexpected panic hook.")
    dealloc = single([relative_target(pc, raw) for pc, raw in before
                      if raw.startswith(b"\x4c\x8d\x25")], "deallocator address")
    require(dealloc == image.function(free)[0], "Unexpected deallocator.")


def inspect_block(image, words):
    # The two digit parsers also multiply. The cart alone multiplies EAX
    # (price from EBX) by R14D (quantity), leaving the low word in EAX.
    mul = single([pc for pc, raw in words.items() if raw == bytes.fromhex("41 f7 e6")],
                 "unsigned mul %r14d")
    pc = mul - 2

    def expect(hex_bytes, purpose, relative=False):
        nonlocal pc
        opcode = bytes.fromhex(hex_bytes)
        raw = words.get(pc, b"")
        require(raw.startswith(opcode) and len(raw) == len(opcode) + (4 if relative else 0),
                f"Expected {purpose} at {pc:#x}.")
        dest = relative_target(pc, raw) if relative else None
        pc += len(raw)
        return dest

    expect("89 d8", "mov %ebx,%eax")
    expect("41 f7 e6", "unsigned mul %r14d")
    overflow = expect("0f 80", "jo immediately after mul", True)

    # Follow the stack slots in the reviewed println!("{}", value) call.
    expect("89 44 24 4c", "store low product at rsp+0x4c")
    expect("48 8d 44 24 4c", "address of low product")
    expect("48 89 44 24 78", "value pointer in the format argument")
    formatter = expect("48 8d 05", "address of u32 formatter", True)
    require(formatter == image.function(DISPLAY)[0], "Wrong product formatter.")
    expect("48 89 84 24 80 00 00 00", "formatter next to the value pointer")
    pieces = expect("48 8d 05", "address of format pieces", True)
    expect("48 89 44 24 10", "format pieces in the print arguments")
    expect("48 c7 44 24 18 02 00 00 00", "two pieces")
    expect("48 c7 44 24 30 00 00 00 00", "default formatting")
    expect("48 8d 44 24 78", "address of format argument")
    expect("48 89 44 24 20", "format argument pointer in the print arguments")
    expect("48 c7 44 24 28 01 00 00 00", "one format argument")
    expect("48 8d 7c 24 10", "address of print arguments in RDI")
    image.call(expect("ff 15", "print call", True), PRINT)

    # Two Rust string slices, the empty prefix and a single newline.
    _, prefix_len, _, suffix_len = struct.unpack("<4Q", image.read(".data.rel.ro", pieces, 32))
    require((prefix_len, suffix_len) == (0, 1)
            and all(p == pieces + 16 or not pieces <= p < pieces + 32 for p in image.relocations)
            and image.read(".rodata", image.pointer(pieces + 16), 1) == b"\n",
            "Unexpected print format.")

    pc = overflow
    location = expect("48 8d 3d", "panic location in RDI", True)
    # Rust's source location identifies the helper, not either decimal parser.
    _, length, line, column = struct.unpack("<QQII", image.read(".data.rel.ro", location, 24))
    require((length, line, column) == (8, 5, 1)
            and image.read(".rodata", image.pointer(location), length) == b"input.rs",
            "Expected the multiply panic at input.rs line 5, column 1.")
    image.call(expect("ff 15", "overflow call", True), PANIC)
    expect("0f 0b", "trap if the panic handler returns")
    return mul


def check_machine(binary):
    """Accept only the reviewed native runtime-input cart. No WASI inspection."""
    path = binary.resolve(strict=True)

    def dump(*options):
        return subprocess.check_output(["objdump", "-wC", *options, path],
                                       env=dict(os.environ, LC_ALL="C"), text=True, timeout=30)

    image = Image(path.read_bytes(), dump("-fhtR"))
    words = instructions(image, dump("--disassemble=" + MAIN))
    mul = inspect_block(image, words)
    check_input_calls(image, words, mul)
    require(shape(words) == MAIN_SHAPE, "Review changes to the surrounding main instructions.")
    print("Linux x86-64 cart inspection matched unsigned mul, the overflow jump and u32 print path.")
