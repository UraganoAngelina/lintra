"""Fixtures for windows_capture.ps1 -Flows (T-MIG-P5-08 flows, G-MIG-6 P6 flows).

Usage: python3 tests/windows_fixtures.py <empty-output-dir> [--no-big]

Writes the same synthetic inputs and bundles as native_capture.py, with the
same builders, so Linux and Windows captures run on identical bytes:
- inputs: partial, whole, fulls, fullt, badt, onet, invalid, fields, fullsr
  and, unless --no-big, big.txt (245 MB, only for the P5 run/cancel scenarios);
- bundle/: the external Full bundle (S, T, unit, year);
- reference/: fields.txt's LocalOnly bundle with F2 bound to a verified
  reference dataset (P6-06).
Copy the directory to the VM and pass it as -Flows.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import native_capture  # noqa: E402  (same bundle builders as the Linux campaign)

INPUTS = {
    "partial.txt": b"001A  \n" * 20000,
    "whole.txt": b"001A  \n001B  \r\n",
    "fulls.txt": b"01AAXX\n02BBYY\n",
    "fullt.txt": b"01AAXX\n02BBYY\n",
    "badt.txt": b"01AAZZ\n02BBYY\n",
    "onet.txt": b"001A  \n",
    "invalid.txt": b"001A\n" * 100_000,
    "fields.txt": b"002B  \n00XA  \n",
    "fullsr.txt": b"01AAXX\n02CCYY\nbad\n",
}


def main():
    root = Path(sys.argv[1])
    root.mkdir(parents=True, exist_ok=False)
    for name, data in INPUTS.items():
        (root / name).write_bytes(data)
    if "--no-big" not in sys.argv[2:]:
        with (root / "big.txt").open("wb") as big:  # 35 M records, 245 MB
            for _ in range(350):
                big.write(b"001A  \n" * 100_000)
    native_capture.full_bundle(root / "bundle")
    native_capture.verified_reference(root / "reference")
    print("WINDOWS_FIXTURES_DONE", root)


if __name__ == "__main__":
    main()
