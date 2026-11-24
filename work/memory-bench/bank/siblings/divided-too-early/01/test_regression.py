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

def test_two_no_shows_in_three_visits_is_a_rate_of_6666(conn, doctor, patient, other_patient):
    completed(conn, doctor, patient, SLOT)
    missed(conn, doctor, other_patient, SLOT + timedelta(minutes=15))
    missed(conn, doctor, patient, SLOT + timedelta(minutes=30))
    [row] = reports.no_show_rates(conn, TUESDAY, TUESDAY)
    assert (row["completed"], row["no_shows"], row["no_show_bps"]) == (1, 2, 6_666)

