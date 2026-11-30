"""Check the distribution and run tests against an isolated installation of that exact wheel."""
import fnmatch
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib
import venv
import zipfile
from email.parser import BytesParser

TESTS = Path(__file__).resolve().parent
ROOT = TESTS.parents[1]


def main() -> None:
    folder, platform = sys.argv[1:]
    wheel, = Path(folder).resolve().glob("*.whl")
    version = tomllib.loads((ROOT / "docu/Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    assert fnmatch.fnmatchcase(wheel.name, f"docu_suite-{version}-cp311-abi3-{platform}.whl"), wheel.name
    with zipfile.ZipFile(wheel) as archive:
        assert archive.testzip() is None
        prefix = f"docu_suite-{version}.dist-info"
        meta = BytesParser().parsebytes(archive.read(f"{prefix}/METADATA"))
        assert meta["Name"] == "docu-suite" and meta["Version"] == version
        assert meta["Requires-Python"] == ">=3.11"
        assert archive.read(f"{prefix}/licenses/LICENSE").splitlines() == (ROOT / "LICENSE").read_bytes().splitlines()
        assert {"docu_suite/py.typed", "docu_suite/_native.pyi"} <= set(archive.namelist())
    with tempfile.TemporaryDirectory() as tmp:
        home = Path(tmp)
        venv.create(home / "venv", with_pip=True)
        python = home / "venv" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
        subprocess.run([python, "-Im", "pip", "install", "--no-deps", "--no-index", wheel], check=True, cwd=tmp)
        subprocess.run([python, "-IBm", "unittest", "discover", "-s", TESTS, "-v"], check=True, cwd=tmp)


if __name__ == "__main__":
    main()
