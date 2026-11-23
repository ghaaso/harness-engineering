from clinic_lite import billing, imports, patients
from conftest import NOW

def test_a_price_list_with_lower_case_codes_updates_the_same_services(conn):
    first = imports.import_services(conn, 'code,name,price\nlab-cbc,Complete blood count,"Rs 1,500"\n',
                                    filename="prices-jan.csv", now=NOW)
    assert (first["created"], first["errors"]) == (1, [])
    second = imports.import_services(conn, 'code,name,price\nLab-CBC,Complete blood count,"Rs 1,650"\n',
                                     filename="prices-feb.csv", now=NOW)
    assert (second["created"], second["updated"], second["errors"]) == (0, 1, [])
    assert billing.get_service(conn, "LAB-CBC")["price_paise"] == 165_000

