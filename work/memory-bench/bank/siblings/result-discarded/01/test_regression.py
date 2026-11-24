import pytest

from clinic_lite import imports, money, scheduling
from clinic_lite.errors import ValidationError
from conftest import NOW

def test_a_file_saved_by_excel_with_a_byte_order_mark_imports(conn):
    report = imports.import_patients(conn, "﻿name,phone\nHamza Ali,0300-1234567\n", filename="excel.csv", now=NOW)
    assert (report["errors"], report["created"]) == ([], 1)

