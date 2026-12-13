"""Compare executed Rust reference decisions with the proposed JSON contract."""
import json
import re
import sys
from pathlib import Path

PREFIX = "ATTO_NIE_VECTOR\t"
FIELDS = ("requirement", "artifact", "activation", "expected")


def snake(value):
    return re.sub(r"(?<!^)(?=[A-Z])", "_", value).lower()


def verify(contract, transcript):
    if contract.get("schema") != "atto.native-integrity-evidence.v1" or contract.get("certification") is not False:
        raise ValueError("unexpected contract identity or certification")
    expected = {}
    for row in contract["decisionModel"]["vectors"]:
        key = row["id"]
        if key in expected:
            raise ValueError(f"duplicate contract vector {key}")
        expected[key] = tuple(row[field] for field in FIELDS)
    if set(expected) != {f"NIE{i:02d}" for i in range(1, 13)}:
        raise ValueError("unexpected contract vector inventory")
    actual = {}
    for line in transcript.splitlines():
        if not line.startswith(PREFIX):
            continue
        key, r, b, a, d = line[len(PREFIX):].split("\t")
        if key in actual:
            raise ValueError(f"duplicate executed vector {key}")
        actual[key] = (snake(r), snake(b), snake(a), snake(d).upper())
    if actual != expected:
        differing = sorted(key for key in actual.keys() | expected.keys() if actual.get(key) != expected.get(key))
        raise ValueError(f"executed contract vectors differ: {differing}")
    return len(actual)


if __name__ == "__main__":
    contract, transcript = map(Path, sys.argv[1:])
    count = verify(json.loads(contract.read_text(encoding="utf-8")), transcript.read_text(encoding="utf-8"))
    print(f"NATIVE_INTEGRITY_CONTRACT_VECTORS_MATCH={count}")
