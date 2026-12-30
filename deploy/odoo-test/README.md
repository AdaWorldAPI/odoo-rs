# A database to try od-web with

`Dockerfile` is a job. It installs Odoo with `account` and `l10n_de` at the commit
that the methods here are compiled from, and enters a made-up company with 48
invoices, credit notes and bills, German and with SKR03. od-web can then show it
(`docs/WEB.md`).

Build it in the root of the repository:

```sh
docker build -f deploy/odoo-test/Dockerfile -t odoo-test .
```

| Variable | What |
| --- | --- |
| `PGHOST`, `PGPORT` | the PostgreSQL server |
| `PGUSER`, `PGPASSWORD` | its superuser, who makes the role and the database |
| `ODOO_DB_PASSWORD` | the password that the new role `odoo` gets |

The job makes the role `odoo` and its database `odoo`. If there is one of that
name, it does nothing. It builds the database as `odoo_new` and renames it at the
end, so one that was stopped halfway is made again.

od-web's `ODOO_WEB_DATABASE` is then `host=… user=odoo password=… dbname=odoo`, and
the user to act as is 2, "Erika Beispiel", an accountant of the company. That
user's password in Odoo is random and not kept anywhere.

As a service of Railway: Dockerfile path `deploy/odoo-test/Dockerfile`, restart
policy "never", and no address. `railway.toml` asks every service for `/health`,
which a job does not answer: run it from a branch without that file, and remove
the service when it has run.
