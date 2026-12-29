"""`new` makes the role `odoo` and an empty database `odoo_new` for it, or exits 3
if there is a database `odoo`. `done` gives the new one that name."""
import os
import sys

import psycopg2
from psycopg2 import sql

# The server and its superuser come from PGHOST, PGPORT, PGUSER and PGPASSWORD.
db = psycopg2.connect(dbname="postgres")
db.autocommit = True
cr = db.cursor()


def exists(table, column, name):
    cr.execute(sql.SQL("SELECT 1 FROM {} WHERE {} = %s").format(sql.Identifier(table), sql.Identifier(column)), [name])
    return bool(cr.fetchone())


if sys.argv[1] == "new":
    if exists("pg_database", "datname", "odoo"):
        sys.exit(3)
    verb = "ALTER" if exists("pg_roles", "rolname", "odoo") else "CREATE"
    cr.execute(sql.SQL(verb + " ROLE odoo LOGIN PASSWORD {}").format(sql.Literal(os.environ["ODOO_DB_PASSWORD"])))
    # What a run that was stopped has left.
    cr.execute("DROP DATABASE IF EXISTS odoo_new WITH (FORCE)")
    cr.execute("CREATE DATABASE odoo_new OWNER odoo ENCODING 'UTF8' LC_COLLATE 'C' TEMPLATE template0")
else:
    cr.execute("ALTER DATABASE odoo_new RENAME TO odoo")
