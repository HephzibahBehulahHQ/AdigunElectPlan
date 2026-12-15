"""Package the complete verified upstream web distribution with our own landing."""
from pathlib import Path
import hashlib,io,json,os,shutil,urllib.request,zipfile,subprocess
ROOT=Path(__file__).resolve().parents[2];out=ROOT/'dist';out.mkdir(exist_ok=True)
url='https://github.com/nilres/OpenECraft/releases/download/v0.1.6/OpenECraft-0.1.6-web.zip'
expected='cd7566b419ca904e0990c7f00eb6e02800837ea6a281aa1d486207897e0d7cf3'
native=out/'studio';native.mkdir(exist_ok=True)
source_dist=os.environ.get('NATIVE_DIST')
if source_dist:
 shutil.copytree(ROOT/source_dist,native,dirs_exist_ok=True)
else:
 req=urllib.request.Request(url,headers={'User-Agent':'AdigunElectPlan-build'})
 data=urllib.request.urlopen(req,timeout=120).read();assert hashlib.sha256(data).hexdigest()==expected,'Native distribution checksum mismatch'
 z=zipfile.ZipFile(io.BytesIO(data))
 for info in z.infolist():
  p=Path(info.filename)
  if p.is_absolute() or '..' in p.parts:raise ValueError('Unsafe archive path')
  if not info.is_dir():
   target=native/p;target.parent.mkdir(parents=True,exist_ok=True);target.write_bytes(z.read(info))
assert (native/'index.html').is_file(),'Missing complete native index.html'
# The configured domain uses Cloudflare email obfuscation. Preserve every legal
# notice verbatim inside its documented email_off block rather than letting the
# edge replace licence email addresses and inject a decoding script.
for legal in native.glob('*LICENSES.html'):
 text=legal.read_text().replace('href="http://github.com/', 'href="https://github.com/')
 legal.write_text(text.replace('<body>', '<body><!--email_off-->').replace('</body>', '<!--/email_off--></body>'))
# Preserve every native asset and licence. Only the HTML wrapper's title/loading
# and operator configuration change; the original Wasm/JS engine is intact.
p=native/'index.html';html=p.read_text();html=html.replace('OpenECraft','AdigunElectPlan').replace('href="icon.svg" type="image/svg+xml"','href="hb.jpg" type="image/jpeg"');p.write_text(html)
shutil.copy2(ROOT/'site/assets/hb.jpg',native/'hb.jpg')
shutil.copy2(ROOT/'site/assets/hb.jpg',native/'social.jpg')
(native/'config.js').write_text('window.OPENECRAFT_SITE='+json.dumps({'partsServer':'https://adigunelectplan.hephzibahbehulah.com/parts','projectServer':'','legal':{'name':'Hephzibah Behulah','text':'AdigunElectPlan by Hephzibah Behulah. Required software notices are retained in the source and distribution files.','privacy':'Project files are handled in your browser. This release has no configured independent hosted parts or collaboration server.'}})+';\n')
for p in (ROOT/'site').rglob('*'):
 if p.is_file():
  target=out/p.relative_to(ROOT/'site');target.parent.mkdir(parents=True,exist_ok=True);shutil.copy2(p,target)
# Fingerprint local executable assets so a progressive release cannot use stale JS/CSS.
page=out/'index.html';markup=page.read_text()
for name in ['app.js','style.css']:
 asset=out/name;stamp=hashlib.sha256(asset.read_bytes()).hexdigest()[:16]
 versioned=asset.with_name(asset.stem+'.'+stamp+asset.suffix)
 asset.rename(versioned);markup=markup.replace(name,versioned.name)
page.write_text(markup)
shutil.copy2(ROOT/'CNAME',out/'CNAME')
(out/'.nojekyll').write_text('')
rev=subprocess.check_output(['git','rev-parse','HEAD'],cwd=ROOT,text=True).strip()
receipt={'product':'AdigunElectPlan','source_commit':rev,'native_release':'0.1.6','native_source_commit':rev if source_dist else '1534b6119ed3fc464086ffbf999977f2e9b9a760','native_archive_sha256':None if source_dist else expected,'native_engine_modified':bool(source_dist),'scope':'Own native editor build with product identity. Native Yoruba/Pidgin and independent hosted server integration remain in progress.','files':{p.relative_to(out).as_posix():hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(out.rglob('*')) if p.is_file()}}
# Cloudflare removes its two email_off markers after preserving legal text.
receipt['edge_files']={p.relative_to(out).as_posix():hashlib.sha256(p.read_bytes().replace(b'<!--email_off-->',b'').replace(b'<!--/email_off-->',b'')).hexdigest() for p in native.glob('*LICENSES.html')}
(out/'release.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps({'files':len(receipt['files']),'source_commit':rev,'native_release':'0.1.6'}))
