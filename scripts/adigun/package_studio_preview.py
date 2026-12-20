"""Package the real rebuilt native editor for owner review, never production release."""
from pathlib import Path
import hashlib
from offline import add_worker
import json
import os
import shutil

root = Path(__file__).resolve().parents[2]
out = root / 'target/review-website'
native = root / 'target/studio-preview'
assert (native / 'index.html').is_file(), 'Native source build is missing'
assert list(native.glob('*.wasm')), 'Native source WebAssembly is missing'
shutil.copytree(root / 'site', out, dirs_exist_ok=True)
shutil.copytree(native, out / 'studio', dirs_exist_ok=True)
config = {
    'partsServer': '/parts', 'projectServer': '/projects',
    'legal': {
        'name': 'Hephzibah Behulah',
        'text': 'AdigunElectPlan native Studio review build. Original and third-party licences accompany this distribution.',
        'privacy': 'Isolated review build. No hosted account, parts or collaboration service is configured. Use sample projects only.'
    }
}
(out / 'studio/config.js').write_text('window.OPENECRAFT_SITE=' + json.dumps(config) + ';\n')
if os.environ.get('ADIGUNELECTPLAN_MANAGED_STUDIO') == 'enabled':
    app = out / 'app.js'
    app.write_text(app.read_text().replace('    chooseWorkspace();', '    launch();'))
add_worker(out)
files = {p.relative_to(out).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
         for p in sorted(out.rglob('*')) if p.is_file()}
receipt = {
    'product': 'AdigunElectPlan', 'source_commit': os.environ['GITHUB_SHA'],
    'native_engine_modified': True, 'native_built_from_this_source': True,
    'scope': 'Unapproved native Studio preview; landing source files preserved. Not a production release.',
    'profile': 'web with low-optimisation review overrides; not a production performance certificate',
    'precomputed_example_routing': 'Preview omits the optional routing cache; native routing remains available.',
    'accounts': 'Managed review build. Provider acceptance pending.' if os.environ.get('ADIGUNELECTPLAN_MANAGED_STUDIO')=='enabled' else 'Not configured in isolated preview; no real user data imported.', 'files': files
}
(out / 'release.json').write_text(json.dumps(receipt, indent=2) + '\n')
print(json.dumps({'source': receipt['source_commit'], 'files': len(files), 'preview_only': True}))
