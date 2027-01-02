# Invoices

`crates/od-invoice` does in an Odoo database what a user does with invoices and
entries: create, change, post, reset, cancel, reverse, reconcile and undo a
reconciliation, pay them with the wizard, make, change, confirm, cancel and
delete payments, and enter what the bank says: its transactions and statements.
The database is Odoo's own, and afterwards it holds what Odoo would have written.

None of Odoo's accounting rules are written here. `od-generated` has them,
compiled from Odoo's source ([GENERATED-TAX-ENGINE.md](GENERATED-TAX-ENGINE.md)),
from `account.move.action_post` down to what every model inherits from
`BaseModel`. The crates around it stand for what is below that:

- `od-orm` is the ORM: records and their fields, what a change makes due, when
  that is computed and written, and `create`, `write` and `unlink` below the
  models' own. A search is Odoo's own code down to the SQL that it asks. Which
  fields exist, what they depend on, which method checks them and in which order
  a change makes them due is data, exported from Odoo's running registry into
  `harvest/registry`. What an addon adds that Odoo installs in some countries only
  is there as a difference, and applied where the database has it
  (`account_peppol.diff`, `base_vat.diff`, `l10n_be.diff`, and `l10n_din5008.diff` for a
  German or Swiss company, each also as it is with `account_peppol`).
- `od-invoice` runs an action: which Odoo method it is, by its address
  `class :: F###` ([DT64-ON-WHEN-DO-REGISTRY.md](DT64-ON-WHEN-DO-REGISTRY.md)),
  in a transaction of its own, and what is refused beforehand. `harvest/i18n.tsv` has Odoo's
  translations of the texts in the compiled code.

## What is still written by hand

[`harvest/lower/odoo.boundary.tsv`](../harvest/lower/odoo.boundary.tsv) has a row
for each method that Odoo's source defines and something here answers. The
compiler makes the list and stops when a reason is missing:

| Kind | What |
| --- | --- |
| `INSTEAD` | the slice has it, with the reason why it is not used |
| `ORM`, `SQL`, … | the layer of Odoo that defines it: `od-orm` answers |
| `BY_HAND` | what the runtime has a copy of, as `BaseModel.mapped` |

The largest pieces are the fields' conversions, and `create`, `write`, `copy` and
flushing. `[boundary.members]` in `odoo.toml` names what is not compiled of the
fields' classes.

Other addons override some of the compiled methods.
`harvest/lower/odoo.overrides.tsv` lists every such definition in Odoo's tree.
When a database has an addon installed that has one and
`crates/od-invoice/src/reviewed.tsv` does not say why it changes nothing, nothing
is done. `refused.tsv` has the conditions under which an addon's rule matters, and
the few cases of `account` that are not here.

## Presence

Each record and each value has a presence bit, as in `lance-graph-quack`.

| Value | Present | Means |
| --- | --- | --- |
| 0 | yes | a zero |
| 0 | no | NULL, which Python reads as 0, `False` or no record |

NULL and zero are different when a change is looked for and when a row is
written: Odoo writes a computed 0.00 over a NULL. A deletion clears the bits and
the values and leaves the record's position in place, so an id is never used
again. In PostgreSQL the row is deleted, because Odoo does that.

## The command

```sh
od-edit [--filestore <directory>] "<connection string>" <user id> <Python 3 minor> <actions>
```

`actions` has a JSON array on each line, as `Action::parse` reads it:
`["post", [7, 8]]`, `["reset", [7]]`, or `[7, {"ref": "x"}, [["update", 12, {"discount": 5}]]]`
for a change, or `["pay", [7], {"amount": 50}]`, or
`["bank", "transaction", {"company": 1}, {"journal_id": 6, "amount": 100}]`. Each
is a transaction of its own, `REPEATABLE READ`, as in Odoo. The answer is `done` with the ids, `refused` with Odoo's message, or `unsupported`
with what is not here. After the last two nothing is written.

## What was compared (2026-12-27)

`scripts/oracle/edit_parity.sh [invoices] [seed]` lets Odoo and `od-edit` do the
same actions in two copies of a database and compares what was refused, word for
word, and every row of every table with every id, the chatter among them, less
the times of writing and, of a message, its id among mail servers and the time
it was said at. Numbers have the same value; their trailing zeros can differ.
Of entries that share a number, as drafts can, it is not compared which are marked
as the end of a gap, nor of the one after them where some of them are posted and
some are not, nor whether that one was marked once, and each that differs is listed:
Odoo asks for the
neighbours of an entry `ORDER BY sequence_number LIMIT 2`, which of them that
gives is up to PostgreSQL, and two runs of Odoo with one seed differ in it.

