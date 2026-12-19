"""Session 07 sampling frame. Read only exercises and the training exclusion set."""

import json
from pathlib import Path

DATA = Path(__file__).resolve().parents[2] / 'open-model'
TRAINING = (
    'train.json', 'read-train.json', 'focus-train.json', 'text-train.json',
    'training-v2/loops/read-train.json', 'training-v2/helpers/decisions.json',
    'training-v2/helpers/namespaces.json', 'training-v2/helpers/pure.json',
    'training-v2/helpers/text.json',
)

# Eight per reading suite across multiple statement patterns, including helpers
# with a value result. Keep the selection independent of any old model scores.
READING = {
    'blind-reading.json': 'elevator coffee tide museum bowling fuel booth calendar',
    'cards-reading.json': 'banner track trail closet relay packing bus market',
    'focus-reading.json': 'tunnel crossword lease ferry flight race overtime flowers',
    'mixed-reading.json': 'review directory meeting scarves choir outing signups walking',
}

# Split the eligible writing references between writing and masked-line repair.
# The two tasks never share an exercise. Include text, numbers, loops and helpers
# on each side. Paired conditions always see the same exercise.
WRITING = {
    'blind-writing.json': 'duration tickets length weekday rain tally',
    'cards-writing.json': 'boarding locker parcelnote inventory',
    'compose-writing.json': 'flowercard plantnotes',
    'focus-writing.json': 'loom backlog hourglass echoes',
    'fresh-writing-v2/tasks.json': 'deskcard chant watercan hillwalk birdcall',
    'header-writing.json': 'backstage',
    'mixed-writing.json': 'washcycle warmdays readinglog',
    'paired-writing.json': 'repair contact stadium handle chores signoff cafe',
}

EXCLUDE = {
    ('mixed-writing.json', 'byline'): 'short ID already used by focus-writing',
    ('header-writing.json', 'reading'): 'related daily pages task in train.json',
    ('header-writing.json', 'ribbons'): 'related ribbon task in train.json',
}


def required_line(source):
    """Locate first mandatory terminator in these preformatted references only."""
    lines = source.splitlines()
    for index, line in enumerate(lines):
        if line.endswith(';') and not (
            line.lstrip().startswith('print(') and lines[index + 1].lstrip().startswith('}')
        ):
            return index + 1
    return None


def family(source):
    """Coarse, overlapping problems grouped by the first matching construct."""
    if source.count('fn ') > 1:
        return 'helper'
    if '    for ' in source or '    while ' in source:
        return 'loop'
    if 'if ' in source:
        return 'choice'
    if '    let ' in source:
        return 'binding'
    return 'consecutive prints'


def parameter_names(suite, row):
    # Paired tasks describe arguments without prescribing identifiers. The other
    # selected specifications supply parameter labels or explicit signatures.
    if suite == 'paired-writing.json':
        return None
    signature = row['source'].split('fn main(')[1].split(')')[0]
    names, types = zip(*(arg.split(': ') for arg in signature.split(', ')))
    assert list(types) == row['params']
    assert all(name in row['task'] for name in names)
    assert 'names' not in row or row['names'] == list(names)
    return list(names)


def check_overlap(rows):
    # IDs are suite-local. Three short names also occur in train.json with
    # unrelated specifications and different inputs, signatures and code.
    training = [r for path in TRAINING for r in json.loads((DATA / path).read_text('utf-8'))]
    assert {r['id'] for r in training} & {r['id'] for r in rows} == {'badge', 'postcard', 'stamps'}
    for key in ('source', 'task'):
        excluded = {''.join(r[key].split()) for r in training if r[key]}
        selected = [''.join(r[key].split()) for r in rows if key in r]
        assert len(set(selected)) == len(selected) and excluded.isdisjoint(selected)


def select():
    rows, exclusions = [], []
    for suite, ids in (READING | WRITING).items():
        for task in json.loads((DATA / suite).read_text(encoding='utf-8')):
            name, source = task['id'], task['source']
            line = required_line(source)
            reason = EXCLUDE.get((suite, name))
            if line is None:
                reason = 'no mandatory terminator in reference'
            elif suite in READING and name not in ids.split():
                reason = 'outside eight selected per reading suite'
            if reason:
                exclusions.append(dict(suite=suite, id=name, reason=reason))
                continue
            row = dict(id=name, suite=suite, source=source, family=family(source))
            if suite in READING:
                row.update(skill='reading', cases=[[task['args'], task['expected']]])
            else:
                row.update(skill='writing' if name in ids.split() else 'repair',
                           task=task['task'], cases=task['cases'], params=task['params'],
                           names=parameter_names(suite, task), helper=task.get('helper'),
                           loop=task.get('loop', False))
                if row['skill'] == 'repair':
                    row['line'] = line
            rows.append(row)
    assert len({r['id'] for r in rows}) == len(rows) == 96
    assert all(sum(r['skill'] == s for r in rows) == 32 for s in ('reading', 'writing', 'repair'))
    check_overlap(rows)
    return rows, exclusions
