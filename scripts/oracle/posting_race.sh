#!/usr/bin/env bash
# PROBE-POST-GAPLESS-PARITY: six od-edit processes, one Odoo and a process that
# takes numbers and aborts work on the same two journals. Afterwards the
# numbers must have no gap and Odoo's own integrity check must accept the chain.
#
# usage: scripts/oracle/posting_race.sh     (see lib.sh)
source "$(dirname "$0")/lib.sh"
set -m
install_base account
db="${run}_base"
odoo_shell "$db" "$here/race_seed.py" >"$work/seed.log" 2>&1
read -ra rust <<<"$(sed -n 's/^RUST //p' "$work/seed.log")"
theirs="$(sed -n 's/^ODOO //p' "$work/seed.log")"
[ "${#rust[@]}" -eq 60 ] || { tail -20 "$work/seed.log" >&2; exit 1; }
build_editor
IDS="$theirs" odoo_shell "$db" "$here/race_odoo.py" >"$work/odoo.log" 2>&1 &
jobs=($!)
(for _ in $(seq 120); do psql -XqAt -d "$db" -f "$here/race_saboteur.sql" >/dev/null 2>&1 || true; done) &
jobs+=($!)
# Start once Odoo is posting, or nothing would race.
started=
for _ in $(seq 1500); do
  [ "$(psql -XAt -d "$db" -c "select count(*) from account_move where state = 'posted'")" -gt 0 ] && started=1 && break
  kill -0 "${jobs[0]}" 2>/dev/null || break
  sleep 0.2
done
[ -n "$started" ] || { tail -20 "$work/odoo.log" >&2; echo "Odoo posted nothing" >&2; exit 1; }
for worker in 0 1 2 3 4 5; do
  (for ((i = worker; i < 60; i += 6)); do
    echo "[\"post\", [${rust[i]}]]" >"$work/post.$i.ndjson"
    # The other side may have the journal, or a number that this one does not see
    # yet: then it is asked again, as race_odoo.py does.
    until edit "$db" "$work/post.$i.ndjson" | tee "$work/post.$i.log" | grep -q "^done"; do
      grep -q "could not serialize\|deadlock\|A gap has been detected" "$work/post.$i.log" || { cut -c1-300 "$work/post.$i.log" >>"$work/gave_up"; break; }
    done
    sleep "0.$((RANDOM % 3))$((RANDOM % 9))"
  done) >"$work/rust.$worker.log" &
  jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job"; done
tail -1 "$work/odoo.log"
[ ! -e "$work/gave_up" ] || { echo "gave up:"; sort "$work/gave_up" | uniq -c | head; }
odoo_shell "$db" "$here/race_check.py" 2>&1 | tee "$work/check.log" | grep -E "^(RC|\{)"
[ "$(grep -c "posted 40 gapless True" "$work/check.log")" -eq 2 ] && grep -q "^RCH .* hashed 40 " "$work/check.log" && grep -q "'status': 'verified'" "$work/check.log"
