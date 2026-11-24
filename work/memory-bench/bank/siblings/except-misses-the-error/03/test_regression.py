from datetime import datetime, timedelta, timezone

from clinic_lite import appointments, imports, reminders
from conftest import NOW

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi


class GatewayError(Exception):
    pass


def failing_gateway(channel, to, body):
    raise GatewayError("503 Service Unavailable")

def test_a_bad_price_is_reported_with_its_line(conn):
    text = "code,name,price\nDRS,Dressing,Rs 500\nINJ,Injection,Rs 12.345\n"
    report = imports.import_services(conn, text, filename="prices.csv", now=NOW)
    assert ([e["line"] for e in report["errors"]], report["created"]) == ([3], 1)

