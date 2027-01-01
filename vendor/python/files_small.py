"""What Odoo uses of Python's `io.BytesIO` and of its own reader and writer of PDF
files (`odoo.tools.pdf`), as far as it is known here.

A PDF that is written here is printed anew by the host, from the document that it was
printed from: with the files that it takes along, and as PDF/A. So only one that was
printed in the same session can be changed. It is compiled like Odoo's own code.
"""
from odoo_rs import pdf_files, pdf_with, refused


def same(function):
    return function


class BytesIO:
    def __init__(self, content=b''):
        self.content = content

    def getvalue(self):
        return self.content

    def write(self, content):
        self.content += content

    def close(self):
        pass


class OdooPdfFileReader:
    def __init__(self, stream, strict=True):
        self.content = stream.getvalue()

    def getAttachments(self):
        """The names of the files, each with nothing: what is in them is not asked."""
        return [(name, None) for name in pdf_files(self.content)]


class OdooPdfFileWriter:
    def __init__(self):
        self.content = None
        self.files = []
        self.is_pdfa = False
        self.metadata = None

    def cloneReaderDocumentRoot(self, reader):
        self.content = reader.content

    def addAttachment(self, name, data, subtype=None, afrelationship=None):
        if afrelationship != '/Alternative':
            refused('a file that is no other form of the document')
        self.files.append((name, data, subtype))

    def convert_to_pdfa(self):
        self.is_pdfa = True

    def add_file_metadata(self, metadata_content):
        self.metadata = metadata_content

    def write(self, stream):
        stream.write(pdf_with(self.content, self.files, self.is_pdfa, self.metadata))
