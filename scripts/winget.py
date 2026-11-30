"""Locate a release's WinGet manifests and check their community submission status."""

import argparse
import json
import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PACKAGE_IDENTIFIER = "YuniqueUnic.schemaui-cli"
MANIFEST_PATH = Path(
    "manifests", PACKAGE_IDENTIFIER[0].lower(), *PACKAGE_IDENTIFIER.split(".")
)
WINGET_DIR = ROOT / "packaging" / "winget" / MANIFEST_PATH
TAG = re.compile(
    r"schemaui-cli-v(\d+\.\d+\.\d+(?:-[A-Za-z0-9.-]+)?(?:\+[A-Za-z0-9.-]+)?)"
)


def version_from_tag(tag: str) -> str:
    match = TAG.fullmatch(tag)
    if not match:
        raise ValueError(f"Expected a schemaui-cli-v<version> release tag, got {tag!r}")
    return match[1]


def submission_status(version: str) -> str | None:
    # Check the files in the PR: title search alone also finds other versions.
    upstream = (MANIFEST_PATH / version / f"{PACKAGE_IDENTIFIER}.yaml").as_posix()
    query = """
      query($file: String!, $search: String!, $branch: String!) {
        repository(owner: "microsoft", name: "winget-pkgs") { object(expression: $file) { oid } }
        viewer { repository(name: "winget-pkgs") {
          refs(refPrefix: "refs/heads/", query: $branch, first: 100) {
            pageInfo { hasNextPage }
            nodes { associatedPullRequests(states: OPEN, first: 10) { nodes { ...submission } } }
          }
        } }
        search(type: ISSUE, query: $search, first: 100) {
          pageInfo { hasNextPage }
          nodes { ...submission }
        }
      }
      fragment submission on PullRequest { url baseRepository { nameWithOwner } files(first: 100) { nodes { path } } }
    """
    result = subprocess.run(
        [
            "gh",
            "api",
            "graphql",
            "-f",
            f"query={query}",
            "-f",
            f"file=HEAD:{upstream}",
            "-f",
            f"branch={PACKAGE_IDENTIFIER}-{version}-",
            "-f",
            f'search=repo:microsoft/winget-pkgs is:pr is:open in:title "{PACKAGE_IDENTIFIER}" "{version}"',
        ],
        check=True,
        stdout=subprocess.PIPE,
        text=True,
    )
    data = json.loads(result.stdout)["data"]
    if data["repository"]["object"] is not None:
        return "This version is already in microsoft/winget-pkgs."
    candidates = data["search"]["nodes"]
    fork = data["viewer"]["repository"]
    if fork:
        # WingetCreate creates these refs before opening its PR. They are also
        # available immediately after submission, before GitHub indexes its title.
        for ref in fork["refs"]["nodes"]:
            candidates.extend(ref["associatedPullRequests"]["nodes"])
    for pr in candidates:
        if pr["baseRepository"]["nameWithOwner"] == "microsoft/winget-pkgs" and any(
            file["path"] == upstream for file in pr["files"]["nodes"]
        ):
            return f"An open submission already contains this version: {pr['url']}"
    if data["search"]["pageInfo"]["hasNextPage"] or (
        fork and fork["refs"]["pageInfo"]["hasNextPage"]
    ):
        raise ValueError("Too many matching open submissions to check this version.")
    return None


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tag", required=True, help="published CLI release tag")
    parser.add_argument(
        "--check-upstream",
        action="store_true",
        help="check the catalog and open community PRs before submission",
    )
    args = parser.parse_args()
    version = version_from_tag(args.tag)
    directory = WINGET_DIR / version
    for suffix in (".yaml", ".installer.yaml", ".locale.en-US.yaml"):
        if not (directory / f"{PACKAGE_IDENTIFIER}{suffix}").is_file():
            raise ValueError(f"Missing {PACKAGE_IDENTIFIER}{suffix} in {directory}")
    directory = directory.relative_to(ROOT).as_posix()
    print(f"{PACKAGE_IDENTIFIER} {version}: {directory}")
    ready = False
    if args.check_upstream:
        reason = submission_status(version)
        ready = reason is None
        print(reason or "Ready for community submission.")
    if output := os.getenv("GITHUB_OUTPUT"):
        with open(output, "a", encoding="utf-8") as stream:
            stream.write(f"directory={directory}\nready={str(ready).lower()}\n")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(str(error))
