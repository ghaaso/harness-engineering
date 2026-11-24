from datetime import date, datetime, timedelta, timezone

from clinic_lite import appointments, money, reports, scheduling
from conftest import NOW, weekday_hours

SLOT = datetime(2026, 3, 3, 4, 0, tzinfo=timezone.utc)  # Tuesday 09:00 in Karachi
TUESDAY = date(2026, 3, 3)


def completed(conn, doctor, patient, at):
    visit = appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)
    appointments.check_in(conn, visit["id"], now=at - timedelta(minutes=5))
    return appointments.complete(conn, visit["id"], now=at + timedelta(minutes=10))


def missed(conn, doctor, patient, at):
    visit = appointments.book(conn, patient["id"], doctor["id"], at, now=NOW)
    return appointments.mark_no_show(conn, visit["id"], now=at + timedelta(minutes=30))

def test_a_twenty_minute_doctor_with_two_visits_in_twelve_slots(conn, patient, other_patient):
    doctor = scheduling.create_doctor(conn, "Dr Hina Baig", tz="Asia/Karachi", fee_paise=250_000, slot_minutes=20)
    weekday_hours(conn, doctor["id"])
    completed(conn, doctor, patient, SLOT)
    completed(conn, doctor, other_patient, SLOT + timedelta(minutes=20))
    report = reports.doctor_day(conn, doctor["id"], TUESDAY)
    assert (report["slots"], report["completed"], report["utilisation_bps"]) == (12, 2, 1_666)

