"""Recheck only the reviewed mixed programs. Never open generated batches."""
import argparse
from pathlib import Path
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1]))
import verify_data


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blasto", type=Path, required=True)
    args = parser.parse_args()
    tasks = verify_data.rows("training-v2/mixed/programs.json")
    count = 0
    for row in tasks:
        with tempfile.TemporaryDirectory() as tmp:
            count += verify_data.verify(args.blasto.resolve(), row, Path(tmp))
    if (len(tasks), count) != (12, 47):
        raise ValueError("Expected 12 mixed programs and 47 cases")
    print(f"{len(tasks)} programs, {count} cases per target")


if __name__ == "__main__":
    main()
