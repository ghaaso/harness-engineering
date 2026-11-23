from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_lines_described_in_plain_words_are_added(conn, patient):
    invoice = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, invoice["id"], description="Doctor's note for school", unit_paise=50_000, taxable=False)
    invoice = billing.add_line(conn, invoice["id"], description="Dressing, 100% cotton", unit_paise=30_000)
    assert [line["description"] for line in invoice["lines"]] == ["Doctor's note for school", "Dressing, 100% cotton"]

