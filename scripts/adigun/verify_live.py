"""Verify actual HTTPS Pages delivery against this checkout and its complete receipt."""
import concurrent.futures,hashlib,json,os,subprocess,time
base='https://adigunelectplan.hephzibahbehulah.com/'
expected=os.environ.get('GITHUB_SHA') or subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip()
def fetch(path):
 return subprocess.check_output(['curl','--fail','--silent','--show-error','--max-time','60',base+path])
for attempt in range(24):
 try:
  receipt=json.loads(fetch('release.json?revision='+expected))
  if receipt['source_commit']==expected:break
 except (ValueError,KeyError,subprocess.CalledProcessError):pass
 time.sleep(5)
else:raise RuntimeError('Expected source revision was not delivered by Pages')
def check(item):
 path,digest=item
 assert not path.startswith('/') and '..' not in path.split('/'), 'Invalid receipt path'
 actual=hashlib.sha256(fetch(path+'?revision='+expected)).hexdigest()
 assert actual in {digest,receipt.get('edge_files',{}).get(path)}, 'Served content mismatch: '+path
 return path
with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
 paths=list(pool.map(check,receipt['files'].items()))
metadata=json.loads(fetch('.well-known/hb-product.json'))
assert metadata['division']=='Elektroniker' and metadata['status']=='published' and metadata['url']==base
print(json.dumps({'verified_url':base,'source_commit':expected,'verified_files':len(paths),'native_release':receipt['native_release']}))
