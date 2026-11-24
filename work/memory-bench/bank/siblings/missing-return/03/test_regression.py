from clinic_lite import billing, patients, staff
from conftest import MANAGER_PIN, NOW

def test_a_manager_can_give_a_desk_member_a_new_pin(conn, manager):
    desk = staff.create(conn, "Imran Qureshi", role="desk", pin="7391")
    fresh = staff.reset_pin(conn, desk["id"], "5820", manager_id=manager["id"], manager_pin=MANAGER_PIN, now=NOW)
    assert (fresh["name"], fresh["failed_attempts"], fresh["locked_until"]) == ("Imran Qureshi", 0, None)

