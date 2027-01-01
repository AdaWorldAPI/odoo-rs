"""The links of a mail, without what is another one each time."""
import base64
import re
import time

# What lets somebody sign up has in it until when, counted from the call, and is
# signed with that.
TOKEN = re.compile(r"(?<=auth_signup_token=)[\w-]+")
# The link of a customer is signed with the token of the move and the name of the
# database.
SIGNED = re.compile(r"(?<=[&;]hash=)[0-9a-f]{64}")


def signup(match):
    token = base64.urlsafe_b64decode(match[0] + "==")
    left = int.from_bytes(token[1:9], "little") - time.time()
    # Six days, unless the database says otherwise: both sides were just asked.
    return f"<token for {round(left / 86400)} days: {token[41:].decode()}>"
