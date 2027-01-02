# Pages of an Odoo database

`od-web` serves the moves, payments, contacts and products of an Odoo database to whoever
may see them. In the middle are two halves, as in a mail program: on the left the list and the
form of the move that is open, on the right its document. A payment, a contact or a product
has no document, and its form is on the right. The rail has the ways from
there: the invoice, the proforma, the electronic invoice as a file. The zones and
their widths are those of `a2ui-layout` (210 px, two halves, 70 px), the colours
those of `a2ui-theme`. The address says what a page shows, so there is no script.

## Lists

Which lists there are is Odoo's to say. `harvest/views/menus.tsv` has those of
moves, payments, contacts and products from its menu, by `scripts/oracle/export_menus.py`: what each is called and stands under
in every language, the groups that see it, what it finds, the columns that nobody has to
ask for, with their groups, what it is searched by, its filters, its model and its context,
which makes Odoo put customers first in the list of customers.
`shelf=` in `pages.conf` only gives each a word in the address. A date is written as the
language of the user has it.

`scripts/oracle/menus_parity.sh <database>` compares the pages with Odoo for five users
with different rights: the menu, the headings, the columns, which records there are and in
which order, every cell and every link, which of them each filter and text finds, and who
may make a move or change one.

Above the list are the search field and the filters of Odoo's search view. A page of a
list without `filter` in its address has the filters that are set when somebody opens
it. Of the filters of a group one has to hold, and of every group; the text holds
besides. Which moves a text finds is the domain that the view names for it, and the
compiled ORM searches by it. A filter is there for the groups that see it, and only when
the addon that its field is from is installed.

A filter by a period offers the last three months, the quarters and the last three years.
Several hold beside each other, a month or a quarter in each year that is chosen, and
without a year none does. Which there are on a day, what they stand for, which year comes
with a month, and how they are called in every language is what Odoo's web client says:
`scripts/oracle/export_periods.py` runs it in a browser (`client.cjs`, with Playwright) and
writes `harvest/views/periods.tsv`. The day is the one where the user is, by the time zone in
their preferences. `menus_parity.sh` has the search of Odoo's client take the same clicks, and compares
what is offered, chosen and found after each.

Not here yet: to group lines, to search by one field, to choose
other columns or another order, the buttons in a line, the pictures, activities, stars and counts
that Odoo has in lines, the cards that it shows of contacts first, and that Odoo's client says of a
due date how many days are left.

## The open move

Below the list are the buttons of the move, for whoever may press them. Only a
button writes: each page is asked for in a transaction that is rolled back.

Below its form are the tabs with lines that Odoo's form has: the invoice lines, and the
journal items for whoever may see them. `harvest/views/account_move_lines.py` says when
there is which tab and column, taken from Odoo's view by `scripts/oracle/export_buttons.py`
and compiled. What Odoo's client adds to that is in `crates/od-invoice/src/lines.rs`: a
section has its name and what its lines add up to, a line with a product says its name
once, and a number has the digits of its field. `menus_parity.sh` compares the lines of
the first moves of each list, and of two that have sections, notes and long prices.

Below the invoice lines is what the move comes to: before tax, by group of taxes, with
rounding, in total, what is paid by which date and what is still due. Odoo's compiled
`_compute_tax_totals` and `_compute_payments_widget_reconciled_info` say the amounts, the
view who sees them.

Not here yet: the analytic distribution, the payments that Odoo offers to set against an
invoice, and to change a line.

## The open payment, contact or product

On the right is Odoo's form as it is for this user, without what is empty in it: its head,
then tab by tab, and as lists the addresses of a contact, the variants of a product and its
prices, for whoever has those in Odoo. `harvest/views/account_payment_form.*`,
`res_partner_form.*` and `product_template_form.*` have it, by the same program as that of a move (see below), and so
it is decided which field there is, for whom and when, and what it is called. An address is
in the order of the country of the company, which Odoo's compiled `_view_get_address` says.
Which of the fields a role sees at all says `ogar-rbac`, as with moves. Above it are the
buttons of a payment.

`menus_parity.sh` compares all of that for the first records of each list, for payments of
every state, for firms with addresses, bank accounts and tags, and for products of each type
with variants and prices.

Not here yet: pictures, with the code to pay with among them, and the counts that lead to
other lists.

## Buttons

Which there are is what Odoo's form has at that moment: `harvest/views` has the
condition of each button, its groups, its context and its captions, taken from
Odoo's view by `scripts/oracle/export_buttons.py` and compiled. `do=` in
`pages.conf` names those that the pages offer: posting, paying, a credit note, back to
draft, cancelling, sending, locking and marking as reviewed, and of a payment confirming,
validating, rejecting, back to draft, cancelling and whether it was sent. The others open a window of Odoo's
client.

