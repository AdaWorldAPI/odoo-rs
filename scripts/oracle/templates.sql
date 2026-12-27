WITH RECURSIVE
    up AS (
        SELECT key AS of, id, inherit_id FROM ir_ui_view WHERE key = ANY(%s)
        UNION SELECT up.of, v.id, v.inherit_id FROM up JOIN ir_ui_view v ON v.id = up.inherit_id),
    down AS (
        SELECT of, id FROM up WHERE inherit_id IS NULL
        UNION SELECT down.of, v.id FROM down JOIN ir_ui_view v ON v.inherit_id = down.id)
SELECT of, md5(string_agg(concat_ws('|', v.key, p.key, v.priority, v.mode, v.active, md5(COALESCE(v.arch_db ->> %s, v.arch_db ->> 'en_US'))), ',' ORDER BY v.priority, v.key, v.id))
  FROM down JOIN ir_ui_view v ON v.id = down.id LEFT JOIN ir_ui_view p ON p.id = v.inherit_id
 GROUP BY of ORDER BY of
