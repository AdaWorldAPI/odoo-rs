-- Takes the next number of a journal and aborts, as a crashed poster would.
DO $$
DECLARE
  j account_journal;
  n int;
BEGIN
  SELECT * INTO j FROM account_journal WHERE code IN ('RCH', 'RCP') ORDER BY random() LIMIT 1;
  SELECT COALESCE(max(sequence_number), 0) + 1 INTO n
    FROM account_move WHERE journal_id = j.id AND state = 'posted';
  INSERT INTO account_move (journal_id, company_id, currency_id, name, state, move_type, auto_post, date)
  SELECT j.id, c.id, c.currency_id, j.code || '/2025/03/' || lpad(n::text, 4, '0'), 'posted', 'entry', 'no', '2025-03-03'
    FROM res_company c WHERE c.id = j.company_id;
  PERFORM pg_sleep(0.03);
  RAISE EXCEPTION 'abort';
END $$;