A button is a form that is sent (`POST /moves/<company>/<list>/<id>/<method>`), and
does its method at its address, `ON :: DO`, as `0x0202_F90A` posts: ON is the class
with this move, DO the arm, and WHEN is that somebody presses. The server asks
once more whether the move has the button, so an old page does nothing. What Odoo
does then is kept as a whole or not at all, and its refusal is shown in its own words.
When others write at the same time it is tried up to five times, as Odoo does.
When nobody says in time whether it was kept, the page says that this is not known.

Before Odoo posts a move whose amount or date is not what the partner's others have
it asks, and so does the page: with the words of Odoo's window in the user's language
(`harvest/views/validate_account_move.tsv`, by `scripts/oracle/export_question.py`)
and its boxes. Until somebody confirms nothing is kept, and the move stays a draft.
A ticked box is Odoo's to keep, as that this partner's amounts are never asked about
again.

The windows of a payment, of a credit note and of an invoice that is sent are Odoo's too
(`harvest/views/account_payment_register.*`, `account_move_reversal.*` and
`account_move_send_wizard.*`, by `scripts/oracle/export_windows.py`): which fields there are, when, which can be
changed, what each can be, and which buttons there are at the end. A page keeps nothing but the changes that somebody
made, one after the other. The server opens the window anew, makes them again as
Odoo's client does, with an `onchange` for each, and refuses what the window does not
offer. "Neu berechnen" shows what follows from a change. When Odoo changes more than
what somebody changed, the page shows that before anything is done. After a credit
note the page shows the move that was made, as Odoo does.

A form is taken only when the browser says that it is from a page of this server
(`Sec-Fetch-Site: same-origin`). One that does not say so may only read.

The log has who pressed what on which move and how that ended, by numbers only.

## New moves, payments, contacts and products, and editing

"Neu" above a list and "Bearbeiten" beside the buttons open the form of a move
(`GET /forms/<company>/<list>/new` or `/<id>`), with the document as it is kept on the
right. They are there for a role with `+act` whom Odoo lets make or change moves, and
without that their addresses answer as if there were nothing. A new move is of the type
that Odoo's menu makes there.

The form is Odoo's (`harvest/views/account_move_form.*`, by `scripts/oracle/export_form.py`):
which fields and columns there are, whom they are for, what each can be, and when one is
hidden, fixed or needed. Its conditions, domains and contexts are compiled like Odoo's code.
So of a posted move only that can be changed which Odoo's form leaves open.
`crates/od-invoice/src/form.rs` does what Odoo's client does: it holds the values, asks
`onchange` after each change, sends what was changed, and has the move created or written.

A page has no script. "Neu berechnen", a button that adds a line and the one that takes it
away send the page, and the server answers with what follows. What the client would hold is
in the page meanwhile (`state`), and nothing is kept in the server or the database. Nobody
needs to trust it: whoever changes it asks for no more than with a request of their own to
Odoo, and Odoo's rights and checks are asked when it is written. "Speichern" first makes the
changes and then writes. When something is not clear, such as a name that nothing has, or
Odoo refuses it, nothing is kept and the page comes back with what was written and the reason.

Of a relation with up to 80 records the page has a list, and of one with more a field for
the name, with up to 300 to choose from. Not there are the fields whose widget is a program
of its own: the analytic distribution, tags, and the order of the lines by hand. The
columns that Odoo's client shows only to who asks for them come with "Alle Spalten". A note with
more than paragraphs is shown and cannot be changed.

A payment has the form of Odoo in the same way (`harvest/views/account_payment_form.*`), and
opens with what its list gives a new one: one received from a customer, or one sent to a
supplier. `FORM_MODEL=account.payment scripts/oracle/form_parity.sh <database>` compares
what is written with Odoo.

A contact has the form of Odoo too (`harvest/views/res_partner_form.*`), with the addresses
and people below it as lines. A new one is a customer or a supplier, as its list says, and
`FORM_MODEL=res.partner` compares it with Odoo. Which numbers a country gives to who pays
taxes is checked by Odoo's `base_vat` and by `python-stdnum` (`vendor/python/stdnum`), both
compiled, where the database has that addon. A telephone number is written as Odoo writes
it. The server of the EU is not asked whether a tax number exists. Not here yet: the bank
accounts and the picture of a contact, which stay as they are.

