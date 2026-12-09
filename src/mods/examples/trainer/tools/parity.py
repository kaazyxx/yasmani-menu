"""MENYOO-PARITY: per-row status of every Menyoo DX12 option label in the Yasmani Menu.

docs/parity/audit.tsv is the source of truth (one row per Menyoo option label, reviewed by hand):
    i  en  fr  section  status  where  mechanism  source
status: "déjà là" | "ajouté (passe 1)" | "ajouté (passe 2)" | "impossible : <blocker>" | "à revoir (...)"
Labels: Menyoo DX12 language packs (config/languages/en-US.json, fr-FR.json), (c) joeplenty, MIT.

    py -I parity.py init <rows.json>          # first audit.tsv from the first pass (statuses "à revoir")
    py -I parity.py set <codes.tsv>           # apply "i<TAB>code" lines with the feature codes below
    py -I parity.py md <out.md>               # writes MENYOO-PARITY.md
"""
import csv, json, sys, collections, os

HERE = os.path.dirname(os.path.abspath(__file__))
AUDIT = os.path.join(HERE, '..', '..', '..', '..', '..', 'docs', 'parity', 'audit.tsv')
COLS = ['i', 'en', 'fr', 'section', 'status', 'where', 'mechanism', 'source']

def load():
    with open(AUDIT, encoding='utf-8', newline='') as f:
        return list(csv.DictReader(f, delimiter='\t'))

def save(rows):
    with open(AUDIT, 'w', encoding='utf-8', newline='') as f:
        w = csv.DictWriter(f, COLS, delimiter='\t', lineterminator='\n')
        w.writeheader()
        for r in rows:
            w.writerow({k: r.get(k, '') for k in COLS})

def init(path):
    rows = json.load(open(path, encoding='utf-8'))
    out = []
    for i, r in enumerate(rows):
        en, fr, sec, st, nat, src = r
        if st == '—':
            continue  # list values, not options
        out.append({'i': i, 'en': en, 'fr': fr if fr != en else '', 'section': sec,
                    'status': 'à revoir (1re passe : %s)' % st.split(' :')[0], 'where': '', 'mechanism': nat, 'source': src})
    save(out)
    print(len(out), 'rows')

def codes():
    sys.path.insert(0, HERE)
    import parity_codes
    return parity_codes.CODES

def setc(path):
    C = codes()
    rows = load()
    by = {r['i']: r for r in rows}
    n = 0
    for line in open(path, encoding='utf-8'):
        line = line.rstrip('\n')
        if not line or line.startswith('#'):
            continue
        i, code = line.split('\t')[:2]
        if i not in by:
            raise SystemExit('unknown row %s' % i)
        if code not in C:
            raise SystemExit('unknown code %s (row %s)' % (code, i))
        st, sec, where, mech, src = C[code]
        r = by[i]
        r.update(status=st, where=where, mechanism=mech, source=src)
        if sec:
            r['section'] = sec
        n += 1
    save(rows)
    print(n, 'rows set')

def short(st):
    for k in ('déjà là', 'ajouté (passe 1)', 'ajouté (passe 2)', 'impossible', 'non fait', 'à revoir'):
        if st.startswith(k):
            return k
    return st

def md(out):
    rows = load()
    cnt = collections.Counter(short(r['status']) for r in rows)
    sec = collections.defaultdict(collections.Counter)
    for r in rows:
        sec[r['section']][short(r['status'])] += 1
    K = ['déjà là', 'ajouté (passe 1)', 'ajouté (passe 2)', 'impossible', 'non fait', 'à revoir']
    L = []
    L.append('# MENYOO-PARITY : les options de Menyoo DX12 dans le Yasmani Menu\n')
    L.append('Inventaire de **toutes les étiquettes d’option** de Menyoo DX12 v3.4.2 (pack `config/languages/en-US.json`, libellés français de `fr-FR.json`), **revues ligne par ligne** (deuxième passe, 09/12/2026). Source de vérité : `docs/parity/audit.tsv` du dépôt yasmani-menu ; ce fichier en est généré (`src/mods/examples/trainer/tools/parity.py md`).')
    L.append('Crédit des libellés : *Menyoo DX12 language packs and docs, (c) joeplenty, MIT*. Aucun code, binaire (dxgi.dll, menyoo-preview.exe, relay) ni `names.json` de Menyoo n’a été ouvert ou repris.\n')
    L.append('## Bilan\n')
    L.append('- Options : **%d**' % len(rows))
    for k in K:
        L.append('- **%s** : %d' % (k, cnt.get(k, 0)))
    L.append('\nStatuts : *déjà là* = existait avant la parité Menyoo ; *ajouté (passe 1)* = commits ef43629 / ee41178 ; *ajouté (passe 2)* = cette passe ; *impossible* = avec le blocage précis ; *non fait* = faisable mais pas fait dans cette passe, avec la raison ; *à revoir* = pas encore repris dans la deuxième passe.\n')
    L.append('| Section | ' + ' | '.join(K) + ' |')
    L.append('|---|' + '---|' * len(K))
    for s in sorted(sec):
        L.append('| %s | %s |' % (s, ' | '.join(str(sec[s].get(k, 0)) for k in K)))
    L.append('\n## Table complète\n')
    L.append('| # | Option (en — fr) | Section | Statut | Où dans Yasmani | Mécanisme (native, adresse, données) | Source |')
    L.append('|---|---|---|---|---|---|---|')
    def esc(s):
        return s.replace('|', r'\|')
    for r in sorted(rows, key=lambda r: (r['section'], r['en'].lower())):
        lab = r['en'] + (' — ' + r['fr'] if r['fr'] else '')
        L.append('| %s | %s | %s | %s | %s | %s | %s |' % (r['i'], esc(lab), esc(r['section']), esc(r['status']), esc(r['where'] or '—'), esc(r['mechanism'] or '—'), esc(r['source'] or '—')))
    open(out, 'w', encoding='utf-8', newline='\n').write('\n'.join(L) + '\n')
    print(out, dict(cnt))

if __name__ == '__main__':
    {'init': init, 'set': setc, 'md': md}[sys.argv[1]](*sys.argv[2:])
