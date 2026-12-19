"""Verify imported provenance and the exact owner-reviewed native fork changes."""
from pathlib import Path
import hashlib
import json


def audit(root):
    root = Path(root).resolve()
    imported = json.loads((root / 'UPSTREAM.json').read_text())
    scope = json.loads((root / 'development/native-fork-scope.json').read_text())
    assert scope['schemaVersion'] == 1 and scope['product'] == 'AdigunElectPlan'
    approved = scope['changes']
    seen = set()
    count = 0
    for row in imported['files']:
        name = row['path']
        path = Path(name)
        assert not path.is_absolute() and '..' not in path.parts, 'Nonlocal provenance path'
        if name in ['README.md', 'AGENTS.md']:
            path = Path('docs/upstream') / name
        elif name.startswith('.github/workflows/'):
            path = Path('docs/upstream/workflows') / path.name
        path = (root / path).resolve()
        path.relative_to(root)
        data = path.read_bytes()
        blob = hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()
        if blob != row['git_blob']:
            change = approved.get(name)
            assert change and change['upstreamGitBlob'] == row['git_blob'], 'Unreviewed source change: ' + name
            assert change['productSHA256'] == hashlib.sha256(data).hexdigest(), 'Reviewed source mismatch: ' + name
            assert change.get('scope'), 'Missing change scope: ' + name
            seen.add(name)
        count += 1
    assert seen == set(approved), 'Stale or unknown approved fork paths'
    return {'upstreamFilesVerified': count, 'exactReviewedForkFiles': len(seen), 'provenancePreserved': True}


if __name__ == '__main__':
    print(json.dumps(audit(Path(__file__).resolve().parents[2])))
