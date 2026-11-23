from datetime import datetime, timezone

from alembic.script import ScriptDirectory

from clinic_lite import appointments, billing, patients, reminders, scheduling
from conftest import NOW, alembic_config

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
HISTORY = [("0001", None), ("0002", "0001"), ("0003", "0002"), ("0004", "0003"),
           ("0005", "0004"), ("0006", "0005"), ("0007", "0006")]


def history():
    newest_first = list(ScriptDirectory.from_config(alembic_config()).walk_revisions())
    return [(r.revision, r.down_revision) for r in reversed(newest_first)]

def test_a_planned_reminder_is_in_urdu(conn, doctor, patient):
    appointments.book(conn, patient["id"], doctor["id"], SLOT, now=NOW)
    reminders.plan(conn, now=NOW)
    assert [row["language"] for row in conn.execute("SELECT language FROM reminders")] == ["ur"]
    assert history() == HISTORY

