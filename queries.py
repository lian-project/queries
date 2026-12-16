#!/usr/bin/env python3
"""Browse the catalog or regenerate the GitHub pages from catalog/*.tsv."""
import argparse
import csv
import json
from pathlib import Path
import re
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent
CAT = ROOT / 'catalog'
REPOS = {
    'ml': ('lian-project/mini-linq', '504605d244500a6cba2fa60cc9c410bceb9eed6d'),
    'sr': ('lian-project/srdatalog', '20c46ce921baadcabe53d67da15406a9700691b9'),
    'duck': ('duckdb/duckdb', 'v1.4.4'),
}
GROUPS = {
    'Program analysis': {
        'codeql': 'CodeQL · SSA and Stage 1', 'control-flow': 'CodeQL · blocks and dominance',
        'rank': 'CodeQL · reference ranking', 'doop': 'DOOP · Java points-to analysis',
        'polonius': 'Polonius · Rust borrow checking', 'ddisasm': 'ddisasm · disassembly',
        'fragments': 'Isolated analysis fragments', 'scala-rule': 'DOOP · single-rule SQL replays',
    },
    'Graphs and recursion': {'graph': 'Closure, aliases and graph analytics', 'lsqb': 'LDBC SNB · LSQB Q1–Q9',
                             'oracle': 'Recursive correctness programs'},
    'Relational queries': {
        'classic': 'Classic joins', 'retail': 'Retail fixtures', 'extended': 'Extended operators',
        'typed': 'Dates, decimals and strings', 'tpch': 'TPC-H-derived workloads and full Q6 / Q19',
        'sql': 'Other full TPC-H queries · DuckDB controls',
    },
    'Compiler and kernel benchmarks': {
        'stress': 'Cost stress cases', 'fuzz': 'Generated query families', 'workload-e2e': 'End-to-end cases',
        'load': 'Input loading', 'storage': 'Storage and scans', 'gpu': 'CUDA and replay',
        'metal': 'Metal queries and indexes', 'metal-calib': 'Metal calibration',
    },
}
FIELDS = 'id title source inputs outputs runner'.split()
PORTS = {'ssa': 47, 'stage1': 87}


def link(ref, checkouts):
    match = re.fullmatch(r'(ml|sr|duck|here):([\w./+-]+)(?:#L([1-9]\d*))?', ref)
    if not match:
        raise ValueError(f'Invalid reference: {ref}')
    owner, path, line = match.groups()
    if Path(path).is_absolute() or '..' in Path(path).parts:
        raise ValueError(ref)
    if owner in checkouts:
        file = checkouts[owner] / path
        if not file.is_file() or (line and int(line) > len(file.read_bytes().splitlines())):
            raise ValueError(f'Broken link: {ref}')
    base = '../'
    if owner != 'here':
        repo, rev = REPOS[owner]
        base = f'https://github.com/{repo}/blob/{rev}/'
    return base + quote(path) + (f'#L{line}' if line else '')


def peers(suite, row):
    # SQL fixtures mirror the source filenames, except for hyphenated classic names.
    name = row['id'].split('/')[1]
    if suite in ('classic', 'typed', 'retail', 'extended', 'tpch'):
        if suite != 'tpch' or name.startswith('q'):
            stem = name if suite in ('classic', 'tpch') else Path(row['source']).name.split('.')[0]
            yield 'SQL', f'ml:benchmarks/workloads/sql/{suite}/{stem}.sql'
        elif name != 'h14':
            yield 'GPU', f'ml:applications/tpch/gpu/queries/{name.replace("-", "_")}.stages'
            if name == 'h07':
                yield 'Block form', 'ml:benchmarks/workloads/src/queries/retail/tpch/retail_h07_block.rs'
                yield 'GPU block', 'ml:applications/tpch/gpu/queries/h07_block.stages'
    alternatives = {
        'tpch/h01': [('CPU scan', 'storage/cpu/src/bin/h01.rs#L60'), ('Grouped', 'storage/cpu/src/bin/h01b.rs#L52')],
        'tpch/h03': [('Metal', 'metal/query-expansion/src/manual_h03.rs#L39')],
        'tpch/h05': [('CUDA', 'gpu/h05-compiled/src/queries.rs#L70'), ('Reference', 'gpu/h05-reference/src/main.rs#L408')],
        'tpch/h06': [('Scan', 'storage/cpu/src/main.rs#L134'), ('CUDA', 'storage/gpu/bench.cu#L38')],
        'tpch/h09': [('Metal', 'metal/query-expansion/src/compiled_h09.rs#L159'), ('Manual', 'metal/query-expansion/src/manual_h09.rs#L63')],
        'gpu/triangle-compiled': [('Alternate', 'gpu/h05-compiled/src/bin/triangle-smallest.rs#L56')],
        'doop/srd-default': [('Compare', 'gpu/compare/srd_query_benchmark.py#L124')],
        'doop/srd-field-flow': [('Compare', 'gpu/compare/srd_query_benchmark.py#L124')],
    }
    for label, path in alternatives.get(row['id'], ()):
        yield label, 'ml:benchmarks/' + path
    if suite == 'codeql':
        yield 'GPU', f'here:codeql/{name}/gpu/src/lib.rs'
        yield 'Encode', f'here:codeql/{name}/src/bin/encode.rs'
        yield 'Predicates', f'here:codeql/{name}/README.md'
    if suite == 'control-flow' and name in ('blocks', 'strict-dominance', 'strict-postdominance'):
        file = 'walk' if name == 'blocks' else 'seeded'
        yield 'Soufflé', f'here:codeql/closure/{file}.dl'


