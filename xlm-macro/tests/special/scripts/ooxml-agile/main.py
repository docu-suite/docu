import argparse
import io
import zipfile

from msoffcrypto.format.ooxml import OOXMLFile


def write_part(archive, name, text):
    archive.writestr(name, text.encode("utf-8"))


def build_plain_xlsm(pass_name):
    output = io.BytesIO()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as archive:
        write_part(
            archive,
            "[Content_Types].xml",
            """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="bin" ContentType="application/octet-stream"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.ms-excel.sheet.macroEnabled.main+xml"/>
  <Override PartName="/xl/macrosheets/sheet1.xml" ContentType="application/vnd.ms-excel.macrosheet+xml"/>
</Types>""",
        )
        write_part(
            archive,
            "_rels/.rels",
            """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>""",
        )
        write_part(
            archive,
            "xl/workbook.xml",
            """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>
    <sheet name="Macro1" sheetId="1" r:id="rId1"/>
  </sheets>
  <definedNames>
    <definedName name="_xlnm.Auto_Open">Macro1!$A$1</definedName>
  </definedNames>
</workbook>""",
        )
        write_part(
            archive,
            "xl/_rels/workbook.xml.rels",
            """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.microsoft.com/office/2006/relationships/xlMacrosheet" Target="macrosheets/sheet1.xml"/>
</Relationships>""",
        )
        write_part(
            archive,
            "xl/macrosheets/sheet1.xml",
            f"""<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<xm:macrosheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:xm="http://schemas.microsoft.com/office/excel/2006/main">
  <sheetData>
    <row r="1"><c r="A1" t="b"><f>SET.NAME(&quot;{pass_name}&quot;,TRUE)</f><v>1</v></c></row>
    <row r="2"><c r="A2" t="b"><f>HALT()</f><v>1</v></c></row>
  </sheetData>
</xm:macrosheet>""",
        )
        # msoffcrypto-tool's OLE writer misplaces tiny EncryptedPackage streams
        # into the mini stream. Keep this uncompressed payload so the synthetic
        # encrypted package uses the regular FAT stream path.
        archive.writestr(
            "xl/media/padding.bin",
            bytes(range(256)) * 64,
            compress_type=zipfile.ZIP_STORED,
        )
    return output.getvalue()


def encrypt_ooxml(input_file, output_file, password):
    with open(input_file, "rb") as plain, open(output_file, "wb") as encrypted:
        office = OOXMLFile(plain)
        plain.seek(0)
        office.encrypt(password, encrypted)


def generate_xlsm(output_file, password, pass_name):
    plain = io.BytesIO(build_plain_xlsm(pass_name))
    plain.seek(0)
    encrypted = io.BytesIO()
    office = OOXMLFile(plain)
    plain.seek(0)
    office.encrypt(password, encrypted)
    with open(output_file, "wb") as handle:
        handle.write(encrypted.getvalue())


def main():
    parser = argparse.ArgumentParser()
    subcommands = parser.add_subparsers(dest="command", required=True)

    xlsm = subcommands.add_parser("generate-xlsm")
    xlsm.add_argument("--output", required=True)
    xlsm.add_argument("--password", required=True)
    xlsm.add_argument("--pass-name", required=True)

    encrypt = subcommands.add_parser("encrypt")
    encrypt.add_argument("--input", required=True)
    encrypt.add_argument("--output", required=True)
    encrypt.add_argument("--password", required=True)

    args = parser.parse_args()
    if args.command == "generate-xlsm":
        generate_xlsm(args.output, args.password, args.pass_name)
    elif args.command == "encrypt":
        encrypt_ooxml(args.input, args.output, args.password)


if __name__ == "__main__":
    main()
