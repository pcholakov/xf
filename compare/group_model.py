#!/usr/bin/env python3
"""Estimates what compaction reads and writes in a group of stores, before a group exists.

    python3 compare/group_model.py

It follows `plan.blood`: the flush goes to level 1, and then each level sheds groups of tables down
to its goal, cheapest first, within its budget. Keys are uniform. A table is its key range and its
size. A store grows to its full size while it is filled. After that, what reaches the bottom
replaces as much as it brings. TENANTS.md "Ending a cycle together" uses the results, and says how
far they are from what was measured. All sizes are in MiB.
"""

MEMTABLE, RECORD, LEVEL_1, GROWTH, LEVELS = 32.0, 4.0, 128.0, 8, 5
STORED, FILL_CYCLES, STEADY = 1700.0, 133, 960.0
PARTITION = 0.05  # The part of the load that belongs to no tenant.


class Store:
    def __init__(self, size, table, memtable, level_1, by_share):
        self.size, self.table, self.memtable, self.level_1 = size, table, memtable, level_1
        self.by_share = by_share  # Whether level 1's goal follows the store's share of a cycle.
        self.levels = [[] for _ in range(LEVELS + 1)]  # Level 0 is not used.
        self.flush = 0.0
        self.goal_1 = level_1
        self.table_max = 1.5 * table + min(RECORD, memtable)
        self.shed_max = memtable + min(RECORD, memtable) + 2 * self.table_max

    def held(self, level):
        return sum(t[2] for t in self.levels[level])

    def is_bottom(self, level):
        return not any(self.levels[level + 1:])

    def cut(self, low, high, size):
        count = max(1, round(size / (1.2 * self.table)))
        width = (high - low) / count
        return [(low + i * width, low + (i + 1) * width, size / count) for i in range(count)]

    def merge_flush(self):
        """Each table of level 1 owns the keys up to its last. Returns what is read."""
        flush, self.flush = self.flush, 0.0
        if flush == 0:
            return 0
        tables, read, low, out = self.levels[1] or [(0.0, 1.0, 0.0)], flush, 0.0, []
        grows = not self.is_bottom(1) or self.held(1) < self.size
        for i, (_, high, size) in enumerate(tables):
            high = 1.0 if i + 1 == len(tables) else high
            read += size
            out += self.cut(low, high, size + (flush * (high - low) if grows else 0))
            low = high
        self.levels[1] = out
        return read

    def goal(self, level):
        limit = self.goal_1 * GROWTH ** (level - 1)
        deepest = max(i for i in range(level, LEVELS + 1) if i == level or self.levels[i])
        if deepest == level:
            return limit
        share = self.held(deepest) / GROWTH ** (deepest - level)
        goal = max(share, self.goal_1)
        if self.held(level) > self.shed_max:
            goal = max(goal, self.held(level) - self.shed_max)
        return min(limit, goal)

    def shed(self, level):
        goal, held, work = self.goal(level), self.held(level), 0.0
        groups, group = [], []
        for table in self.levels[level]:
            group.append(table)
            if 2 * sum(t[2] for t in group) >= self.table_max:
                groups.append(group)
                group = []
        if group:
            groups.append(group)

        def cost(group):
            low, high = group[0][0], group[-1][1]
            below = sum(t[2] for t in self.levels[level + 1] if t[0] < high and low < t[1])
            return below / sum(t[2] for t in group)

        read = 0.0
        for rewritten, group in sorted((cost(g), g) for g in groups):
            size = sum(t[2] for t in group)
            if held <= goal or work + size * (1 + rewritten) > self.shed_max * (GROWTH + 6):
                break
            work += size * (1 + rewritten)
            held -= size
            for table in group:
                self.levels[level].remove(table)
            read += self.move(level + 1, group, size)
        return read

    def move(self, level, group, size):
        low, high = group[0][0], group[-1][1]
        targets = [t for t in self.levels[level] if t[0] < high and low < t[1]]
        rest = [t for t in self.levels[level] if t not in targets]
        if not targets:
            self.levels[level] = sorted(rest + group)
            return 0
        old = sum(t[2] for t in targets)
        out = old + size
        if self.is_bottom(level):
            out = old + min(size, max(0, self.size - self.held(level)))
        low, high = min(low, targets[0][0]), max(high, targets[-1][1])
        self.levels[level] = sorted(rest + self.cut(low, high, out))
        return old + size

    def cycle(self):
        read = self.merge_flush()
        for level in [*range(2, LEVELS, 2), *range(1, LEVELS, 2)]:
            read += self.shed(level)
        return read


def run(name, before, after, store, is_shared=True):
    """Fills stores with the shares `before`, and then measures a load with those of `after`."""
    stores = [store(share) for share in before]
    for shares, left in (before, FILL_CYCLES * MEMTABLE), (after, STEADY):
        reads = []
        while left > 1e-6:
            received = min(MEMTABLE, left)
            if not is_shared:  # The first store that is full ends the cycle.
                received = min(received, *(s.memtable / x for s, x in zip(stores, shares)))
            left -= received
            reads.append(sum(s.cycle() for s in stores))
            for s, share in zip(stores, shares):
                s.flush = received * share
                if s.by_share:
                    s.goal_1 = max(s.table, s.level_1 * share)
    # Every byte that is merged is written again, and each flush is written once.
    written = (sum(reads) + STEADY) / STEADY
    mean = sum(reads) / len(reads)
    print(f"| {name} | {len(reads)} | {written:.1f} | {mean:.0f} | {max(reads):.0f} |")


def even(tenants):
    return [(1 - PARTITION) / tenants] * tenants + [PARTITION]


def busy(tenants):
    """The first tenant has four fifths of the load."""
    rest = (1 - PARTITION) * 0.2 / (tenants - 1)
    return [(1 - PARTITION) * 0.8] + [rest] * (tenants - 1) + [PARTITION]


def preset(share):
    return Store(STORED * share, 8, MEMTABLE, LEVEL_1, False)


def by_size(table_min):
    """The limits that `compare/src/group.rs` gives a store for its share of the data."""
    def store(share):
        memtable = min(MEMTABLE, max(1, 4 * MEMTABLE * share))
        table = min(max(8 * share, table_min), memtable, 8)
        return Store(STORED * share, table, memtable, max(LEVEL_1 * share, memtable), False)
    return store


def shared(table):
    return lambda share: Store(STORED * share, table, MEMTABLE, LEVEL_1, True)


if __name__ == "__main__":
    print("| | cycles | written for each byte | read in a cycle, mean | most |")
    print("|---|---|---|---|---|")
    run("one store", [1.0], [1.0], preset)
    run("60, limits by size, 2 MiB", even(60), even(60), by_size(2), False)
    run("60, limits by size, one gets busy", even(60), busy(60), by_size(0), False)
    run("60, preset for each", even(60), even(60), preset)
    for tenants in 20, 60, 200:
        run(f"{tenants}, group", even(tenants), even(tenants), shared(2))
    run("60, group, one has most", busy(60), busy(60), shared(2))
    run("60, group, one gets busy", even(60), busy(60), shared(2))
    run("60, group, one stops being busy", busy(60), even(60), shared(2))
    run("200, group, one has most", busy(200), busy(200), shared(2))
    run("60, group, 8 MiB tables", even(60), even(60), shared(8))
