#!/usr/bin/env python3
"""CPU simulation of shader scan/offset/scatter, NOT shader execution."""
import random

GROUP = 64


def simulate(flags):
    prefixes = [0] * len(flags)
    totals = []
    for start in range(0, len(flags), GROUP):
        group = [int(bool(v)) for v in flags[start:start + GROUP]]
        group += [0] * (GROUP - len(group))
        sums = group[:]
        for step in (1, 2, 4, 8, 16, 32):
            old = sums[:]
            sums = [old[i] + (old[i - step] if i >= step else 0)
                    for i in range(GROUP)]
        for i in range(min(GROUP, len(flags) - start)):
            prefixes[start + i] = sums[i] - group[i]
        totals.append(sums[-1])
    offsets = []
    total = 0
    for count in totals:
        offsets.append(total)
        total += count
    output = [None] * total
    for i, flag in enumerate(flags):
        if flag:
            slot = offsets[i // GROUP] + prefixes[i]
            assert output[slot] is None
            output[slot] = i
    return output


def main():
    rng = random.Random(0x47504F)
    for length in [0, 1, 2, 63, 64, 65, 127, 128, 129, 4097]:
        patterns = [[0] * length, [1] * length, [i % 2 for i in range(length)]]
        patterns += [[rng.randrange(2) for _ in range(length)] for _ in range(20)]
        for flags in patterns:
            assert simulate(flags) == [i for i, value in enumerate(flags) if value]
    print('Stable visibility pipeline CPU simulation passed (not GPU execution).')


if __name__ == '__main__':
    main()
