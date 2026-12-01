"""Native preview journey. Set SCHEMAUI_BIN to a full-featured CLI executable."""

import base64
import contextlib
import errno
import json
import os
from pathlib import Path
import re
import select
import struct
import tempfile
import time
import unittest
import zlib


@contextlib.contextmanager
def terminal(binary, work):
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
        os.execv(
            binary,
            [
                str(binary),
                "tui",
                "--schema",
                "schema.json",
                "--config",
                "config.json",
                "--image-protocol",
                "kitty",
                "--image-cell-size",
                "8x16",
                "--draft",
                "draft.json",
                "--output",
                "saved.json",
            ],
        )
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


def frames(stream):
    """Decode complete Kitty transmissions, including multi-packet compressed frames."""
    pending = bytearray()
    size = None
    for match in re.finditer(rb"\x1b_G([^;\x1b]*)(?:;([^\x1b]*))?\x1b\\", stream):
        attrs = dict(
            item.split(b"=", 1) for item in match[1].split(b",") if b"=" in item
        )
        if b"s" in attrs and b"v" in attrs:
            size = int(attrs[b"s"]), int(attrs[b"v"])
            compressed = attrs.get(b"o") == b"z"
            channels = int(attrs.get(b"f", b"32")) // 8
            pending.clear()
        if size is None or match[2] is None:
            continue
        pending.extend(match[2])
        if attrs.get(b"m", b"0") == b"0":
            pixels = base64.b64decode(pending, validate=True)
            if compressed:
                pixels = zlib.decompress(pixels)
            assert len(pixels) == size[0] * size[1] * channels
            yield size, pixels
            size = None


@contextlib.contextmanager
def preview_session(content, asset=None):
    binary = Path(os.environ.get("SCHEMAUI_BIN", "target/debug/schemaui")).resolve()
    schema = {
        "type": "object",
        "properties": {
            "notes": {
                "type": "string",
                "title": "Preview journey",
                "x-content": content,
            }
        },
    }
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        if asset is not None:
            (work / asset.name).write_bytes(asset.read_bytes())
        (work / "schema.json").write_text(json.dumps(schema))
        (work / "config.json").write_text('{"notes":"original"}')
        with terminal(binary, work) as (press, receive, resize):
            yield press, receive, resize
        assert json.loads((work / "saved.json").read_bytes()) == {"notes": "original"}


@unittest.skipUnless(os.name == "posix", "requires a controlling Unix PTY")
class NativePreviewJourney(unittest.TestCase):
    def test_deferred_zoom_resize_and_modal_resume_send_the_current_pixels(self):
        svg = (
            '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 120">'
            '<rect width="320" height="120" fill="#336699"/>'
            '<circle cx="55" cy="55" r="33" fill="#ffbb22"/></svg>'
        )
        with preview_session({"type": "svg", "source": svg}) as (press, receive, resize):
            receive(lambda data: b"Preview journey" in data)
            press(b"\x10ii\x1b[C")
            resize(31, 91)
            receive(lambda data: b"zoom" in data and any(frames(data)))
            press(b"f")
            received = receive(
                lambda data: any(
                    b"\xff\xbb\x22" in pixels for _, pixels in frames(data)
                )
            )
            original_size, pixels = list(frames(received))[-1]
            self.assertIn(b"\x33\x66\x99", pixels)

            for hide, resume in [(b"s", b"s"), (b"?", b"\x1b")]:
                press(hide)
                receive(lambda data: b"a=d,d=I" in data)
                if hide == b"?":
                    resize(21, 61)
                    # The help panel reflows at the new size without painting a native image.
                    covered = receive(lambda data: b"\x1b[" in data)
                    self.assertFalse(list(frames(covered)))
                press(resume)
                restored = receive(lambda data: any(frames(data)))
                size, pixels = list(frames(restored))[-1]
                self.assertIn(b"\xff\xbb\x22", pixels)
                if hide == b"?":
                    self.assertLess(size[0], original_size[0])
                    self.assertLess(size[1], original_size[1])

            press(b"\x1b")
            receive(lambda data: b"a=d,d=I" in data)
            press(b"\x13\x11")
            receive(lambda data: b"\x1b[?1049l" in data)

    def test_bitmap_pixels_and_source_survive_navigation(self):
        asset = Path(__file__).resolve().parents[3] / "examples/rich-content-images/bars.png"
        content = {"type": "image", "src": asset.name, "alt": "Seven green bars"}
        with preview_session(content, asset) as (press, receive, resize):
            receive(lambda data: b"Preview journey" in data)
            press(b"\x10")
            receive(lambda data: any(bytes([24, 116, 91]) in pixels for _, pixels in frames(data)))
            press(b"i\x1b[C")
            resize(22, 62)
            receive(lambda data: b"zoom" in data and any(frames(data)))
            press(b"s")
            # Ratatui may position each word independently on a terminal diff.
            receive(lambda data: all(word in data for word in [b"Seven", b"green", b"bars.png"]))
            press(b"s")
            receive(lambda data: any(frames(data)))
            press(b"\x1b")
            receive(lambda data: b"Preview journey" in data)
            press(b"\x13\x11")
            receive(lambda data: b"\x1b[?1049l" in data)

    def test_unavailable_previews_keep_their_source_through_a_retry_and_save(self):
        svg = "<svg><g></svg>"
        remote = "https://example.invalid/chart.png"
        for content, source, marker in [
            ({"type": "svg", "source": svg}, svg, b"Preview failed:"),
            ({"type": "image", "src": remote, "alt": "Chart"}, remote, b"images are off"),
        ]:
            with self.subTest(content=content["type"]), preview_session(content) as (press, receive, _):
                receive(lambda data: b"Preview journey" in data)
                press(b"\x10")
                fallback = receive(lambda data: marker in data and source.encode() in data)
                self.assertFalse(list(frames(fallback)))
                if content["type"] == "image":
                    self.assertNotIn(b"Preview failed:", fallback)
                press(b"s")
                receive(lambda data: b"read-only" in data)
                press(b"s")
                receive(lambda data: marker in data)
                press(b"\x1b")
                receive(lambda data: b"Preview journey" in data)
                press(b"\x13\x11")
                receive(lambda data: b"\x1b[?1049l" in data)


if __name__ == "__main__":
    unittest.main()
