"""Validate WinGet manifests with the schemas or native library in Microsoft's Utils package."""

import argparse
import ctypes
import json
import platform
from pathlib import Path


def check_schemas(utils, manifests):
    import jsonschema
    import yaml

    schemas = {
        path.name: path
        for path in (utils / "content/schemas/JSON/manifests").glob("v*/*.json")
    }
    validators = {}
    for path in manifests:
        text = path.read_text(encoding="utf-8-sig")
        value = yaml.safe_load(text)
        filename = f"manifest.{value['ManifestType']}.{value['ManifestVersion']}.json"
        if filename not in validators:
            schema = json.loads(schemas[filename].read_text(encoding="utf-8-sig"))
            validator = jsonschema.validators.validator_for(schema)(schema)
            validators[filename] = (schema["$id"], validator)
        schema_id, validator = validators[filename]
        header = f"# yaml-language-server: $schema={schema_id}"
        if header.casefold() not in {line.casefold() for line in text.splitlines()}:
            raise ValueError(f"{path}: missing matching schema header")
        for error in validator.iter_errors(value):
            raise ValueError(f"{path}: {error.message}")
    print(
        f"{len(manifests)} manifests passed their Microsoft JSON schemas and header checks."
    )


def check_native(utils, manifests):
    from ctypes import wintypes

    machine = {"AMD64": "x64", "ARM64": "arm64", "X86": "x86"}[
        platform.machine().upper()
    ]
    library = ctypes.WinDLL(
        str((utils / f"runtimes/win-{machine}/native/WinGetUtil.dll").resolve())
    )
    # WinGetUtil.h returns an HRESULT, a BOOL, and a caller-owned BSTR.
    # Warnings can leave the BOOL true with a diagnostic message.
    validate = library.WinGetValidateManifest
    validate.argtypes = [
        wintypes.LPCWSTR,
        ctypes.POINTER(wintypes.BOOL),
        ctypes.POINTER(ctypes.c_void_p),
    ]
    validate.restype = wintypes.LONG
    free = ctypes.windll.oleaut32.SysFreeString
    free.argtypes = [ctypes.c_void_p]
    free.restype = None
    directories = sorted({p.parent for p in manifests})
    for directory in directories:
        success = wintypes.BOOL()
        message = ctypes.c_void_p()
        result = validate(
            str(directory.resolve()), ctypes.byref(success), ctypes.byref(message)
        )
        try:
            diagnostic = ctypes.wstring_at(message) if message.value else ""
            if result or not success.value or diagnostic:
                raise ValueError(
                    f"{directory}: WinGet HRESULT {result:#x}: {diagnostic}"
                )
        finally:
            free(message)
    print(
        f"{len(directories)} version directories passed native WinGet validation without warnings."
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("schema", "native"))
    parser.add_argument(
        "utils",
        type=Path,
        help="extracted Microsoft.WindowsPackageManager.Utils package",
    )
    parser.add_argument(
        "directory", type=Path, help="one version directory or the manifest tree"
    )
    args = parser.parse_args()
    files = sorted(args.directory.rglob("*.yaml"))
    if not files:
        parser.error(f"No WinGet manifests found in {args.directory}")
    (check_native if args.mode == "native" else check_schemas)(args.utils, files)