| Seeds | Actions | Done | Refused, same message | Rows compared | Differences |
|---|---|---|---|---|---|
| 45 | 32,323 | 24,614 | 7,709 | 1,862,200 | 0 |
| 7 more (2026-12-27) | 3,843 | 2,903 | 940 | 282,315 | 0 |
| 7 with buttons (2026-12-30) | 5,403 | 4,182 | 1,221 | 285,991 | 0 |
| the same with the window that asks (2026-12-30) | 6,578 | 5,289 | 1,289 | 290,508 | 0 |
| the same with that of a payment (2026-12-30) | 6,650 | 5,381 | 1,269 | 292,966 | 0 |
| the same with that of a credit note (2026-12-30) | 6,820 | 5,425 | 1,395 | 294,679 | 0 |
| the same with the buttons of payments (2027-01-01) | 7,525 | 5,926 | 1,599 | 295,957 | 0 |

In the last seven 2,567 of what was done is a button of a form that was pressed. Those of
payments were pressed 705 times, counting what was refused.
61 times the window in which Odoo asks because of an unusual amount or date was
confirmed, with some of its boxes, and at other times it was left alone. 113 filled in
the window of a payment, with 202 changes, and paid. 158 filled in that of a credit
note, with 322 changes: 73 reversed the move, and 85 also made it once more as a draft.
In each seven three seeds are of a user who is no superuser, and two of a company
with branches. What follows describes the 45.

The longest has 3,100 actions, and each comparison is of 382 tables. 1,982 of the
actions are on payments, with the wizard or on a payment itself, and 850 on bank
transactions and statements. Five seeds are of a branch or of a company with
branches. Odoo wrote 25,859 messages to the chatter in these runs, with what
was tracked and who follows, and `od-edit` wrote the same ones in the same
order. Odoo's side was recorded with `PYTHONHASHSEED=0`; see the limits.

The actions are random: invoices, refunds and receipts of both sides and journal
entries in five currencies, with 26 taxes, nine payment terms, cash rounding, both
tax rounding methods, analytic distributions and partly deductible bills. Lines
and prices change, invoices are posted together, reset, cancelled and changed
after that, reversed with the wizard, and reconciled, several times and across
currencies. The wizard pays one invoice or several, in part, too much, in another
currency or with a write-off, and payments are made without an invoice, changed,
confirmed, reset, cancelled and deleted. Bank transactions are entered, also in
another currency than the account's, changed, matched with open items, taken back
and deleted, and put into statements, some of which do not add up. In some seeds most taxes are due on
payment, or fiscal positions replace taxes and accounts, or partners read French,
Dutch or no language at all, or a branch works beside its mother company, with
her accounts and some journals of its own, or the company checks the total that
a user expects of an invoice, whose refusal names both amounts as Odoo writes
them, or the user reads French or Dutch and gets Odoo's texts, names and
numbers in it (`EDIT_DUE`, `EDIT_POSITIONS`, `EDIT_LANGUAGES`, `EDIT_BRANCHES`,
`EDIT_BANK`, `EDIT_QUICK` and `EDIT_READS` in `edit_seed.py`). Periods are closed. Many
actions are wrong on purpose, and some columns are NULL as an import leaves them.

In most seeds the superuser acts, whom Odoo checks nothing for. Five of them are
of a user with the groups of `EDIT_USER`: an accountant, one who only invoices, one
of a branch, one who reads French, and one who may also enter bank transactions.
Of their 2,993 actions 2,185 are done and 808 refused with the same message, 170
of them because of who the user is: an access right of a model, a record rule
with its company, or a bank account that the user may not trust. 202,186 rows
are compared, with who wrote each row, and none differs. Each action starts
with nothing in memory, as a request does.

`scripts/oracle/method_parity.sh <database>` compares the methods of a move that
no action reaches (`[slice] named` in `odoo.toml`) one by one: each on a move of
every type and state, in both, and taken back. What needs arguments gets those of
`method_arguments.toml`, as Odoo evaluates them. Compared are what it gives, or
the error, and the rows of all moves and their items. What that file has under
`new` is called on no move, as a form for a new one does, for each type. On one
database with 17 such moves, for 123 methods:

| Calls | The same | Not here (`unsupported`) | Another meaning in that database | Differences |
|---|---|---|---|---|
| 2,500 | 2,449 | 51 | 0 | 0 |

