# Makes the user who fills in the forms: of every company, in the groups of FORM_GROUPS by
# their XML ids with commas between. Prints the id after `USER `.
import os

groups = [env.ref(xml_id).id for xml_id in ["base.group_user", *os.environ["FORM_GROUPS"].split(",")]]
companies = env["res.company"].search([])
user = env["res.users"].with_context(no_reset_password=True).create({"name": "Fills", "login": "fills", "lang": env.user.lang, "tz": env.user.tz, "company_id": env.company.id, "company_ids": [(6, 0, companies.ids)], "group_ids": [(6, 0, groups)]})
env.cr.commit()
print("USER", user.id)
