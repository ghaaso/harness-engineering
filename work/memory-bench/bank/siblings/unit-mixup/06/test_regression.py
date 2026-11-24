from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, imports, patients, reminders, reports, scheduling, staff
from clinic_lite.errors import Locked, Unauthorized, ValidationError
from conftest import MANAGER_PIN, NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi
MONDAY = date(2026, 3, 2)

def test_one_no_show_in_three_visits_is_a_third(conn, doctor, patient, other_patient):
    third = patients.register(conn, "Bilal Ahmed", phone="0333-5550101", now=NOW)
    visits = [appointments.book(conn, who["id"], doctor["id"], SLOT + timedelta(minutes=15 * n), now=NOW)
              for n, who in enumerate((patient, other_patient, third))]
    for visit in visits[:2]:
        appointments.check_in(conn, visit["id"], now=visit["starts_at"])
        appointments.complete(conn, visit["id"], now=visit["starts_at"] + timedelta(minutes=10))
    appointments.mark_no_show(conn, visits[2]["id"], now=visits[2]["starts_at"] + timedelta(minutes=20))
    [row] = reports.no_show_rates(conn, date(2026, 3, 3), date(2026, 3, 3))
    assert (row["completed"], row["no_shows"], row["no_show_bps"]) == (2, 1, 3333)

