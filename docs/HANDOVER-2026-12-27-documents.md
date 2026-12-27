# Handover, 2026-12-27: the document of a move

Where to go on. The branch is `claude/qweb`; `main` of 2026-12-27 is merged into it.

## Done and merged

- ruff #223 (bytes, `chr`), #224 (lazy generators, `NamedTuple`, `[slice] apart`, primitives).
- odoo-rs #130 (`onchange`, a bill from a mail), #131 (notifications).

## Done, not merged

- **ruff #225** `claude/module-generators`: follow-up to the review of #224. No open
  threads when this was written. odoo-rs does not need it.
- **odoo-rs `claude/qweb`**, its pull request is open: the document of a move as HTML, its
  parity script, the PDF refused as Odoo does, the import mixin, the database's own
  words for a row that it refuses.

Evidence for `claude/qweb`:

| What | Result | Measured on |
|---|---|---|
| `cargo test --workspace` | 61 groups ok | the branch as it is |
| `method_parity.sh` | 2,483 calls: 2,272 the same, 54 unsupported, 157 overridden, 0 different | the same |
| `document_parity.sh` | 404 documents: 402 the same, 2 refused (French) | the same |
| Seeds A to G | 282,315 rows, 0 differences | before the last commits (PDF, import, database errors) |

## Start here

1. The reviews of ruff #225 and of the pull request of `claude/qweb`. Read the last
   answer in each thread, also in those that are resolved: twice a finding went on there.
2. Seeds A to G once more on `main` when both are merged.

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
