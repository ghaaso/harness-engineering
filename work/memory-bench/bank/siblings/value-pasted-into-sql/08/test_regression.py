from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, billing, imports, patients, reminders, scheduling, staff
from conftest import NOW

UTC = timezone.utc
SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=UTC)  # Tuesday 09:00 in Karachi

def test_a_file_named_with_an_apostrophe_is_imported(conn):
    text = "code,name,price\nDRS-1,Dressing,Rs 800\n"
    report = imports.import_services(conn, text, filename="Dr D'Souza's prices.csv")
    batch = conn.execute("SELECT filename FROM import_batches WHERE id = %s", (report["batch_id"],)).fetchone()
    assert batch["filename"] == "Dr D'Souza's prices.csv"

