"""Bind a production package to this product's tested native source and CI run."""
from pathlib import Path
import hashlib
import json
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
PWA_STATIC_PATHS = {
    'site/_headers',
    'site/robots.txt',
    'site/sitemap.xml',
    'site/manifest.webmanifest',
    'site/assets/electplan-192.png',
    'site/assets/electplan-512.png',
}

def native_input(path):
    return bool(path) and path not in PWA_STATIC_PATHS and (path == 'scripts/adigun/restore_source_times.py' or not path.startswith(('development/', 'scripts/adigun/', 'tests/adigun/'))) and path not in {'.github/workflows/publish.yml', 'PROJECT_STATUS.md'}


def native_source_bytes(path, content):
    # Git may check text files out with CRLF on Windows. Fingerprint the same
    # canonical text bytes used by the Linux release workflow.
    try:
        content.decode('utf-8')
    except UnicodeDecodeError:
        pass
    else:
        content = content.replace(b'\r\n', b'\n')
    if path != 'site/index.html':
        return content
    # Keep the whole page in the native fingerprint. Normalize only the SEO/PWA
    # head tags changed by the static-installability increment.
    for tag in (
        b'<meta name="referrer" content="strict-origin-when-cross-origin">',
        b'<link rel="canonical" href="https://adigunelectplan.hephzibahbehulah.com/">',
        b'<meta name="description" content="Explore electrical schematics, built-in parts and examples, and 3D panel layout in the native browser editor.">',
        b'<meta name="theme-color" content="#0B172A">',
        b'<meta name="theme-color" content="#0b172a">',
    ):
        content = content.replace(tag, b'')
    content = content.replace(
        b'<link rel="manifest" href="./manifest.webmanifest">',
        b'<link rel="manifest" href="manifest.webmanifest">',
    )
    manifest_tag = b'<link rel="manifest" href="manifest.webmanifest">'
    content = content.replace(manifest_tag, manifest_tag + b'<meta name="theme-color" content="#0b172a">', 1)
    return content


REQUIRED = ['Run cargo test --workspace --locked', 'Run cargo clippy --workspace --all-targets --locked -- -D warnings', 'Run cargo clippy -p openecraft -p openecraft-parts-manager -p openecraft-website --target wasm32-unknown-unknown --locked -- -D warnings']


def source(record):
    assert record['schemaVersion'] == 1 and record['product'] == 'AdigunElectPlan'
    assert record['repository'] == 'HephzibahBehulahHQ/AdigunElectPlan'
    paths = subprocess.check_output(['git', 'ls-files', '-z'], cwd=ROOT, text=True).split('\0')
    inputs = {}
    raw_inputs = {}
    for path in paths:
        if not native_input(path):
            continue
        content = (ROOT / path).read_bytes()
        inputs[path] = hashlib.sha256(native_source_bytes(path, content)).hexdigest()
        raw_inputs[path] = hashlib.sha256(content).hexdigest()
    expected_inputs = {p: digest for p, digest in record['nativeInputs'].items() if p not in PWA_STATIC_PATHS}
    assert set(inputs) == set(expected_inputs) and all(
        expected_inputs[path] in {inputs[path], raw_inputs[path]} for path in expected_inputs
    ), 'Native source differs from the tested candidate; run the native gates for the changed source.'
    return len(inputs)


def api(path):
    return json.loads(subprocess.check_output(['gh', 'api', path], text=True))


def check_ci(record, wait=False):
    repo = record['repository']
    run = api(f'repos/{repo}/actions/runs/{record["validationRun"]}')
    assert run['head_sha'] == record['sourceCommit'], 'Wrong native validation source'
    assert run['path'] == record['validationWorkflow'], 'Wrong native validation workflow'
    for _ in range(480 if wait else 1):
        jobs = api(f'repos/{repo}/actions/runs/{record["validationRun"]}/jobs')['jobs']
        expected = {'native-checks': REQUIRED[:1], 'native-lints': REQUIRED[1:]}
        assert record['validationJobs'] == list(expected), 'Unexpected native validation jobs'
        selected = {name: [j for j in jobs if j['name'] == name] for name in expected}
        assert all(len(group) == 1 for group in selected.values()), 'Missing or duplicate native validation job'
        selected = {name: group[0] for name, group in selected.items()}
        for name, job in selected.items():
            if job['status'] == 'completed':
                assert job['conclusion'] == 'success', 'Native validation failed: ' + name + ': ' + str(job['conclusion'])
                steps = {step['name']: step['conclusion'] for step in job['steps']}
                assert all(steps.get(command) == 'success' for command in expected[name]), 'A mandatory native check did not pass'
        if all(job['status'] == 'completed' for job in selected.values()):
            return
        if not wait:
            raise RuntimeError('Native validation is still running')
        print('Waiting for the three mandatory native checks for ' + record['sourceCommit'], flush=True)
        time.sleep(15)
    raise RuntimeError('Native validation did not complete in the release window')


if __name__ == '__main__':
    record = json.loads((ROOT / 'development/native-studio-candidate.json').read_text())
    count = source(record)
    if '--source-only' not in sys.argv:
        check_ci(record, '--wait' in sys.argv)
    print(json.dumps({'product': record['product'], 'nativeSource': record['sourceCommit'], 'verifiedSourceInputs': count, 'ciChecked': '--source-only' not in sys.argv}))
