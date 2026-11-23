from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reports, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, at):
    invoice = billing.open_invoice(conn, patient["id"], now=at)
    billing.add_line(conn, invoice["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, invoice["id"], now=at)

def test_no_show_rates_list_every_doctor(conn, doctor, patient, other_patient):
    kept = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    missed = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    appointments.check_in(conn, kept["id"], now=SLOT)
    appointments.complete(conn, kept["id"], now=SLOT + timedelta(minutes=15))
    appointments.mark_no_show(conn, missed["id"], now=SLOT + timedelta(minutes=40))
    rates = reports.no_show_rates(conn, date(2026, 3, 3), date(2026, 3, 3))
    assert [(r["name"], r["completed"], r["no_shows"], r["no_show_bps"]) for r in rates] == [("Dr Ayesha Khan", 1, 1, 5000)]

