"""Two things of Python and Odoo that variants of products are made with, compiled like
Odoo's own code.
"""
from contextlib import contextmanager


@contextmanager
def mute_logger(*loggers):
    """Odoo's keeps what PostgreSQL refuses out of its log. Nothing here writes one."""
    yield


def product(*iterables):
    """`itertools.product`, one combination after the other as they are asked for."""
    return _combinations([tuple(pool) for pool in iterables])


def _combinations(pools):
    if not all(pools):
        return
    at = [0] * len(pools)
    while True:
        yield tuple([pool[i] for pool, i in zip(pools, at)])
        last = len(pools) - 1
        while last >= 0 and at[last] == len(pools[last]) - 1:
            at[last] = 0
            last -= 1
        if last < 0:
            return
        at[last] += 1
