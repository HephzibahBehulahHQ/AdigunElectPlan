"""Restore tracked files' actual last-change times for Cargo's cached fingerprints.

Merge changes use their integration time on this branch, so an older feature
commit cannot look older than cached binaries from its first parent. Changed
files retain their newer commit time; source contents and test selection
are not modified. Full history is required rather than guessing file ages.
"""
from pathlib import Path
import os
import subprocess

root = Path(__file__).resolve().parents[2]
assert subprocess.check_output(['git', 'rev-parse', '--is-shallow-repository'], cwd=root, text=True).strip() == 'false', 'Full source history is required'
tracked = set(subprocess.check_output(['git', 'ls-files', '-z'], cwd=root, text=True).split('\0'))
log = subprocess.check_output(['git', '-c', 'core.quotepath=false', 'log', '--first-parent', '--diff-merges=first-parent', '--format=TIMESTAMP:%ct', '--name-only', '--diff-filter=AM'], cwd=root, text=True)
stamp = None
seen = set()
for line in log.splitlines():
    if line.startswith('TIMESTAMP:'):
        stamp = int(line.partition(':')[2])
    elif line and line in tracked and line not in seen:
        file = root / line
        if file.is_file() and not file.is_symlink():
            os.utime(file, (stamp, stamp))
        seen.add(line)
print(f'Restored actual last-change times for {len(seen)} tracked paths; no source content or test selection changed.')
