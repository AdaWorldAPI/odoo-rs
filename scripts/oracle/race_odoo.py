# Posts IDS one by one with Odoo. It retries serialization failures, as Odoo's
# request handler does, and the user error that Odoo raises when another poster
# has hashed a number that is not in its snapshot, as a user would.
import os
import random
import time

import psycopg2

from odoo.exceptions import UserError

retries = 0
for i in map(int, os.environ["IDS"].split()):
    for attempt in range(50):
        try:
            env["account.move"].browse(i).action_post()
            time.sleep(random.random() / 20)  # hold the number for a while
            env.cr.commit()
            break
        except (psycopg2.OperationalError, UserError):
            retries += 1
            env.cr.rollback()
            env.invalidate_all()
            time.sleep(random.random() / 20)
    else:
        print("GAVE UP", i)
print("ODOO DONE, retries", retries)
