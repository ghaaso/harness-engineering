from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, patients, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_bill_sixteen_days_past_due_is_in_the_first_age_band(conn, patient):
    old = issued_invoice(conn, patient, NOW)  # due 16 March
    new = issued_invoice(conn, patient, datetime(2026, 3, 25, 6, 0, tzinfo=timezone.utc))  # due 8 April
    report = reports.outstanding(conn, date(2026, 4, 1))
    assert [(row["number"], row["days_overdue"], row["bucket"]) for row in report["invoices"]] == [
        (old["number"], 16, "1-30"), (new["number"], 0, "current")]

