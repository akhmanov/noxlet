"""Exercise this checkout's company with a pinned CLI and scripted workers only."""

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1]
LEADS = dict(ceo='company-bootstrap', cpo='product-discovery',
             cto='engineering-management', coo='operational-review')
CORE = set(LEADS) | {'developer-1', 'tester', 'reviewer'}
SPECIALISTS = {'developer-2', 'architect', 'researcher', 'ux', 'onboarding', 'release'}


def rehearse(tmp):
    project = tmp / 'company'
    project.mkdir()
    candidate = tmp / 'candidate'
    candidate.mkdir()
    shutil.copyfile(ROOT / 'noxlet.yaml', project / 'noxlet.yaml')
    for folder in ('.noxlet/team', '.noxlet/roles', '.noxlet/skills', '.agents/skills',
                   '.opencode/skills', 'skills/company-operator'):
        shutil.copytree(ROOT / folder, project / folder)
    binary = shutil.copy2(ROOT / 'target/debug/noxlet', tmp / 'controller')
    worker = tmp / 'fixture'
    worker.write_text(f'#!{sys.executable}\n' + (ROOT / 'tests/fixtures/company.py').read_text())
    worker.chmod(0o700)
    env = dict(HOME=str(tmp), NOXLET_HOME=str(tmp / 'state'), NOXLET_PROFILE='trusted',
               NOXLET_TRUSTED_PROJECT=str(project), NOXLET_OPENCODE=str(worker),
               NOXLET_MODEL='test/fixture', PATH='/usr/bin:/bin')

    def cli(*args, refusal=None):
        p = subprocess.run([binary, '--json', *args], cwd=project, env=env,
                           capture_output=True, text=True, timeout=15)
        if refusal:
            assert p.returncode and refusal in p.stderr, (args, p)
            return
        assert p.returncode == 0, (args, p.stderr)
        return json.loads(p.stdout)

    def task(member, title, *, skill=None, after=()):
        args = ['--to', member] if member else []
        if skill:
            args.extend(['--skill', skill])
        if after:
            args.extend(['--after', ','.join(after)])
        if member != 'researcher':
            args.extend(['--workspace', str(candidate)])
        receipt = cli('task', *args, title)
        assert receipt['member'] == (member or 'ceo'), receipt
        return receipt['id']

    def await_task(job, state='done'):
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            row = cli('task', 'show', job)
            if row['state'] == state:
                return row
            assert row['state'] in ('queued', 'running', 'blocked'), (job, row['state'], row['error'])
            time.sleep(.05)
        raise TimeoutError(cli('report')['attention'])

    cli('config', 'validate')
    roster = cli('team')
    assert roster['default_member'] == 'ceo', roster['default_member']
    assert set(roster['team']) == CORE | SPECIALISTS
    # Inspect staged recipients in a separate queue that is never started.
    env['NOXLET_HOME'] = str(tmp / 'intake')
    for member in sorted(SPECIALISTS):
        task(member, 'inspect routing')
    env['NOXLET_HOME'] = str(tmp / 'state')
    for old in ('nox', 'developer'):
        cli('task', '--to', old, 'obsolete', refusal='unknown_member')
    cli('task', '--to', 'ceo', '--skill', 'company-operator', 'denied', refusal='unknown_skill')
    # Even wildcard selection must not expose the external operator skill.
    probe = project / '.noxlet/team/probe.md'
    probe.write_text('---\nskills: "*"\n---\nProbe the catalog.\n')
    catalog = cli('team', 'show', 'probe')['skills']
    assert 'company-bootstrap' in catalog and 'company-operator' not in catalog
    probe.unlink()

    # Discard the receipt and stop before using any task ID.
    title = 'assess baseline-17'
    task(None, title, skill=LEADS['ceo'])
    try:
        cli('start')
        deadline = time.monotonic() + 10
        while cli('status')['tasks']['done'] != 1:
            assert time.monotonic() < deadline, cli('report')['attention']
            time.sleep(.05)
        cli('stop')
        first, = cli('report')['tasks']
        assert first['title'] == title and first['member'] == 'ceo' and first['state'] == 'done'
        leads = [first['id']] + [task(m, title, skill=s) for m, s in LEADS.items() if m != 'ceo']
        triage = task('cpo', 'triage', skill='backlog-management', after=leads)
        choice = task('ceo', 'select', skill='strategic-planning', after=leads + [triage])
        cli('start')
        assert await_task(choice)['evidence'] == 'selected: labels'
        decision = cli('decision', 'show', 'r1')
        assert decision['author'] == 'ceo' and decision['alternatives'] == ['Fallback']
        denied = task('cpo', 'exceed authority', skill='advice-process')
        assert await_task(denied, 'failed')['evidence'] == 'recipient_denied'
        cli('stop')
        cli('task', 'inspect', denied, '--generation', '1', '--reason', 'Denied fixture handoff; checked no child or file change')
        cli('start')
        plan = task('cto', 'implement', after=[choice])
        await_task(plan)
        assert any(t['parent'] == plan and t['member'] == 'developer-1'
                   for t in cli('report')['tasks'])
        for revision in ('v1', 'v2'):
            check = task('cto', 'verify ' + revision, skill='engineering-management', after=[plan])
            verdict = await_task(check)
            assert verdict['generation'] == 2, 'Expected one wait for both checks'
            checks = [t for t in cli('report')['tasks'] if t['parent'] == check]
            assert [t['member'] for t in checks] == ['tester', 'reviewer']
            results = [t['result'] for t in checks]
            if revision == 'v1':
                assert results == ['v1 tested', 'v1 blocked']
                assert verdict['evidence'] == 'v1 held'
                plan = task('developer-1', 'correct', after=[check])
                await_task(plan)
            else:
                assert results == ['v2 tested', 'v2 reviewed']
                assert verdict['evidence'] == 'v2 ready'
        brief = task(None, 'brief', skill='executive-brief', after=[check])
        assert await_task(brief)['evidence'] == 'v2 checked; not released'
        assert (candidate / 'candidate.txt').read_text() == 'v2: labels'
        assert not (project / 'candidate.txt').exists()
        interrupted = task('developer-1', 'interrupted edit')
        deadline = time.monotonic() + 10
        while not (candidate / 'partial').exists():
            assert time.monotonic() < deadline, cli('report')['attention']
            time.sleep(.05)
        cli('stop')
        await_task(interrupted, 'interrupted')
        assert not cli('status')['workers']
        assert (candidate / 'partial').read_text() == 'unverified'
        # Simulate a manual rescue only after confirmed shutdown; never retry the edit.
        (candidate / 'partial').write_text('operator correction')
        cli('task', 'inspect', interrupted, '--generation', '1', '--reason', 'Stopped fixture edit and inspected manual correction')
        cli('start')
        rescue = task('tester', 'inspect rescue')
        assert await_task(rescue)['evidence'] == 'assisted'
    finally:
        cli('stop')
    status = cli('status')
    assert status['supervisor'] == 'stopped' and not status['workers']
    report = cli('report')
    runs = report['attempts']
    assert len(runs) == 24 and all(r['launch_acknowledged'] for r in runs)
    assert {r['member'] for r in runs} == CORE
    assert all(r['route'] == 'test/fixture' for r in runs)
    assert {r['job'] for r in report['attention']} == {denied, interrupted}
    for job in (first['id'], interrupted):
        assert sum(r['job'] == job for r in runs) == 1
    assert all(r['cost'] is None for r in runs)
    assert any(t['id'] == brief and t['result'] == 'v2 checked; not released'
               for t in report['tasks'])
    for t in report['tasks']:
        print(t['id'], t['member'], t['state'], t['result'] or t['error'])
    print('Fixture launches:', {m: sum(r['member'] == m for r in runs) for m in sorted(CORE)})
    print('Stopped; scripted rehearsal only. No live acceptance.')


if __name__ == '__main__':
    if not __debug__:
        raise SystemExit('Run without -O: verification needs assertions.')
    with tempfile.TemporaryDirectory(dir=ROOT / 'target') as folder:
        rehearse(Path(folder).resolve())
