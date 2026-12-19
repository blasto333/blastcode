"""Run reviewed, compiler-produced Linux x86-64 programs. Never run arbitrary binaries.

Requires unprivileged user and network namespaces, libseccomp 2.5+, glibc and
Node 22.2+. Use a disposable offline machine and a single-threaded scoring process.
"""
import ctypes as c
import errno
from functools import cache
from multiprocessing.util import Finalize
import os
from pathlib import Path
import platform
import resource
import shutil
import subprocess
import tempfile

WASI = Path(__file__).resolve().parents[3] / "tests/wasi.mjs"
MAX_OUTPUT = 65536


class _Comparison(c.Structure):
    """struct scmp_arg_cmp in libseccomp."""
    _fields_ = [("arg", c.c_uint), ("op", c.c_int),
                ("mask", c.c_uint64), ("value", c.c_uint64)]


@cache
def _runtime(wasm):
    """Copy only trusted dependencies. Never ask ldd to inspect model artifacts."""
    template = tempfile.TemporaryDirectory()
    # Pool workers can exit without running ordinary Python finalizers.
    Finalize(None, template.cleanup, exitpriority=0)
    root = Path(template.name)
    node = shutil.which("node")
    if wasm:
        shutil.copy(node, root / "node")
        shutil.copy(WASI, root / "wasi.mjs")
    # Node also links the libc and libgcc_s needed by native Rust programs.
    deps = subprocess.check_output(["ldd", node], text=True, env={"PATH": os.defpath})
    for path in deps.split():
        if path.startswith("/") and (wasm or Path(path).name in {
            "libc.so.6", "libgcc_s.so.1", "ld-linux-x86-64.so.2"
        }):
            dest = root / path.lstrip("/")
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(path, dest)
    return template


def _sandbox(wasm):
    """Called after chdir in the child, before execve. No fallback on failure."""
    libc = c.CDLL(None)
    sec = c.CDLL("libseccomp.so.2")
    if libc.unshare(0x10000000 | 0x40000000) != 0:  # CLONE_NEWUSER | CLONE_NEWNET
        raise RuntimeError("cannot create user and network namespaces")
    os.chroot(".")
    os.chdir("/")
    for key, cap in [
        (resource.RLIMIT_FSIZE, MAX_OUTPUT), (resource.RLIMIT_CPU, 3),
        (resource.RLIMIT_CORE, 0), (resource.RLIMIT_NOFILE, 64),
        (resource.RLIMIT_AS, (2048 if wasm else 256) << 20),
    ]:
        resource.setrlimit(key, (cap, cap))

    # Default deny. No sockets, IPC, ptrace, process creation or file changes.
    deny = 0x00050000  # SCMP_ACT_ERRNO
    allow = 0x7fff0000
    sec.seccomp_init.restype = c.c_void_p
    ctx = c.c_void_p(sec.seccomp_init(deny | errno.EPERM))
    if not ctx:
        raise RuntimeError("cannot create seccomp filter")

    def rule(name, action=allow, mask=None, index=0, value=0):
        number = sec.seccomp_syscall_resolve_name(name.encode())
        # SCMP_CMP_MASKED_EQ on open flags or clone flags.
        args = _Comparison(index, 7, mask or 0, value)
        if number < 0 or sec.seccomp_rule_add_array(
                ctx, action, number, int(mask is not None), c.byref(args)) != 0:
            raise RuntimeError(f"cannot constrain {name}")

    for name in """
        execve exit exit_group arch_prctl set_tid_address set_robust_list rseq
        read write readv writev pread64 close close_range lseek fstat newfstatat
        access statx readlink readlinkat getcwd fcntl dup dup2 dup3 ioctl
        brk mmap mprotect munmap mremap madvise futex sched_getaffinity sched_yield
        sched_getparam sched_getscheduler
        getpid gettid getuid geteuid getgid getegid getrandom uname prlimit64
        clock_gettime clock_getres gettimeofday getrusage nanosleep clock_nanosleep
        rt_sigaction rt_sigprocmask rt_sigreturn sigaltstack poll ppoll
        pipe2 eventfd2 epoll_create1 epoll_ctl epoll_wait epoll_pwait
    """.split():
        rule(name)
    rule("openat", mask=os.O_ACCMODE | os.O_CREAT | os.O_TRUNC, index=2)
    if wasm:
        # Let pthreads fall back to clone(CLONE_THREAD | ...) for Node workers.
        rule("clone3", deny | errno.ENOSYS)
        rule("clone", mask=0x10000, value=0x10000)
    if sec.seccomp_load(ctx) != 0:
        raise RuntimeError("cannot install seccomp filter")


def run(argv, cwd):
    """Match subprocess.run with capture_output=True. TimeoutExpired propagates."""
    if platform.system() != "Linux" or platform.machine() != "x86_64":
        raise RuntimeError("the isolated scorer needs Linux x86-64")
    wasm = argv[0] == "node"
    command = ["/program"]
    if wasm:
        if argv[1] != "--no-warnings" or Path(argv[2]).resolve() != WASI:
            raise ValueError("expected tests/wasi.mjs")
        command = ["/node", "--no-warnings", "--disable-wasm-trap-handler",
                   "/wasi.mjs", "/program"]
        argv = argv[3:]
    path = (Path(cwd) / argv[0]).resolve()
    if path.parent != Path(cwd).resolve() or not path.is_file():
        raise ValueError("expected a local build artifact")
    with tempfile.TemporaryDirectory() as root, tempfile.TemporaryFile() as out, \
            tempfile.TemporaryFile() as err:
        shutil.copytree(_runtime(wasm).name, root, dirs_exist_ok=True, copy_function=os.link)
        shutil.copy(path, Path(root) / "program")
        result = subprocess.run(
            [*command, *argv[1:]], cwd=root, env={}, stdin=subprocess.DEVNULL,
            stdout=out, stderr=err, timeout=6, preexec_fn=lambda: _sandbox(wasm))
        out.seek(0)
        err.seek(0)
        result.stdout, result.stderr = out.read(), err.read()
        if max(len(result.stdout), len(result.stderr)) >= MAX_OUTPUT:
            result.returncode = 1
        return result


if __name__ == "__main__":
    import socket

    # Exercise the same pre-exec restrictions without any model output.
    with tempfile.TemporaryDirectory() as scratch:
        marker = Path(scratch) / "outside"
        marker.touch()
        root = Path(scratch) / "inside"
        root.mkdir()
        for wasm in (False, True):
            if os.fork() == 0:
                try:
                    os.chdir(root)
                    _sandbox(wasm)
                    for operation, expected in [
                        (marker.read_bytes, errno.ENOENT),
                        (lambda: Path("/write").touch(), errno.EPERM),
                        (socket.socket, errno.EPERM),
                    ]:
                        try:
                            operation()
                        except OSError as error:
                            if error.errno == expected:
                                continue
                        os._exit(1)
                except BaseException:
                    os._exit(1)
                os._exit(0)
            if os.wait()[1] != 0:
                raise SystemExit("Isolation probe failed. Do not run generated programs.")
    print("Native and WASI policies blocked host reads, writes and sockets.")
