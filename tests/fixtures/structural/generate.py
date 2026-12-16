"""One reproducible OOXML worksheet. No authoring library or external data."""
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED

rows = [
    ["1. TRACCIATO Esempio"],
    ["N", "Chiave", "Descrizione Campo", "LUNGH.", "POS. INIZ.", "TIPO", "OBB"],
    ["1", "X", "Codice", 3, 1, "AN", "OBB"],
    ["2", "", "Numero", 2, 4, "", "FAC"],
    ["3", "", "Data", 8, 6, "D", "NBB"],
]
main = "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
pkg = "http://schemas.openxmlformats.org/package/2006"
mime = "application/vnd.openxmlformats-officedocument"

def links(kind, target):
    return (f'<Relationships xmlns="{pkg}/relationships">'
            f'<Relationship Id="rId1" Type="{rel}/{kind}" Target="{target}"/></Relationships>')

def cells(n, row):
    for col, value in zip("ABCDEFG", row):
        if isinstance(value, int):
            yield f'<c r="{col}{n}"><v>{value}</v></c>'
        elif value:
            yield f'<c r="{col}{n}" t="inlineStr"><is><t>{value}</t></is></c>'

with ZipFile("regionale.xlsx", "w") as archive:
    def add(name, xml):
        archive.writestr(ZipInfo(name), xml, compress_type=ZIP_DEFLATED)
    add("[Content_Types].xml", f'<Types xmlns="{pkg}/content-types">'
        '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
        '<Default Extension="xml" ContentType="application/xml"/>'
        f'<Override PartName="/xl/workbook.xml" ContentType="{mime}.spreadsheetml.sheet.main+xml"/>'
        f'<Override PartName="/xl/worksheets/sheet1.xml" ContentType="{mime}.spreadsheetml.worksheet+xml"/></Types>')
    add("_rels/.rels", links("officeDocument", "xl/workbook.xml"))
    add("xl/workbook.xml", f'<workbook xmlns="{main}" xmlns:r="{rel}"><sheets>'
        '<sheet name="Tracciati" sheetId="1" r:id="rId1"/></sheets></workbook>')
    add("xl/_rels/workbook.xml.rels", links("worksheet", "worksheets/sheet1.xml"))
    data = "".join(f'<row r="{n}">{"".join(cells(n, row))}</row>' for n, row in enumerate(rows, 1))
    add("xl/worksheets/sheet1.xml", f'<worksheet xmlns="{main}"><sheetData>{data}</sheetData></worksheet>')