Whether a contact is in the Peppol network Odoo asks its own server, where the database has
`account_peppol`: when the number or the format of the contact changes, and once when an
invoice is sent that was never looked up for. That tells the server the number. Here it is asked
only with `ODOO_WEB_PEPPOL_LOOKUP=on`, and no other server is asked with it either. Without
it such a contact stays "not verified", which is what Odoo says before it has asked, and
nothing is offered that needs the network. What Odoo found out earlier stays
until the number or the format changes.

A product has the form of Odoo as well (`harvest/views/product_template_form.*`), with its
attributes and its prices as lines; `FORM_MODEL=product.template` compares it with Odoo. The
tab that is open there stands above them. A change of the attributes makes, keeps, archives
or deletes variants as Odoo does, which tries to delete one first and archives it where
something still leads to it. A time, as from when to when a price holds, is asked for and
shown on the clock of the user; the zones are those of PostgreSQL. A description that is
there in several languages keeps its translations: `BaseString.write` finds the terms that
stay or are nearly the same (`harvest/registry/terms.py`, and Python's `difflib` in
`vendor/python/close.py`), for HTML as tidy as Odoo's editor leaves it. Any other is refused.
Not here yet: the picture of a product and its star. A price for a variant that the same
change deletes is refused here by the database, and in Odoo because the variant is not there.

Odoo's client reads the whole form again after it is written, which computes some values
earlier. So where a bank account of the contact got no other value, who wrote it last can
be somebody else here than in Odoo.

Whoever is made responsible for a move of somebody else is told so by Odoo, with a mail in
its queue, and so here. One who reads messages in Odoo's inbox is told by `discuss.Store`,
which is not compiled, so that is refused as below.

## Preview and print

"Vorschau" and "Drucken" are buttons of Odoo's form too, there when it has them. They
only read (`see=` in `pages.conf`), so whoever may read has them: the first leads to the
document on a page of its own, the second to its PDF (`/documents/<company>/<id>/invoice?file=1`).

The PDF is the document that Odoo's template makes for `report_type` "pdf", of the report
that is the journal's or the customer's, with Odoo's paper format and its name for the
file. Odoo gives that to `wkhtmltopdf`. Here no other program runs:
`crates/od-invoice/src/print.rs` reads the HTML as a page of `ogar-doc-ir`, with the
address in its window of the DIN 5008 letter, and `ogar-render-ferroreport` prints it.
The content is Odoo's to the letter, the look is not.

Below the lines of an invoice stands how it was paid, and what else could pay it, as in
Odoo: payments and credit notes of the customer that are not used up, each with a button
that adds it (`js_assign_outstanding_line`). A payment opens to what Odoo's window says of
it, with a button that undoes it (`js_remove_outstanding_partial`) and a link to its
record. A page sends which one with the button, and only one that the invoice has at that
moment is taken. When they are shown, and to whom, is read from Odoo's view, and
`DOCUMENT_BUTTONS=1` compares them for every move.

A payment has the receipt that Odoo's menu to print has for it, under the name of Odoo's
report (`/documents/<company>/<id>/receipt?file=1`): what was paid, how, and each invoice
with what is left of it. `DOCUMENT_RECEIPTS=1` compares those instead. An addon that changes
payments, as one that prints checks, is refused as a whole, like any that nobody reviewed.
One that changes what an invoice is printed with has no receipts here either: both share the
letterhead and read the invoice.

`DOCUMENT_PDF=1 scripts/oracle/document_parity.sh <database> <its filestore>` compares the
HTML with Odoo's, prints each document, and looks whether every letter of it is in the
PDF.

## Sending

"Senden" makes what Odoo makes: the PDF of the invoice, the electronic invoice in the format
of the customer, and with Factur-X the one in the other. They are kept as the invoice's own
files, in the filestore where there is one, or else in the database.

Nothing leaves here, by mail or by post. Odoo puts a mail or a letter into a queue, and a
server sends it. As long as nobody does that here, the window does not offer either
(`Context::sends`), so that nothing is left lying, and nothing is said to be sent that is not.
What the mail would be is Odoo's too and is compared with it ([INVOICES.md](INVOICES.md)).

The window does not open for a French company, whom Odoo tells there which addon the
network of its country needs.
Sending is refused, and nothing is changed, where an internal user who reads messages in
Odoo's inbox follows the invoice: what Odoo tells that user's browser then
(`odoo.addons.mail.tools.discuss.Store`) is not compiled.

An administrator whose company has no layout for its documents is asked for one by Odoo
before. That window is not here, and the one for sending opens at once, as for everybody else.

## Who sees what

1. **Who it is** says an OpenID Connect provider such as ZITADEL, by the
   authorization code flow with PKCE: the crate `web-login` of
   `openproject-nexgen-rs`, on `ogar-oidc` and `ogar-auth`. Without a sign-in only
   `/health` and the style sheets answer. `/health` says that the
   server is ready once it has shown some pages to nobody (at most 20 seconds after the
   start), so that the first who comes does not wait for what each thread works out once.
