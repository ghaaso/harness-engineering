from datetime import date, datetime, timezone

import pytest

from clinic_lite import appointments, billing, imports, patients, staff
from clinic_lite.config import env_bool
from clinic_lite.errors import Locked, ValidationError
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_blank_taxable_cell_means_taxable(conn):
    text = "code,name,price,taxable\nDRS-1,Dressing,Rs 800,\nCONS,Consultation,Rs 2000,no\n"
    report = imports.import_services(conn, text, filename="prices.csv")
    assert (report["created"], report["errors"]) == (2, [])
    assert billing.get_service(conn, "DRS-1")["taxable"] is True

