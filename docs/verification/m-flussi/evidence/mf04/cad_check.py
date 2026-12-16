"""Confronto delle sole coordinate. Nessuna generazione di schemi da PDF."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

pdf = Path('schemas/xlsx/2025-05-14_FLUSSO_ADI.pdf')
profile = Path('schemas/operational/CAD/2024-06.runtime-candidate.1/flow.json')
for source in [pdf, profile]:
    print(hashlib.sha256(source.read_bytes()).hexdigest(), source)
pages = subprocess.check_output(['pdftotext', '-layout', str(pdf), '-']).decode().split('\f')
found = {}
for page, body in enumerate(pages, 1):
    for line in body.splitlines():
        # The PDF prints some group labels on the same line as the ID.
        match = re.search(r'(?<![\d.])([1-5]\.\d+)\s+(?:X\s+)?(?:SI|NO|FAC|NBB)\s+.*?\b(\d+)\s+(\d+)\s+(?:N|AN|A|D|T)\s+',line)
        if match:
            name, length, start = match.groups()
            if name in found:
                raise ValueError(f'ID duplicato {name}')
            found[name] = (page, int(start), int(length))
print('Righe estratte dal PDF',len(found))
errors = []
for trace in json.loads(profile.read_text())['traces']:
    for field in trace['fields']:
        ident = field['id']
        spec = field['physical']
        page, start, length = found.pop(ident, (None, None, None))
        correct = (start, length) == (spec['start'],spec['length'])
        print(trace['id'],ident,'pagina',page,'inizio',start,'lunghezza',length,'OK' if correct else 'DIFF')
        if not correct:
            errors.append(ident)
if errors or found:
    raise SystemExit(f'Differenze o assenti {errors}, altri campi {list(found)}')
