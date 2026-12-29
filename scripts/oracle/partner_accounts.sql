-- Give one partner an account to receive and one to pay with, in each company
-- that has them.
CREATE FUNCTION pg_temp.accounts(kind text) RETURNS jsonb LANGUAGE sql AS $$
    SELECT jsonb_object_agg(company, account) FROM (
        SELECT r.res_company_id::text AS company, min(a.id) AS account
          FROM account_account a JOIN account_account_res_company_rel r ON r.account_account_id = a.id
         WHERE a.account_type = kind GROUP BY 1) of_company
$$;
UPDATE res_partner SET property_account_receivable_id = pg_temp.accounts('asset_receivable'),
                       property_account_payable_id = pg_temp.accounts('liability_payable')
 WHERE id = (SELECT max(p.id) FROM res_partner p JOIN account_move m ON m.partner_id = p.id
              WHERE p.property_account_receivable_id IS NULL AND p.customer_rank > 0);
-- Every other move has a token for its customer already, so that both sign with
-- the same.
UPDATE account_move SET access_token = md5(id::text)::uuid WHERE id % 2 = 0;