def inventory(checkouts):
    suites = {suite for group in GROUPS.values() for suite in group}
    unknown = {p.stem for p in CAT.glob('*.tsv')} - suites
    if unknown:
        raise ValueError(f'Unlisted suites: {unknown}')
    data = {}
    for group in GROUPS.values():
        for suite in group:
            with (CAT / f'{suite}.tsv').open(encoding='utf-8', newline='') as f:
                reader = csv.DictReader(f, delimiter='\t', quoting=csv.QUOTE_NONE)
                if reader.fieldnames != FIELDS:
                    raise ValueError(f'{suite}: expected {FIELDS}')
                for row in reader:
                    key = row['id']
                    if (key in data or not re.fullmatch(suite + '/[a-z0-9]+(?:-[a-z0-9]+)*', key)
                            or None in row or not all(row.values())):
                        raise ValueError(f'{suite}:{reader.line_num}: invalid or duplicate row {row}')
                    refs = [('Query', row['source']), ('Run', row['runner']), *peers(suite, row)]
                    row['links'] = {name: link(ref, checkouts) for name, ref in refs}
                    data[key] = row
    return data


def check_coverage(data, checkouts):
    for folder, suffix, suite in [('graph', 'dl', 'graph'), ('fragments', 'dl', 'fragments'),
                                  ('sql/scala', 'sql', 'scala-rule')]:
        for path in (ROOT / folder).glob(f'*.{suffix}'):
            prefix = 'lsqb' if suite == 'graph' and path.stem.startswith('q') else suite
            if data[f'{prefix}/{path.stem}']['source'] != f'here:{path.relative_to(ROOT)}':
                raise ValueError(f'Unindexed program: {path}')
    for n in range(1, 23):
        suite = 'tpch' if n in (6, 19) else 'sql'
        if f'{suite}/q{n:02}' not in data:
            raise ValueError(f'Missing full SQL Q{n}')
    if 'ml' in checkouts:
        workloads = checkouts['ml'] / 'benchmarks/workloads'
        sources = {row['source'].split('#')[0] for row in data.values()}
        for suite in ('classic', 'extended', 'retail', 'typed'):
            for path in (workloads / 'src/queries' / suite).glob('*.rs'):
                if path.name != 'mod.rs' and f'ml:{path.relative_to(checkouts["ml"])}' not in sources:
                    raise ValueError(f'Unindexed fixture: {path}')
        for selector in re.findall(r'name: "(.*?)"', (workloads / 'src/tpch.rs').read_text()):
            name = selector.split('_', 1)[1].replace('_', '-')
            if name != 'h07-block' and f'tpch/{name}' not in data:
                raise ValueError(f'Unindexed selector: {selector}')


def exported_rules(port):
    count = PORTS[port]
    path = ROOT / 'codeql' / port / 'src/program.rs'
    lines = path.read_text().splitlines()
    rules = {}
    projections = {}
    exports = []
    for n, line in enumerate(lines, 1):
        rule = re.match(r'\s*(\w+)\(.*?\)\s*:-', line)
        if rule:
            rules.setdefault(rule[1], n)
        # Some outputs concatenate multiple arms after the fixpoint. Link
        # the export to the conversion and the rule to the first arm.
        projection = re.match(r'\s*let (\w+): Vec<u32> = (\w+)\.', line)
        if projection:
            projections[projection[1]] = (projection[2], n)
        result = re.match(r'\s*\("(out_\w+)", (\d+), (\w+)', line)
        if result:
            name, arity, var = result.groups()
            exports.append((name, arity, *projections.get(var, (var, n))))
    if len(exports) != count or len({e[0] for e in exports}) != count:
        raise ValueError(f'{port}: expected {count} distinct reference predicates, found {len(exports)}')
    return [(name, arity, var, line, rules[var]) for name, arity, var, line in exports]


