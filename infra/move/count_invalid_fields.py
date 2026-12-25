#!/usr/bin/env python3
import argparse

from copy_db import Server

RULES = {
    "nik": "^[0-9]{16}$",
    "nisn": "^[0-9]{10}$",
    "npsn": "^[0-9]{8}$",
    "postalCode": "^[0-9]{5}$",
    "phone": "^08[0-9]{8,11}$",
    "email": r"^[a-z0-9_'+-]+(\.[a-z0-9_'+-]+)*@([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}$",
}
COLUMNS = {
    "identity": {
        "profiles": {"nik": "nik", "email": "email", "phone": "phone"},
        "school_units": {"npsn": "npsn", "email": "email"},
        "addresses": {"postal_code": "postalCode"},
    },
    "student": {
        "students": {"nisn": "nisn", "previous_school_npsn": "npsn"},
        "parents": {"nik": "nik", "email": "email", "phone": "phone"},
    },
    "admission": {
        "admission_applications": {
            "nik": "nik",
            "nisn": "nisn",
            "phone": "phone",
            "email": "email",
            "postal_code": "postalCode",
            "previous_school_npsn": "npsn",
        },
        "admission_application_parents": {"nik": "nik", "phone": "phone", "postal_code": "postalCode"},
    },
}


def count(server, database, table, column, rule):
    pattern = RULES[rule].replace("'", "''")
    sql = f"SELECT count(*) FILTER (WHERE {column} !~ '{pattern}'), count(*) FROM {table} WHERE {column} <> ''"
    invalid, total = server.read(database, sql)[0]
    return int(invalid), int(total)


def main():
    parser = argparse.ArgumentParser(
        description="Count the saved values that the field rules would refuse, without showing them"
    )
    parser.add_argument("--pg", required=True, help="command before psql")
    server = Server(parser.parse_args().pg)
    for database, tables in COLUMNS.items():
        for table, columns in tables.items():
            for column, rule in columns.items():
                invalid, total = count(server, database, table, column, rule)
                print(f"{database}.{table}.{column}: {invalid} of {total}")


if __name__ == "__main__":
    main()
