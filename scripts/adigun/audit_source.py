from pathlib import Path
import hashlib,json
r=Path(__file__).resolve().parents[2];manifest=json.loads((r/'UPSTREAM.json').read_text());count=0
fork=json.loads((r/'FORK_CHANGES.json').read_text())['changes'] if (r/'FORK_CHANGES.json').exists() else {}
for row in manifest['files']:
 name=row['path'];p=r/name
 if name in ['README.md','AGENTS.md']:p=r/'docs/upstream'/name
 elif name.startswith('.github/workflows/'):p=r/'docs/upstream/workflows'/Path(name).name
 if name in fork:
  current=p.read_bytes()
  assert hashlib.sha256(current).hexdigest()==fork[name]['sha256'], 'Unrecorded fork change: '+name
  p=r/'docs/upstream/source'/name
 data=p.read_bytes();actual=hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()
 if actual!=row['git_blob']:raise SystemExit('Upstream preservation mismatch: '+name)
 count+=1
print('Verified all',count,'upstream files, including all editor, parts, model and example source files')
