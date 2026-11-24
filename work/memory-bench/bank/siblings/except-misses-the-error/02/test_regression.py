from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


class GatewayError(Exception):
    pass


def failing_gateway(channel, to, body):
    raise GatewayError("503 Service Unavailable")

def test_a_bad_row_is_reported_and_the_rest_checked(conn):
    text = "name,phone\nZainab Bibi,0300-1112233\nAli Raza,12345\nSara Khan,0321-5556677\n"
    report = imports.import_patients(conn, text, filename="old.csv", now=NOW)
    assert ([e["line"] for e in report["errors"]], report["created"]) == ([3], 2)

