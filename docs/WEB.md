# Pages of an Odoo database

`od-web` serves the moves of an Odoo database to whoever may see them. In the
middle are two halves, as in a mail program: on the left the list and the form of
the move that is open, on the right its document. The rail has the ways from
there: the invoice, the proforma, the electronic invoice as a file. The zones and
their widths are those of `a2ui-layout` (210 px, two halves, 70 px), the colours
those of `a2ui-theme`. The address says what a page shows, so there is no script.

Nothing is written. Each page is asked for in a transaction that is rolled back.

## Who sees what

1. **Who it is** says an OpenID Connect provider such as ZITADEL, by the
   authorization code flow with PKCE: the crate `web-login` of
   `openproject-nexgen-rs`, on `ogar-oidc` and `ogar-auth`. Without a sign-in only
   `/health` and the style sheets answer.
2. **What of a class** says `ogar-rbac`: a role that `ODOO_WEB_ROLES` names may
   read moves, with the fields of `crates/od-web/data/pages.conf`. The mask of
   fields is over their places in the codebook, for each of the two graphs of a
   move. It decides what the template shows, which ways the rail has, and whether
   their addresses answer.
3. **Which records** says Odoo: the role reads as a user of the database, with
   the access rights, record rules and companies of that user. It cannot be the
   superuser.

What a page asks of moves it asks by address, `ON :: DO`: `0x0202_FADD` searches,
`0x0202_F940` gives the electronic invoice. The report has no class yet and is
called by its name.

## Settings

All names start with `ODOO_WEB_`, so nothing that was set for another program is
taken up. Whatever is missing stops the start and is named; no value is said.

| Variable | |
|---|---|
| `ODOO_WEB_DATABASE` | connection string of the database; there is no TLS, so in a private network |
| `ODOO_WEB_ROLES` | `<role>=<user id>`, with commas; a role is a key of the provider's project, or `<organization id>/<key>` |
| `ODOO_WEB_OIDC_ISSUER` | the provider, `https://…` |
| `ODOO_WEB_OIDC_CLIENT_ID` | the client there |
| `ODOO_WEB_OIDC_REDIRECT_URL` | `https://<host>/auth/callback`, as the client has it |
| `ODOO_WEB_OIDC_CLIENT_SECRET` | only for a confidential client |
| `ODOO_WEB_SESSION_KEY` | 32 bytes, as base64 or hex; without it sessions end at a restart |
| `ODOO_WEB_FILESTORE` | directory with Odoo's files of the database |
| `ODOO_WEB_THEME` | a theme of `a2ui-theme`; `brand` without it |
| `PORT` | 8080 without it |

A document with a logo that is in Odoo's filestore needs that directory. Odoo can
keep its files in the database instead (`ir_attachment.location` = `db`).

On Railway it is a service of its own with `railway.web.toml`, so that it holds
no variable of another one.

On this machine, without a provider:
`cargo run -p od-web --example local -- "<connection string>" <user id> [<filestore>]`.

## Limits

- What the database has and is not here yet is said on the page, and where in the log.
- Odoo makes the styles of its documents of the sources of all addons. Here
  `assets/document.css` has the classes that they use: the HTML is Odoo's to the
  character, the look is not.
- A PDF is what the browser prints.
- `od-web` is AGPL-3.0-only, because `web-login` is. `od-server` does not link it.