119 methods are the same on every move, those among them that open a view, a
wizard or a report, and the link for paying in the portal with its signature. Of the
51 calls 34 are of two methods, and Odoo raises in both: the QR code of that link,
for want of a library that `reportlab` draws with (17), and `_auto_init`, which
makes the schema when a module is loaded (17). The others print (17): the logo is in the
filestore, which this comparison does not have. `send_parity.sh` below has it.

Which buttons the head of a move's form has is Odoo's view:
`scripts/oracle/export_buttons.py` writes its conditions, groups, contexts and
captions to `harvest/views`, and they are compiled as `_move_buttons`. The action
`["press", 7, "action_post"]` presses one that is there, with the context that the
form gives it. With `DOCUMENT_BUTTONS=1` `document_parity.sh` compares which ones
each move has, and with `EDIT_BUTTONS=1` `edit_parity.sh` presses some.
`["press", {"payment": 7}, "action_draft"]` presses one of the form of a payment.

`["press", 7, "action_post", {"ignore_abnormal_amount": true}]` also confirms the
window that asks, with this box ticked; without the last item it is left alone, and
then only the record behind the window is new, as in Odoo. The parity runs compare
what confirming does. What the window says is Odoo's view, exported with its
conditions, and was compared by eye only.

`["press", 7, "action_register_payment", {"steps": [{"amount": 50.0}, {"journal_id": 9}], "does": "action_create_payments"}]`
fills in the window of a payment as Odoo's web client does, one change after the
other, and presses the button of this method there. That of a credit note opens with
`action_reverse` and has `refund_moves` and `modify_moves`. `edit_parity.sh` fills in
both with `EDIT_BUTTONS=1`. That of an invoice that is sent opens with
`action_invoice_sent` and has `action_send_and_print`. `window_parity.sh` compares what each `onchange` of these
windows gives, for every move of a database: of 4,145 calls on three of them 4,105 are the same, and 40 are of French companies,
which are not here ([WEB.md](WEB.md)).

`onchange` is what a form asks when somebody changes a field: 205 calls, on
moves of every type and on forms for a new one. A line changes, is added or goes,
and the partner, the day, the currency, the terms or the journal do. The answer
has what changed, as commands for the lines, or Odoo's refusal. The records of a
form are not stored. As in Odoo they stand for the stored ones, read what nobody
changed from them, and have a `NewId` as their id.

What a notification of a move says, whom it goes to and its links come from Odoo's
code here too. The link of a customer is signed with the name of the database and
the token of the move, so both sides are asked on a database of one name, where
every other move has its token already. Where each side draws a token, the
signature is left out of the comparison. So is that of the link by which somebody
signs up, which has the time of the call in it; its days and what it says are
compared.

No addon that this database has defines any of them again without being compiled.
Of one that did, a method called this way would not get its part, and nothing
would say so but this comparison: the check of redefinitions
(`harvest/lower/odoo.overrides.tsv`) covers only what the actions reach. Not
called are the context managers and `_routing_check_route`, which needs a mail as
it came in.

`account_peppol` asks a server of Odoo whether a partner is on the network, when
an invoice is about to be sent and when the number of a contact changes. `od-edit`
asks nobody: the partner stays one that was not looked up, or with `--offline` it goes
on as Odoo does where there is no network, which then takes the partner for one that is
not on it. The comparisons run that way on both sides. With `--peppol-answers` both
get made-up answers, one of five by the number: on the network with all formats or with
one, unknown there, something that is no answer, and none (`FORM_PEPPOL=peppol-answers`
with `form_parity.sh`). The real server was never asked. A company that is
registered there is refused, and so is one that only tries it out (`refused.tsv`).

The document of a move is Odoo's as well. Odoo makes Python of a QWeb template;
`scripts/oracle/export_templates.py` writes that down (`harvest/qweb`), and it is
compiled with the renderer and the converters of the fields. A template that a
database has changed, or that an addon adds to, has another sum than the one in
`harvest/qweb/templates.tsv` and is refused. In another language Odoo's Python of a
template is the same but for its texts, which the exporter checks for all 93, so
those are a table (`harvest/qweb/texts.tsv`) that the compiled template asks. A
language can be active without its translations: then a template has the sum of
the English one, and is rendered in English, as Odoo does.

Who else has a say in the methods behind a document is in
`harvest/lower/odoo.overrides.apart.tsv`: an addon there that nobody has reviewed
keeps a database from making documents, not from posting.

