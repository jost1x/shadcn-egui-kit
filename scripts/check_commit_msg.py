"""Check the Conventional Commit subject from a Git commit message file."""

import re
import sys
from pathlib import Path


SUBJECT = re.compile(
    r"(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)"
    r"(\([a-z0-9][a-z0-9._/-]*\))?!?: \S.*"
)


def main(message_file: Path) -> int:
    lines = message_file.read_text(encoding="utf-8").splitlines()
    subject = next((line for line in lines if line.strip() and not line.startswith("#")), "")
    if SUBJECT.fullmatch(subject):
        return 0

    print("Use an English Conventional Commit subject, e.g. fix(select): preserve keyboard focus")
    return 1


if __name__ == "__main__":
    raise SystemExit(main(Path(sys.argv[1])))
