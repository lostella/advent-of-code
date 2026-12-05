from pathlib import Path
from collections import defaultdict
from math import prod

def main():
    with open(Path(__file__).parent / "input") as fp:
        lines = fp.readlines()

    vals = [int(line) for line in lines]
    counts = defaultdict(lambda: 0)
    for val in vals:
        counts[val] += 1
    vals_with_count = sorted([(counts[v], v) for v in counts], reverse=True)
    print(prod([p[1] for p in vals_with_count[:3]]))
    print(prod([p[1] for p in vals_with_count[-3:]]))

if __name__ == "__main__":
    main()

