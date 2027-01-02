"""What Odoo uses of `pytz` to show a time in the zone of a user: `utc.localize`,
`timezone` and `astimezone`. The zones are PostgreSQL's, which has the same data. It is
compiled like Odoo's own code.
"""
from odoo_rs import formatted_time, refused, wall_time, zone_named


class Zone:
    def __init__(self, name):
        self.zone = name

    def __getattr__(self, name):
        return refused('%s of a time zone' % name)


class Aware:
    """A time in UTC and what the clock of a zone shows at it."""

    def __init__(self, utc, wall):
        self.utc = utc
        self.wall = wall

    def astimezone(self, zone):
        return Aware(self.utc, wall_time(self.utc, zone.zone))

    def __getattr__(self, name):
        return refused('%s of a time with a zone' % name)


def localize(time, is_dst=False):
    return Aware(time, time)


def timezone(name):
    zone = zone_named(name)
    if zone is None:
        raise KeyError(name)
    return Zone(zone)


def format_datetime(time=None, format='medium', tzinfo=None, locale=None):
    return formatted_time(time.wall, format, locale)
