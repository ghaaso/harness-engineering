from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_missed_visit_counts_in_the_no_show_rate(conn, doctor, patient, other_patient):
    seen = appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    appointments.check_in(conn, seen["id"], now=SLOT - timedelta(minutes=5))
    appointments.complete(conn, seen["id"], now=SLOT + timedelta(minutes=10))
    missed = appointments.book(conn, other_patient["id"], doctor["id"], SLOT + timedelta(minutes=15), now=NOW)
    appointments.mark_no_show(conn, missed["id"], now=SLOT + timedelta(minutes=45))
    [row] = reports.no_show_rates(conn, date(2026, 3, 3), date(2026, 3, 3))
    assert (row["completed"], row["no_shows"], row["no_show_bps"]) == (1, 1, 5_000)

