"""Scripted OpenCode adapter for scripts/rehearse-company.py, never a model."""

import json
import os
from pathlib import Path
import subprocess
import sys
import time
from uuid import uuid4


if sys.argv[1] == '--version':
    print('opencode v2.5.1')
    sys.exit()
if sys.argv[2] == '--help':
    print('--format json --model provider/model --standalone --session')
    sys.exit()

assert sys.argv[6] == 'test/fixture'
prompt = sys.argv[7]
member = prompt.split('.')[0].split()[1]
data = json.loads(prompt.rsplit(' Input: ', 1)[1])
assert Path(data['workspace']) == Path.cwd() and Path.cwd().name == 'candidate'
intent = data['instruction']
prior = [t['result'] for t in data.get('prerequisites', [])]
candidate = Path('candidate.txt')


def cli(*args, refusal=None):
    proc = subprocess.run([os.environ['NOXLET_BIN'], '--json', *args], capture_output=True,
                          timeout=5, text=True)
    if refusal:
        assert proc.returncode and json.loads(proc.stderr)['error']['code'] == refusal
        return
    assert proc.returncode == 0, proc.stderr
    return json.loads(proc.stdout)


def respond():
    if intent == 'assess baseline-17':
        assert not prior and 'Active skill ' in prompt
        assert cli('whoami')['member'] == member and cli('report')['attempts']
        return member + ':baseline-17'
    if intent == 'triage':
        assert prior == [m + ':baseline-17' for m in ('ceo', 'cpo', 'cto', 'coo')]
        return 'ready: labels'
    if intent == 'select':
        assert prior[-1] == 'ready: labels' and len(prior) == 5
        if 'consultation' not in data:
            message = cli('ask', '--to', 'cto', '--no-wait', 'assess labels')
            cli('yield', '--after', message['id'])
            return 'Waiting'
        assert data['consultation']['result'] == 'prefer fallback'
        cli('decision', 'add', 'Labels', '--reason', 'Reproduced gap', '--alternative', 'Fallback')
        return 'selected: labels'
    if intent == 'assess labels' and member == 'cto' and 'reply_to' in data:
        return 'prefer fallback'
    if intent == 'exceed authority':
        cli('task', '--to', 'developer-1', 'forbidden change', refusal='recipient_denied')
        cli('fail', 'recipient_denied')
        return 'Refused'
    if intent == 'implement':
        assert prior == ['selected: labels']
        if not data.get('children'):
            child = cli('task', '--to', 'developer-1', '--key', 'patch', 'write labels')
            cli('yield', '--after', child['id'])
            return 'Waiting'
        assert data['children'][0]['result'] == 'v1'
        return 'v1'
    if intent == 'write labels':
        candidate.write_text('v1: label')
        return 'v1'
    if intent.startswith('verify '):
        revision = intent.split()[1]
        assert prior == [revision]
        if not data.get('children'):
            assert cli('status')['budget']['unreserved_runs'] >= 3
            ids = [cli('task', '--to', role, '--key', revision + '-' + role,
                       'check ' + revision)['id'] for role in ('tester', 'reviewer')]
            cli('yield', '--after', ','.join(ids))
            return 'Waiting'
        verdicts = {t['member']: t['result'] for t in data['children']}
        assert verdicts['tester'] == revision + ' tested'
        if verdicts['reviewer'] == revision + ' blocked':
            return revision + ' held'
        assert verdicts['reviewer'] == revision + ' reviewed'
        return revision + ' ready'
    if intent.startswith('check '):
        revision = intent.split()[1]
        assert not prior and len(sys.argv) == 8
        version, label = candidate.read_text().split(': ')
        assert version == revision and label
        if member == 'tester':
            return version + ' tested'
        return version + (' reviewed' if label == 'labels' else ' blocked')
    if intent == 'correct':
        assert prior == ['v1 held']
        candidate.write_text('v2: labels')
        return 'v2'
    if intent == 'brief':
        assert prior == ['v2 ready']
        return 'v2 checked; not released'
    if intent == 'interrupted edit':
        Path('partial').write_text('unverified')
        time.sleep(20)  # Terminated by the supervisor after the edit becomes visible.
        sys.exit(1)
    if intent == 'inspect rescue':
        assert Path('partial').read_text() == 'operator correction'
        return 'assisted'
    raise ValueError(intent)


session = sys.argv[9] if len(sys.argv) > 9 else 'ses_' + uuid4().hex
for part in [dict(type='step-start'), dict(type='text', text=respond()),
             dict(type='step-finish', reason='stop')]:
    print(json.dumps(dict(type=part['type'].replace('-', '_'), sessionID=session, part=part)))
