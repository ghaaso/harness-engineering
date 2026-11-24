from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, money, reports, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def completed(conn, doctor, patient, at):
    visit = appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)
    appointments.check_in(conn, visit["id"], now=at - timedelta(minutes=5))
    return appointments.complete(conn, visit["id"], now=at + timedelta(minutes=10))


def missed(conn, doctor, patient, at):
    visit = appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)
    return appointments.mark_no_show(conn, visit["id"], now=at + timedelta(minutes=30))

def test_a_split_by_amounts_follows_their_weights():
    assert money.allocate(20_000, [150_000, 50_000]) == [15_000, 5_000]
    assert money.allocate(5, [1, 1]) == [3, 2]

