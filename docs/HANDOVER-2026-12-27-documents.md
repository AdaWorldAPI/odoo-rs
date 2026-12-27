# Handover, 2026-12-27: the document of a move

Where to go on. The branch is `claude/qweb`; `main` of 2026-12-27 is merged into it.

## Done and merged

- ruff #223 (bytes, `chr`), #224 (lazy generators, `NamedTuple`, `[slice] apart`, primitives).
- odoo-rs #130 (`onchange`, a bill from a mail), #131 (notifications).

## Done, not merged

- **ruff #225** `claude/module-generators`: follow-up to the review of #224. No open
  threads when this was written. odoo-rs does not need it.
- **odoo-rs `claude/qweb`, no pull request yet**: the document of a move as HTML, its
  parity script, the PDF refused as Odoo does, the import mixin, the database's own
  words for a row that it refuses.

Evidence for `claude/qweb`:

| What | Result | Measured on |
|---|---|---|
| Seeds A to G | 282,315 rows, 0 differences | before the last four commits (PDF, import, database errors) |
| `document_parity.sh` | 404 documents: 402 the same, 2 refused (French) | the same |
| `method_parity.sh` | 2,483 calls: 2,236 the same, 90 unsupported, 157 overridden, 0 different | the same |
| `cargo test --workspace` | 61 groups ok | the same |
| `od-generated`, `od-invoice`, `od-orm`, `od-ontology` | ok but for two counts | after them; the counts were corrected, the two tests not run again |

## Start here

1. `cargo test --workspace` on `claude/qweb` (it needs ruff `main` with #224, which is there).
2. `scripts/oracle/method_parity.sh <database>` again and put its numbers into
   `docs/INVOICES.md`. Expected, not measured: about 54 unsupported and 0 different. The
   run of 2026-12-27 was stopped before its end.
3. Seeds A to G and `document_parity.sh` once more, then the pull request.
4. ruff #225: look at the review, merge when green. Read the last answer in each
   thread, also in those that are resolved: twice a finding went on there.

## Open

- The link for paying in the portal: `payment.link.wizard` (payment, account_payment,
  sale) needs its fields in the registry, which is exported from a database with
  `account` only, and `hmac.new` in the polyfill. The code besides needs `reportlab`.
- Templates in other languages: `export_templates.py` writes `en_US` only.
- Sending: `mail.template._render_lang` and what comes after it. In the database that is
  compared it leads into `account_peppol`, which is not compiled.
- A PDF itself: Odoo gives the HTML to `wkhtmltopdf`, which is not started here.
- `view_mask` positions on the codebook, the print path of `ogar-doc-ir`, the mask in
  the session of a2ui-rs.
