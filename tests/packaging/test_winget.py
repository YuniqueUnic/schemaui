import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPTS = Path(__file__).resolve().parents[2] / "scripts"
sys.path.insert(0, str(SCRIPTS))
winget = importlib.import_module("winget")

spec = importlib.util.spec_from_file_location(
    "sync_packages", SCRIPTS / "sync-package-manifests.py"
)
sync = importlib.util.module_from_spec(spec)
spec.loader.exec_module(sync)


class WinGetRelease(unittest.TestCase):
    def test_a_release_manager_can_rebuild_a_tag_after_the_checkout_version_changes(
        self,
    ):
        version = "0.9.4"
        tag = f"schemaui-cli-v{version}"
        repo = "example/schemaui"
        assets = []
        for target in sync.WINDOWS_TARGETS.values():
            name = f"schemaui-{target}.zip"
            assets.append(
                {
                    "name": name,
                    "browser_download_url": f"https://example.org/{tag}/{name}",
                    "digest": "sha256:" + "a" * 64,
                }
            )
        with tempfile.TemporaryDirectory() as temp, contextlib.ExitStack() as stack:
            root = Path(temp)
            paths = {
                "ROOT": root,
                "FORMULA_PATH": root / "Formula/schemaui.rb",
                "SCOOP_PATH": root / "packaging/scoop/schemaui-cli.json",
                "WINGET_DIR": root / "packaging/winget" / winget.MANIFEST_PATH,
                "CLI_MANIFEST": root / "Cargo.toml",
            }
            paths["CLI_MANIFEST"].write_text('[package]\nversion = "0.10.0"\n')
            stack.enter_context(patch.multiple(sync, **paths))
            fetch = stack.enter_context(
                patch.object(sync, "fetch_json", return_value={"assets": assets})
            )
            stack.enter_context(patch.object(sync, "sha256_url", return_value="b" * 64))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            args = ["sync-package-manifests.py", "--repo", repo, "--tag", tag]
            with patch.object(sys, "argv", args):
                self.assertEqual(sync.main(), 0)
            self.assertEqual(fetch.call_args.args[0], sync.release_url(repo, tag))
            directory = paths["WINGET_DIR"] / version
            self.assertEqual(len(list(directory.glob("*.yaml"))), 3)
            for manifest in directory.glob("*.yaml"):
                content = manifest.read_text()
                self.assertIn(f"PackageVersion: {version}\n", content)
                kind = next(
                    line.split(": ")[1]
                    for line in content.splitlines()
                    if line.startswith("ManifestType:")
                )
                self.assertTrue(
                    content.startswith(
                        f"# yaml-language-server: $schema=https://aka.ms/winget-manifest.{kind}.1.12.0.schema.json\n"
                    )
                )
            self.assertFalse((paths["WINGET_DIR"] / "0.10.0").exists())
            self.assertFalse(paths["FORMULA_PATH"].exists())
            self.assertFalse(paths["SCOOP_PATH"].exists())
            with patch.object(sys, "argv", args + ["--check"]):
                self.assertEqual(sync.main(), 0)
            installer = directory / f"{winget.PACKAGE_IDENTIFIER}.installer.yaml"
            installer.unlink()
            with patch.object(sys, "argv", args + ["--check"]):
                with self.assertRaisesRegex(sync.SyncError, "out of date"):
                    sync.main()
            with patch.object(sys, "argv", args):
                self.assertEqual(sync.main(), 0)
            self.assertTrue(installer.is_file())
            with patch.object(sys, "argv", args + ["--version", "0.10.0"]):
                with self.assertRaisesRegex(sync.SyncError, "does not match"):
                    sync.main()

    def test_a_community_submission_can_be_retried_before_and_after_acceptance(self):
        version = "0.9.4"
        relative = winget.MANIFEST_PATH / version / f"{winget.PACKAGE_IDENTIFIER}.yaml"

        def lookup(catalog=None, *open_files, indexed=True):
            prs = [
                {
                    "url": f"https://example.org/pull/{i}",
                    "baseRepository": {"nameWithOwner": "microsoft/winget-pkgs"},
                    "files": {"nodes": [{"path": path}]},
                }
                for i, path in enumerate(open_files)
            ]
            page_info = {"hasNextPage": False}
            refs = {
                "nodes": [{"associatedPullRequests": {"nodes": prs}}],
                "pageInfo": page_info,
            }
            payload = {
                "data": {
                    "repository": {"object": catalog},
                    "viewer": {"repository": None if indexed else {"refs": refs}},
                    "search": {
                        "nodes": prs if indexed else [],
                        "pageInfo": page_info,
                    },
                }
            }
            return subprocess.CompletedProcess(["gh"], 0, json.dumps(payload))

        with tempfile.TemporaryDirectory() as temp, contextlib.ExitStack() as stack:
            output = Path(temp) / "output"
            stack.enter_context(patch.dict(os.environ, GITHUB_OUTPUT=str(output)))
            args = ["winget.py", "--tag", f"schemaui-cli-v{version}"]
            stack.enter_context(patch.object(sys, "argv", args + ["--check-upstream"]))
            stack.enter_context(contextlib.redirect_stdout(io.StringIO()))
            gh = stack.enter_context(patch.object(winget.subprocess, "run"))
            with patch.object(sys, "argv", args):
                winget.main()
            gh.assert_not_called()
            self.assertIn("ready=false\n", output.read_text())
            for response, ready in (
                (lookup(None, relative.with_name("other.yaml").as_posix()), "true"),
                (lookup(None, relative.as_posix()), "false"),
                (lookup(None, relative.as_posix(), indexed=False), "false"),
                (lookup({"oid": "accepted"}), "false"),
            ):
                output.write_text("")
                gh.return_value = response
                winget.main()
                self.assertIn(f"ready={ready}\n", output.read_text())
                self.assertIn(
                    f"directory=packaging/winget/{relative.parent.as_posix()}\n",
                    output.read_text(),
                )

            output.unlink()
            gh.side_effect = subprocess.CalledProcessError(1, ["gh"])
            with self.assertRaises(subprocess.CalledProcessError):
                winget.main()
            self.assertFalse(output.exists())
            with patch.object(sys, "argv", ["winget.py", "--tag", "schemaui-v0.9.4"]):
                with self.assertRaisesRegex(ValueError, "release tag"):
                    winget.main()
            self.assertFalse(output.exists())