`scripts/oracle/document_parity.sh <database> <its filestore>` renders each move
as an invoice and as a proforma in both and compares every character of the HTML.
Only the part of the address of a stylesheet or script that says when the files
of Odoo's server were changed is left out: `od-edit` takes the address that the
database has, or asks for any version. The 404 documents of 202 moves are
the same, also when `DOCUMENT_LANGUAGES=1` gives the moves customers in all 93
languages by turns. Odoo gives the HTML to `wkhtmltopdf`; how it is printed here is in
[WEB.md](WEB.md#preview-and-print).

With `DOCUMENT_RECEIPTS=1` it renders the receipt of each payment instead. The 69 of three
databases are the same, and so is every letter of their PDFs.

With `DOCUMENT_USER=<login>` somebody who is not the superuser asks, on both sides,
and Odoo's rights are checked with everything that is read. So asked, the 766
documents of the moves of 17 companies are the same, and the 2,110 answers about
electronic invoices below. Fields with HTML, as the note of a payment term, are
among them.

A German company has the layout DIN 5008, which `l10n_din5008` brings along. It adds
a template and makes another one of the invoice: that one is kept beside the other
as `<key>@l10n_din5008`, and the sum of its views tells which of them a database has
(`TEMPLATES_ADDON` of the exporter). The 124 documents of 62 moves of a German
company are the same. With that layout, but without `l10n_de`, no document is made
(`refused.tsv`). Any other addon that changes one of the templates gives it a sum
that is not known, and the document is refused.

So is the mail that a move is sent with: the language, the subject, the sender,
the address for an answer, the text, and whom it goes to. Odoo keeps the text as a
template in a field, which is compiled in the same way and is known by its sum. Of
the four templates for moves nine translations have other conditions or another
order than the English one, and are templates of their own. Two of a self-billing
credit note have a word of Python translated, the Croatian an `or` and the Polish
the name of a field: Odoo cannot render them, and they are refused here. So is a
text that somebody has changed. The placeholders of the subject and the addresses
are read as they stand, so that these can be changed.
With `DOCUMENT_MAILS=1` `document_parity.sh` compares them, for each move with
what `account.move.send` asks, and then each template in each language: of 1,956
answers for 202 moves in 93 languages 1,954 are the same, and two are those that
neither can render.

The form that sends a mail keeps its text as Odoo's cleaning leaves it. What the
templates make is known, so nothing here reads HTML at large: `body.rs` takes a
`<div>` with paragraphs and what the user signs with, and `body.html` renders
that as Odoo keeps it. Any other text is an error.
`tests/fixtures/bodies.ndjson` has Odoo's answers for the texts of the templates
and for 3,000 that were put together by chance. Of those it takes some and
refuses the others, and takes none for something else. The message that the text is sent
as cleans it once more, and writes it as HTML: that is there and compared likewise.

An invoice is sent as Odoo does it, but for the last step. Its PDF is made and kept as
`invoice_pdf_report_file`, and the electronic invoice as `ubl_cii_xml_file`. With Factur-X
that is in the PDF too, which is PDF/A-3 then and says so in the words of Odoo's template.
`crates/od-invoice/src/files.rs` has what Odoo asks Python, `wkhtmltopdf` and PyPDF2 for:
to print, to put a file into a PDF, to read which are in it, sums, and the filestore.
Then the message is in the chatter, and the mail in Odoo's queue (`mail.mail`, `outgoing`)
with its layout, its files and who gets it. A letter is in the queue of `snailmail`. Whoever
sends takes it from there: `od-edit` sends nothing.

`scripts/oracle/send_parity.sh <database> <its filestore>` sends every posted invoice in
Odoo and with `od-edit`, some twice, after changes in the window; some are then reset to a
draft, which takes the PDF off them, and deleted. Compared are all tables, the text of each
electronic invoice, and of each PDF which files are in it and what it says of itself. How it
looks is another thing: Odoo's side does not print there. No mail leaves on either side.
In seven runs on three databases, with companies of 14 countries, 312,201 rows were compared
and none differs.

The form of a move is filled in as somebody does it in Odoo's client: `["form", {"company":
1, "type": "out_invoice"}, [{"set": ["partner_id", 7]}, {"add": ["invoice_line_ids", null]},
{"line": ["invoice_line_ids", 0, "price_unit", 100.0]}]]` makes an invoice, and with
`{"id": 7, ...}` one that is there is changed. `scripts/oracle/form_parity.sh <database>
[cases] [seed]` has Odoo's own stand-in for its client, `odoo.tests.Form`, do it by chance,
and `od-edit` the same steps, and compares all tables and what is refused. `FORM_GROUPS`
says what the user may: an accountant, one who only makes invoices, one with every option.
In five runs on three databases 539 forms were filled in, of which 49 are refused, and of
225,934 rows none differs.
Where Odoo itself ends in an error of Python, as for the number of a posted move whose
journal changes, `od-edit` does not do it either.

The electronic invoice of a move is made in the nine formats of
`account_edi_ubl_cii`: UBL 2.0 and 2.1, Peppol BIS 3, NLCIUS, XRechnung, A-NZ, SG,
E-FFF and Factur-X. With it comes what Odoo finds missing in it. Odoo's methods put
together a dictionary and write it with lxml, whose library is not here, so
`vendor/python/lxml_small.py` stands in for the little that is used of it. That is
Python, compiled as Odoo's own, and does two things: it writes elements, as XML and as HTML, and it
reads HTML in which every element ends where it should, for a note as plain text and
for a field with HTML in a document. Any other HTML is refused.
`scripts/oracle/lxml_small.py` compares it with lxml on HTML put together by chance:
of 93,357 texts it refused 16,815, and the others were the same.

With `DOCUMENT_XML=1` `document_parity.sh` first adds invoices of 15 companies to
customers in 25 countries (`xml_seed.py`), with and without numbers, addresses and
accounts, with taxes of every category, discounts, rounding and early payment. 1,899
electronic invoices of 211 moves are the same to the byte, and so is what is found
missing in them, and for each move the file that a user downloads, with its name. No company of these is a German one, which Odoo's addon for Germany
has more to say of.

One seed writes notes (`EDIT_NOTES` in `edit_odoo.py`): Odoo is sent the HTML of
each document as an editor would send it, `od-edit` the document. 89 notes are
written, 59 invoices have one at the end, one of them the copy that a reversal
made, and the 40,991 rows of that seed do not differ.

`cargo test -p od-invoice` needs neither Odoo nor a database:
`tests/transcript.rs` replays recorded actions with every question that they ask
the database and its answer. `od-edit --record` writes such a file.

[POSTING-PARITY.md](POSTING-PARITY.md) has the comparisons of posting alone.

## Limits

- Records of one company at a time. The user and the partners read any language
  that the database has. Dates and lists in a message are written as babel
  writes them in that language, from `harvest/locales.tsv`; a time of day in a
  format, or `%x`, is an error.
- Payments through a payment provider are refused.
- The models of bank transactions and statements have no classid yet, so their
  methods are called by name.
- A note on an invoice is given as a document, not as HTML: a `doc-compose.v1`
  of `ogar-doc-ir` with sections, paragraphs and runs of text. `od-invoice`
  renders it with a template (`templates/note.html`) to the HTML that Odoo's
  cleaning leaves as it is; `tests/fixtures/notes.ndjson` has Odoo's answers for
  400 documents. A text with a line break or another control character in it,
  and an object within a note, are errors that say so. A text that the template
  could have rendered is taken as it is wherever it comes from, so a reversal
  copies the note of its invoice. Any other HTML given as a text is refused, and
  so are the company's default terms: Odoo cleans those with lxml.
- A stored text that has translations is read and never changed.
- A binary field that Odoo keeps as an attachment is read from the database or,
  with `--filestore <directory>`, from Odoo's filestore. Without it, what the
  filestore has is an error: an active language with a flag of its own there
  stops every session.
- The chatter is written as Odoo writes it: the messages of `mail.thread` with
  what was tracked, in Odoo's order, and who follows a record. Of a message
  only its id among mail servers and the time it was said at are not compared.
  No mail is sent. The rank of a partner is raised in the same transaction,
  which Odoo does after it.
- Odoo goes through sets of texts in places that show in what it writes, the
  tracked fields of a record among them, and Python orders such a set by a
  hash that it draws anew for each process. The oracle runs Odoo with
  `PYTHONHASHSEED=0` (`scripts/oracle/lib.sh`), and that is the order `od-edit`
  has; another seed gives the same messages in another order. A set that is
  written in the source with nothing but constants in it is ordered by how
  Python compiled the module, and is taken in the order it is written in.
- A user who is not the superuser is checked as Odoo checks one: the access
  rights of the model, the record rules, the companies of the session, and what
  a method asks itself. Odoo's own methods say who may and with which words. A
  record is checked when it is first read from the database, so what a
  superuser's part of the work has read is in memory for the user, as in Odoo.
  A text that Odoo translates when it is read is in the language of the user.
- What an addon puts on top of another addon's method runs where the database
  has the addon installed (`[slice] parts` in `odoo.toml`).
- What the database refuses, and not Odoo's code, is not compared.
- A field, default or method that is not known is an error that names it, never a
  guess. So is a stored field that is due and whose method is not compiled.
- `od-generated` translates Odoo's source, so it and `od-invoice`, which links
  it, are LGPL-3.0-only. `od-orm` is Apache-2.0 like the rest.
