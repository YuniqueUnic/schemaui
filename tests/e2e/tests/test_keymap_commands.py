"""Exercise custom keymaps through the native CLI and an embedding Rust application."""

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

from terminal_session import terminal


def binding(description, context, combo, kind, **action):
    return {"id": description, "description": description, "contexts": [context],
            "combos": [combo], "action": {"kind": kind, **action}}


@unittest.skipUnless(os.name == "posix", "requires a Unix PTY")
class KeymapCommandJourney(unittest.TestCase):
    def test_rebound_controls_match_help_and_saved_values(self):
        binary = Path(os.environ.get("SCHEMAUI_BIN", "target/debug/schemaui")).resolve()
        schema = {"type": "object", "properties": {
            "flag": {"type": "boolean", "title": "Review flag"}, "memo": {"type": "string"}}}
        rows = [
            binding("Toggle review", "boolean", "Ctrl+G", "toggleCheckbox"),
            binding("Trim last letter", "text", "Ctrl+B", "field", edit="backspace"),
            binding("Next field", "default", "Tab", "fieldStep", delta=1),
            binding("Previous field", "default", "Shift+Tab", "fieldStep", delta=-1),
            binding("Save", "default", "Ctrl+S", "save"),
            binding("Exit", "default", "Ctrl+Q", "quit"),
            binding("Help", "default", "Ctrl+T", "showHelp"),
            binding("Close help", "help", "Esc", "helpClose"),
        ]
        args = ["tui", "--schema", "schema.json", "--config", "config.json", "--keymap", "keys.json",
                "--draft", "draft.json", "--output", "saved.json"]
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            for filename, value in [("schema.json", schema), ("config.json", {"flag": False, "memo": "A"}),
                                    ("keys.json", rows)]:
                (work / filename).write_text(json.dumps(value))
            with terminal(binary, work, args) as (press, receive, resize):
                receive(lambda data: b"Review flag" in data)
                press(b" \x07\t")
                receive(lambda data: b"Memo" in data)
                press(b"BC\x7f\x02")
                press(b"\x1b[200~xy\x1b[201~")
                press(b"\x14")
                resize(42, 120)
                receive(lambda data: b"Ctrl+B" in data and b"Trim last letter" in data)
                press(b"\x1b")
                resize(35, 101)
                receive(lambda data: b"Memo" in data)
                # A terminal sends BackTab as CSI Z. The following 'z' must land on the checkbox.
                press(b"\x1b[Zz\x13\x11")
                receive(lambda data: b"\x1b[?1049l" in data)
            self.assertEqual(json.loads((work / "saved.json").read_bytes()), {"flag": True, "memo": "ABxy"})
            (work / "saved.json").unlink()
            (work / "keys.json").write_text(json.dumps([binding("Foreign", "default", "Ctrl+G", "host", name="host:unset")]))
            invalid = subprocess.run([binary, *args], cwd=work, capture_output=True, timeout=10)
            self.assertNotEqual(invalid.returncode, 0)
            self.assertIn(b"host:unset", invalid.stderr)
            self.assertNotIn(b"\x1b[?1049h", invalid.stderr)
            collision = [binding("First action", "default", "BackTab", "quit"),
                         binding("Second action", "default", "Shift+Tab", "save")]
            (work / "keys.json").write_text(json.dumps(collision))
            conflict = subprocess.run([binary, *args], cwd=work, capture_output=True, timeout=10)
            self.assertNotEqual(conflict.returncode, 0)
            self.assertIn(b"First action", conflict.stderr)
            self.assertIn(b"Second action", conflict.stderr)
            self.assertNotIn(b"\x1b[?1049h", conflict.stderr)

    def test_host_panic_keeps_the_terminal_in_editing_mode(self):
        root = Path(__file__).resolve().parents[3]
        with tempfile.TemporaryDirectory() as folder:
            work = Path(folder)
            (work / "src").mkdir()
            shutil.copyfile(root / "tests/e2e/fixtures/host-panic.rs", work / "src/main.rs")
            shutil.copyfile(root / "Cargo.lock", work / "Cargo.lock")
            (work / "Cargo.toml").write_text(
                '[package]\nname = "panic-host"\nversion = "0.0.0"\nedition = "2024"\n'
                '[dependencies]\nserde_json = "1"\n'
                f'schemaui = {{ path = {json.dumps(str(root))}, default-features = false, features = ["tui", "json"] }}\n'
            )
            cargo = shutil.which("mbx") or "cargo"
            build_env = os.environ.copy()
            if cargo == "cargo":
                build_env.setdefault("CARGO_TARGET_DIR", str(root / "target"))
            build = subprocess.run([cargo, "build", "--message-format=json"], cwd=work,
                                   env=build_env, stdout=subprocess.PIPE, check=True)
            messages = (json.loads(line) for line in build.stdout.splitlines() if line.startswith(b"{"))
            binary = next(row["executable"] for row in messages
                          if row.get("executable") and row["target"]["name"] == "panic-host")
            with terminal(binary, work, []) as (press, receive, _):
                receive(lambda data: b"Reviewed" in data)
                press(b"\x07")
                response = receive(lambda data: b"host:review" in data and b"left unchanged" in data)
                self.assertNotIn(b"\x1b[?1049l", response)
                press(b" \x13\x11")
                receive(lambda data: b"\x1b[?1049l" in data)
            self.assertEqual(json.loads((work / "saved.json").read_bytes()), {"reviewed": True})


if __name__ == "__main__":
    unittest.main()
