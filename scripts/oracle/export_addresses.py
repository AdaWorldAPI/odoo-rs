"""Takes the class by which Python's `email.utils.getaddresses` reads addresses, as it is in
email/_parseaddr.py, into vendor/python/addresses.py, to be compiled like Odoo's own code,
which asks for it without `strict`. Its licence is that of Python, the PSF licence.

usage: python scripts/oracle/export_addresses.py     with the Python that runs Odoo
"""
import email._parseaddr
import inspect
import pathlib

out = pathlib.Path(__file__).resolve().parents[2] / "vendor/python/addresses.py"
notice = "".join(line + "\n" for line in open(email._parseaddr.__file__).read().split("\n")[:2])
out.write_text(f'''{notice}
"""How Python reads the addresses of a message: `AddrlistClass` of its email/_parseaddr.py.
Licensed to PSF under a Contributor Agreement. By scripts/oracle/export_addresses.py.
"""
SPACE = ' '
EMPTYSTRING = ''
COMMASPACE = ', '


{inspect.getsource(email._parseaddr.quote)}

{inspect.getsource(email._parseaddr.AddrlistClass)}

def getaddresses(fieldvalues):
    """`email.utils.getaddresses(fieldvalues, strict=False)`."""
    everything = COMMASPACE.join(str(v) for v in fieldvalues)
    return AddrlistClass(everything).getaddrlist() if everything else []
''')
