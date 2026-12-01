"""Run a native program in a controlling PTY and wait for its terminal output."""

import contextlib
import errno
import os
import select
import struct
import time


@contextlib.contextmanager
def terminal(binary, work, args):
    import fcntl
    import pty
    import signal
    import termios

    def resize(fd, rows, columns):
        dimensions = struct.pack("HHHH", rows, columns, columns * 8, rows * 16)
        fcntl.ioctl(fd, termios.TIOCSWINSZ, dimensions)

    pid, fd = pty.fork()
    if pid == 0:
        os.chdir(work)
        os.environ["TERM"] = "xterm-kitty"
        resize(0, 34, 100)
        os.execv(binary, [str(binary), *args])
    stream = bytearray()

    def receive(predicate):
        deadline = time.monotonic() + 10
        while not predicate(stream):
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not select.select([fd], [], [], remaining)[0]:
                raise AssertionError("Timed out waiting for terminal output")
            data = os.read(fd, 131072)
            if not data:
                raise AssertionError("TUI exited before the expected frame")
            stream.extend(data)
        data = bytes(stream)
        stream.clear()
        return data

    try:
        yield (
            lambda keys: os.write(fd, keys),
            receive,
            lambda rows, cols: resize(fd, rows, cols),
        )
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            finished, status = os.waitpid(pid, os.WNOHANG)
            if finished:
                pid = 0
                if os.waitstatus_to_exitcode(status) != 0:
                    raise AssertionError(f"TUI exited with status {status}")
                break
            if select.select([fd], [], [], 0.02)[0]:
                try:
                    os.read(fd, 131072)
                except OSError as error:
                    if error.errno != errno.EIO:  # Linux signals terminal EOF with EIO.
                        raise
        if pid:
            raise AssertionError("TUI did not exit after saving")
    finally:
        # Release the master first. macOS can hold the exiting child in tty
        # teardown as long as the parent retains unread terminal output.
        os.close(fd)
        if pid:
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGTERM)
            os.waitpid(pid, 0)
