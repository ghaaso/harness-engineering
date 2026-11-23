from datetime import date, datetime, time, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked
from conftest import NOW

UTC = timezone.utc


def utc(*args):
    return datetime(*args, tzinfo=UTC)


def london_doctor(conn, weekday, start, end):
    row = scheduling.create_doctor(conn, "Dr Emma Hale", tz="Europe/London", fee_paise=500_000)
    scheduling.set_working_hours(conn, row["id"], weekday, [(start, end)])
    return row

def test_a_london_doctors_march_and_october_sundays_have_their_true_slots(conn):
    london = london_doctor(conn, 6, time(0), time(4))
    march = scheduling.slot_starts(conn, london, date(2026, 3, 29))
    october = scheduling.slot_starts(conn, london, date(2026, 10, 25))
    assert (len(march), len(set(march)), march[-1]) == (12, 12, utc(2026, 3, 29, 2, 45))
    assert (len(october), october[0], october[-1]) == (20, utc(2026, 10, 24, 23, 0), utc(2026, 10, 25, 3, 45))

