"""T-MIG-P9-01: run only close_during_run() of native_capture.py.

native_capture.py runs that check only in a full campaign (never with
LINTRA_CAPTURE_ONLY). The full campaign of P9-01 stopped on a native dialog
after 68 scenarios, so this driver runs the same function with the same
big.txt bytes main() writes, and saves its result next to the image.

Usage: python3 close_only.py <repo> <binary> <output dir>
"""
import importlib.util
import json
import sys
from pathlib import Path

repo, binary, output = Path(sys.argv[1]), Path(sys.argv[2]).resolve(strict=True), Path(sys.argv[3]).resolve()
spec = importlib.util.spec_from_file_location("native_capture", repo / "apps/lintra-desktop/tests/native_capture.py")
capture = importlib.util.module_from_spec(spec)
spec.loader.exec_module(capture)
output.mkdir(parents=True, exist_ok=True)
samples = Path(capture.SAMPLE_DIR)
samples.mkdir(exist_ok=False)
try:
    with (samples / "big.txt").open("wb") as big:  # as main(): 35 M records, 245 MB
        for _ in range(350):
            big.write(b"001A  \n" * 100_000)
    result = capture.close_during_run(binary, output)
finally:
    for file in samples.iterdir():
        file.unlink()
    samples.rmdir()
(output / "close-during-run.json").write_text(json.dumps(result, indent=2) + "\n")
print("CLOSE_DURING_RUN_DONE", json.dumps(result), flush=True)