2. **What of a class** says `ogar-rbac`: a role that `ODOO_WEB_ROLES` names may
   read moves, with the fields of `crates/od-web/data/pages.conf`, and payments,
   contacts and products, with those of Odoo's forms and lists. With `+act` it
   may also press buttons and fill in forms (`Act` on the class of a move), and without it there are
   none and their addresses answer as if there were nothing. The mask of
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
| `ODOO_WEB_ROLES` | `<role>=<user id>`, with commas, or `<role>=<user id>+act` for one that may press buttons, make moves and change them; a role is a key of the provider's project, or `<organization id>/<key>` |
| `ODOO_WEB_OIDC_ISSUER` | the provider, `https://…` |
| `ODOO_WEB_OIDC_CLIENT_ID` | the client there |
| `ODOO_WEB_OIDC_REDIRECT_URL` | `https://<host>/auth/callback`, as the client has it |
| `ODOO_WEB_OIDC_CLIENT_SECRET` | only for a confidential client |
| `ODOO_WEB_SESSION_KEY` | 32 bytes, as base64 or hex; without it sessions end at a restart |
| `ODOO_WEB_FILESTORE` | directory with Odoo's files of the database; what is made when an invoice is sent is written there |
| `ODOO_WEB_THEME` | a theme of `a2ui-theme`; `brand` without it |
| `ODOO_WEB_STORAGE` | where pages are read from: `postgresql`, also without it, or `lance-graph` for the lanes in front of it ([STORAGE.md](STORAGE.md)); `lance-graph=compare` asks both and shows no page where they differ |
| `ODOO_WEB_PEPPOL_LOOKUP` | `on` asks Odoo's server whether a contact is in the Peppol network, which tells it the number of the contact; `off`, also without it, asks nobody |
| `PORT` | 8080 without it |

A document with a logo that is in Odoo's filestore needs that directory. Odoo can
keep its files in the database instead (`ir_attachment.location` = `db`).

On Railway it is a service of its own, so that it holds no variable of another
one, with the Dockerfile path `Dockerfile.web`. The rest is in `railway.toml`,
which holds for od-server too. `deploy/odoo-test` makes a database with made-up
invoices to try it with.

On this machine, without a provider:
`cargo run -p od-web --example local -- "<connection string>" <user id> [<filestore>]`.

## How long a page takes

A page is one session of Odoo's compiled methods in a transaction: the list, the open
move and its buttons together. What is the same for every session is read once for the
process: Odoo's fields and what depends on them, and the patterns of `re`. Records that
were found together are read together, as Odoo reads them, and each statement goes to
the database and back once.

Whether the user may read them is asked for all of them at once too, and what came along
with others counts as read only after that.

Measured on 2026-12-30 with 32 invoices on a machine with the database on it: a list
with an open invoice asks 20 statements and takes about 0.05 s, and 0.6 s before records
were read together. The first page of a thread takes about 0.2 s. The first page of a
process, and the first after Odoo said that its models or rights changed, asks 45
statements (see [STORAGE.md](STORAGE.md)). Each statement is a way to the database and
back, so it takes longer where that is far. The lanes answer
rows by their id and searches of one table; what is left are mostly many2many lists and
translated names.

## Limits

- Odoo's client reads a form again in the transaction that saves it, which computes some
  values before others. Bank accounts of a contact can then say that the user changed them
  though nothing in them is another value. Here nothing is read again, so they do not.
- Where Odoo opens another window after a button, as the one that offers to post the
  bills of a vendor without asking, the page only says so.
- Everybody with a role is the same user in Odoo, also in the chatter.
- Which buttons there are is Odoo's view with the addons that this repository knows.
- A database with the Sales app is not opened: 25 of its rules change what is done to moves,
  and none of them is here. So lines of invoices have no product column yet, which Odoo only
  shows with that app; the condition for it is compiled.
- What the database has and is not here yet is said on the page, and where in the log.
- Odoo makes the styles of its documents of the sources of all addons. Here
  `assets/document.css` has the classes that they use: the HTML is Odoo's to the
  character, the look is not.
- A printed text has one style, so a word in bold inside of one is not in bold. The font
  is DejaVu Sans, and a document with a letter that it does not have, as a Chinese one, is
  not printed: the page says which letter it is. In a language that is written from right to
  left the page is laid out as in the others.
- The window of a payment has no QR code, and it does not lead to the bank accounts or
  partners of a warning.
- `od-web` is AGPL-3.0-only, because `web-login` is. `od-server` does not link it.