def predicates(port):
    exports = exported_rules(port)
    count = len(exports)
    title = 'C/C++ SSA and DataFlowIntegration' if port == 'ssa' else 'Data-flow Stage 1'
    page = [f'# {title}', '', '[All queries](../../catalog/README.md) · [Run and validate](../README.md) · '
            '[Input schema](src/lib.rs) · [Complete program](src/program.rs)', '',
            f'The program computes **{count} result sets together**. Follow a rule to its first clause '
            'or an export to see how the output columns are ordered.', '',
            '| Export | Arity | Rule |', '| --- | ---: | --- |']
    for name, arity, var, line, rule in exports:
        page.append(f'| [`{name}`](src/program.rs#L{line}) | {arity} | [`{var}`](src/program.rs#L{rule}) |')
    return ROOT / 'codeql' / port / 'README.md', '\n'.join(page) + '\n'


def pages(roots):
    for port in PORTS:
        yield predicates(port)
    data = inventory(roots)
    check_coverage(data, roots)
    index = ['# Query inventory', '', '[Home](../README.md) · [Search and contribute](../README.md#search)', '',
             f'{len(data)} entries. IDs identify a query, exported program or benchmark case, not a dataset or timing.', '']
    for group, suites in GROUPS.items():
        index.extend([f'## {group}', '', '| Suite | Entries | IDs |', '| --- | ---: | --- |'])
        for suite, title in suites.items():
            rows = [r for k, r in data.items() if k.startswith(suite + '/')]
            if not rows:
                raise ValueError(f'Empty suite: {suite}')
            ids = ', '.join('`' + r['id'].split('/')[1] + '`' for r in rows)
            index.append(f'| [{title}]({suite}.md) | {len(rows)} | {ids} |')
            page = [f'# {title}', '', f'[All suites](README.md) · [Source inventory]({suite}.tsv)', '',
                    '| ID and definition | Inputs | Results | Links |', '| --- | --- | --- | --- |']
            for row in rows:
                urls = row['links']
                links = ' · '.join(f'[{k}]({v})' for k, v in urls.items() if k != 'Query')
                title_text, inputs, outputs = (row[k].replace('|', r'\|') for k in ('title', 'inputs', 'outputs'))
                page.append(f'| [`{row["id"]}`]({urls["Query"]})<br>{title_text} | {inputs} | {outputs} | {links} |')
            yield CAT / f'{suite}.md', '\n'.join(page) + '\n'
        index.append('')
    yield CAT / 'README.md', '\n'.join(index)
    print(f'{len(data)} entries in {sum(map(len, GROUPS.values()))} suites')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('search', nargs='?', default='')
    parser.add_argument('--json', action='store_true')
    parser.add_argument('--mini-linq', type=Path, help='check links against the pinned MiniLinq checkout')
    parser.add_argument('--srdatalog', type=Path, help='check links against the pinned SRDatalog checkout')
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument('--write', action='store_true', help='regenerate GitHub pages')
    mode.add_argument('--check', action='store_true', help='validate inventory and detect stale pages')
    args = parser.parse_args()
    roots = {'here': ROOT, 'ml': args.mini_linq, 'sr': args.srdatalog}
    roots = {k: v for k, v in roots.items() if v}
    if args.check or args.write:
        for path, text in pages(roots):
            if args.write:
                path.write_text(text, encoding='utf-8')
            elif not path.is_file() or path.read_text(encoding='utf-8') != text:
                raise SystemExit(f'{path.name} is stale. Run python3 queries.py --write')
        return
    data = inventory(roots)
    key = args.search.casefold()
    if key.startswith('out_'):
        matches = []
        for port in PORTS:
            row = data[f'codeql/{port}']
            for name, _, _, _, rule in exported_rules(port):
                if key in name.casefold():
                    row['links'][name] = f'codeql/{port}/src/program.rs#L{rule}'
            if any(label.startswith('out_') for label in row['links']):
                matches.append(row)
    elif key in data:
        matches = [data[key]]
    else:
        matches = [row for row in data.values() if key in ' '.join(row[k] for k in FIELDS).casefold()]
    if not matches:
        raise SystemExit('No matching query')
    for row in matches:
        row['links'] = {label: url.removeprefix('../') for label, url in row['links'].items()}
    if args.json:
        print(json.dumps(matches, indent=2, ensure_ascii=False))
    else:
        for row in matches:
            print(row['id'], row['title'], row['links']['Query'], sep='\t')
            if len(matches) == 1 or key.startswith('out_'):
                print('Inputs:', row['inputs'], '\nResults:', row['outputs'])
                for label, url in row['links'].items():
                    if label != 'Query':
                        print(label + ':', url)


if __name__ == '__main__':
    main()
