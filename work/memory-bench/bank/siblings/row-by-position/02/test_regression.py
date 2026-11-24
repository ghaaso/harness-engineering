import pytest

from clinic_lite import billing, imports
from conftest import NOW


def invoice(conn, patient, amount):
    draft = billing.open_invoice(conn, patient["id"], now=NOW)
    billing.add_line(conn, draft["id"], description="Procedure", unit_paise=amount, taxable=False)
    return billing.issue(conn, draft["id"], now=NOW)

def test_an_import_records_its_batch(conn):
    report = imports.import_patients(conn, "name,phone\nHamza Ali,0300-1234567\n", filename="march.csv", now=NOW)
    batch = conn.execute("SELECT id, filename, row_count FROM import_batches").fetchone()
    assert (report["batch_id"], batch["filename"], batch["row_count"]) == (batch["id"], "march.csv", 1)

