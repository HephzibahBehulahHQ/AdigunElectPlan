"""Owner-private Sites transport adapter; production/native build is unchanged.

Sites static assets are limited to25MiB. Reassemble only the original pinned Wasm
from product-local chunks and verify its exact SHA256 before native initialization.
Never modifies the production dist, Rust, native JS engine, formats or services.
"""
from pathlib import Path
import hashlib,json,os,shutil,sys
ROOT=Path(__file__).resolve().parents[2]
src=ROOT/'dist';out=Path(sys.argv[1] if len(sys.argv)>1 else '/tmp/electplan-sites-package').resolve()
if out==src or src in out.parents or out==ROOT or out in ROOT.parents:raise SystemExit('Use a separate generated preview directory')
marker=out/'.electplan-generated-preview'
if out.exists():
 if not marker.is_file():raise SystemExit('Refusing to replace an unmarked directory')
 shutil.rmtree(out)
out.mkdir(parents=True);marker.write_text('Generated owner-private preview only\n');(out/'.openai').mkdir();shutil.copy2(ROOT/'.openai/hosting.json',out/'.openai/hosting.json')
wasms=list((src/'studio').glob('*.wasm'))
if len(wasms)!=1:raise SystemExit('Expected the original single nativeWASM')
wasm=wasms[0];raw=wasm.read_bytes();sha=hashlib.sha256(raw).hexdigest();release=json.loads((src/'release.json').read_text());relative=wasm.relative_to(src).as_posix()
if release['files'].get(relative)!=sha:raise SystemExit('NativeWASM differs from exact packaged release')
for p in src.rglob('*'):
 if not p.is_file() or p==wasm:continue
 target=out/'dist'/p.relative_to(src);target.parent.mkdir(parents=True,exist_ok=True)
 # Copies are intentional: generated preview HTML/receipt must not mutate prod.
 shutil.copy2(p,target)
parts=[];chunk_size=20*1024*1024
for i,start in enumerate(range(0,len(raw),chunk_size)):
 name=wasm.name+f'.part-{i:02d}.bin';data=raw[start:start+chunk_size];p=out/'dist/studio'/name;p.write_bytes(data);parts.append({'path':name,'bytes':len(data),'sha256':hashlib.sha256(data).hexdigest()})
manifest={'scope':'Owner-private HTTPtransport only; original native engine bytes unchanged','originalPath':relative,'bytes':len(raw),'sha256':sha,'parts':parts,'native_engine_modified':False,'source_release':release['native_release'],'source_archive_sha256':release['native_archive_sha256']}
(out/'dist/studio/native-preview-transport.json').write_text(json.dumps(manifest,indent=2)+'\n')
helper = r"""/* Private-only same-origin native asset delivery. Original JS/WASM untouched. */
(() => {
 const originalFetch=globalThis.fetch.bind(globalThis);let assembled;
 async function originalNative(){
  const pieces=await Promise.all(PART_NAMES.map(async path=>{const response=await originalFetch(new URL(path,globalThis.location.href));if(!response.ok)throw Error('Native transport chunk unavailable');return new Uint8Array(await response.arrayBuffer());}));
  const bytes=new Uint8Array(BYTE_COUNT);let offset=0;for(const piece of pieces){bytes.set(piece,offset);offset+=piece.length;}
  if(offset!==BYTE_COUNT)throw Error('Native transport length mismatch');
  const sha=[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(x=>x.toString(16).padStart(2,'0')).join('');
  if(sha!==EXPECTED_SHA)throw Error('Original nativeWASM SHA256 mismatch');
  globalThis.__electPlanOriginalNativeIntegrity=Object.freeze({sha256:sha,bytes:offset,verified:true,transport:'same-origin chunk delivery'});
  return bytes;
 }
 globalThis.fetch=function(input,init){const url=new URL(typeof input==='string'?input:input.url||String(input),globalThis.location.href);if(url.origin===globalThis.location.origin&&url.pathname.endsWith('/'+WASM_NAME)){assembled ||= originalNative();return assembled.then(bytes=>new Response(bytes,{headers:{'Content-Type':'application/wasm','Content-Length':String(bytes.length)}}));}return originalFetch(input,init);};
 if(typeof globalThis.Worker==='function'){
  const NativeWorker=globalThis.Worker;globalThis.Worker=class extends NativeWorker{constructor(url,options){const path=new URL(String(url),globalThis.location.href);const target=path.origin===globalThis.location.origin&&path.pathname.endsWith('/worker.js')?new URL(options?.type==='module'?'native-preview-worker.mjs':'native-preview-worker.js',path):url;super(target,options);}};
 }
})();
""".replace('WASM_NAME',json.dumps(wasm.name)).replace('PART_NAMES',json.dumps([x['path']for x in parts])).replace('BYTE_COUNT',str(len(raw))).replace('EXPECTED_SHA',json.dumps(sha))
(out/'dist/studio/native-preview-transport.js').write_text(helper)
(out/'dist/studio/native-preview-worker.js').write_text("importScripts('./native-preview-transport.js');\nimportScripts('./worker.js');\n")
(out/'dist/studio/native-preview-worker.mjs').write_text("import './native-preview-transport.js';\nimport './worker.js';\n")
p=out/'dist/studio/index.html';html=p.read_text()
if html.count('<script type="module">')!=1:raise SystemExit('Unexpected native HTMLbootstrap; no adaptation applied')
p.write_text(html.replace('<script type="module">','<script src="./native-preview-transport.js"></script>\n<script type="module">',1))
for original in (src/'studio').rglob('*.js'):
 assert original.read_bytes()==(out/'dist'/original.relative_to(src)).read_bytes(), 'Original native JS modified'
manifest['original_native_JS_unchanged']=True
(out/'dist/studio/native-preview-transport.json').write_text(json.dumps(manifest,indent=2)+'\n')
release['private_transport']=manifest;release['files']={p.relative_to(out/'dist').as_posix():hashlib.sha256(p.read_bytes()).hexdigest()for p in sorted((out/'dist').rglob('*'))if p.is_file()and p.name!='release.json'}
(out/'dist/release.json').write_text(json.dumps(release,indent=2)+'\n')
assembled=b''.join((out/'dist/studio'/x['path']).read_bytes()for x in parts)
assert assembled==raw and hashlib.sha256(assembled).hexdigest()==sha
assert all(p.stat().st_size<=25*1024*1024 for p in (out/'dist').rglob('*')if p.is_file())
print(json.dumps({'preview':str(out),'nativeSHA256':sha,'originalNativeBytes':len(raw),'chunks':len(parts),'allNativeBytesPreserved':True,'productionDistUnmodified':True}))
