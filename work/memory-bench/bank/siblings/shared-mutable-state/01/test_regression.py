from datetime import date, datetime, timedelta, timezone

import pytest

from clinic_lite import appointments, billing, imports, reminders, reports
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_one_files_mistakes_do_not_follow_into_the_next(conn):
    bad = imports.import_patients(conn, "name,phone\nHamza Ali,12345\n", filename="bad.csv", now=NOW)
    assert [error["line"] for error in bad["errors"]] == [2]
    good = imports.import_patients(conn, "name,phone\nSana Iqbal,0321-7654321\n", filename="good.csv", now=NOW)
    assert (good["errors"], good["created"]) == ([], 1)

