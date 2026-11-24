import pytest

from clinic_lite import billing, imports, staff
from clinic_lite.errors import Unauthorized
from conftest import NOW

def test_a_corrected_price_list_is_not_taken_for_the_old_one(conn):
    imports.import_services(conn, "code,name,price\nDRS,dressing,Rs 500\n", filename="prices.csv", now=NOW)
    report = imports.import_services(conn, "code,name,price\nDRS,Dressing,Rs 500\n", filename="prices-fixed.csv", now=NOW)
    assert (report["updated"], billing.get_service(conn, "DRS")["name"]) == (1, "Dressing")

