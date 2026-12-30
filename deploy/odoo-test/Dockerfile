# syntax=docker/dockerfile:1
# Makes a database of Odoo with made-up invoices, to look at with od-web: see
# README.md. It runs once and leaves nothing running.
FROM python:3.12-slim-bookworm
# What Odoo's requirements are built with.
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential git libffi-dev libjpeg-dev libldap2-dev libpq-dev libsasl2-dev libssl-dev libxml2-dev libxslt1-dev zlib1g-dev \
 && rm -rf /var/lib/apt/lists/*
# The commit that the methods are compiled from.
ARG ODOO=9cd6f090a8a21d9531c70ceec7f5c51271e24168
RUN git init -q /odoo && cd /odoo && git fetch -q --depth 1 https://github.com/odoo/odoo "$ODOO" && git checkout -q FETCH_HEAD && rm -rf .git \
 && pip install --no-cache-dir -r requirements.txt
RUN useradd --create-home odoo
COPY deploy/odoo-test/database.py deploy/odoo-test/seed.py deploy/odoo-test/run.sh /job/
USER odoo
CMD ["bash", "/job/run.sh"]
