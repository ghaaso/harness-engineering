from datetime import datetime, timezone

from clinic_lite import appointments, billing, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_two_invoices_in_a_year_are_numbered_one_after_the_other(conn, patient):
    first = issued(conn, patient, 80_000)
    second = issued(conn, patient, 50_000)
    assert (first["number"], second["number"]) == ("INV-2026-00001", "INV-2026-00002")

