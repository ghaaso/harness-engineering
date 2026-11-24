from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, billing, patients, reports
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


def issued_invoice(conn, patient, when):
    draft = billing.open_invoice(conn, patient["id"], now=when)
    billing.add_line(conn, draft["id"], description="Dressing", unit_paise=80_000, taxable=False)
    return billing.issue(conn, draft["id"], now=when)

def test_a_patient_born_in_april_1990_is_35_in_march_2026():
    assert patients.age_on(date(1990, 4, 3), date(2026, 3, 2)) == 35

