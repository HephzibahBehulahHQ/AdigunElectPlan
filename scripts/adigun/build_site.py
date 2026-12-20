"""Package the owner-reviewed product-native Studio and unchanged product landing.

CI may reuse this repository's exact native candidate. A standalone checkout can
build the complete included Rust source instead; no other product repo is needed.
"""
from pathlib import Path
import hashlib
from offline import add_worker
import json
import os
import shutil
import subprocess
from verify_native_candidate import source

ROOT = Path(__file__).resolve().parents[2]
candidate = json.loads((ROOT / 'development/native-studio-candidate.json').read_text())
source(candidate)
provided = os.environ.get('ELECTPLAN_NATIVE_DIR')
if provided:
    native_input = Path(provided).resolve()
    assert (native_input / 'index.html').is_file(), 'Approved native distribution missing'
    for name, digest in candidate['nativeFiles'].items():
        path = (native_input / name).resolve()
        path.relative_to(native_input)
        assert hashlib.sha256(path.read_bytes()).hexdigest() == digest, 'Native candidate mismatch: ' + name
    assert {p.relative_to(native_input).as_posix() for p in native_input.rglob('*') if p.is_file()} == set(candidate['nativeFiles']), 'Unexpected native distribution files'
    build_mode = 'verified-own-repository-ci-candidate'
else:
    env = dict(os.environ, OPENECRAFT_BUILD_ID=candidate['sourceCommit'], CARGO_INCREMENTAL='0', CARGO_BUILD_JOBS='4', CARGO_PROFILE_WEB_OPT_LEVEL='1', CARGO_PROFILE_WEB_DEBUG='0', CARGO_PROFILE_WEB_LTO='false', CARGO_PROFILE_WEB_CODEGEN_UNITS='16', CARGO_PROFILE_WEB_STRIP='symbols', CARGO_PROFILE_RELEASE_OPT_LEVEL='0', CARGO_PROFILE_RELEASE_DEBUG='0', CARGO_PROFILE_RELEASE_LTO='false')
    subprocess.run(['trunk', 'build', '--release', '--config', 'Trunk.preview.toml'], cwd=ROOT / 'openecraft', env=env, check=True)
    native_input = ROOT / 'target/studio-preview'
    build_mode = 'rebuilt-from-complete-owned-native-source'
assert list(native_input.glob('*.wasm')), 'Native source build has no WebAssembly'
out = ROOT / 'dist'
if out.exists():
    assert (out / '.electplan-generated-dist').is_file(), 'Refusing to replace unmarked output'
    shutil.rmtree(out)
out.mkdir()
(out / '.electplan-generated-dist').write_text('Generated independently from this product repository.\n')
native = out / 'studio'
shutil.copytree(native_input, native, ignore=shutil.ignore_patterns('.trunk-lock'))
# Preserve every legal notice while preventing the documented edge email rewrite.
for legal in native.glob('*LICENSES.html'):
    text = legal.read_text().replace('href="http://github.com/', 'href="https://github.com/')
    legal.write_text(text.replace('<body>', '<body><!--email_off-->').replace('</body>', '<!--/email_off--></body>'))
config = {'partsServer': '/parts', 'projectServer': '/projects', 'legal': {'name': 'Hephzibah Behulah', 'text': 'AdigunElectPlan independently builds this native Studio. Original and third-party licences accompany the distribution.', 'privacy': 'Project files stay in browser storage or local downloads unless you explicitly configure this product’s independent services. This static Studio release does not provide a hosted account service.'}}
# Old desktop shortcuts can point directly at the editor directory. Unqualified
# launches must go through the same recovery choice as a new installation.
# Keep native wiring, share-link and server-project deep links intact.
(native / 'config.js').write_text(
    "if (window === window.top && !location.hash) location.replace('../#studio');\n"
    'window.OPENECRAFT_SITE=' + json.dumps(config) + ';\n')
for path in (ROOT / 'site').rglob('*'):
    if path.is_file():
        target = out / path.relative_to(ROOT / 'site')
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(path, target)
page = out / 'index.html'
markup = page.read_text()
for name in ['app.js', 'style.css', 'cinematic.mjs', 'cinematic.css']:
    asset = out / name
    stamp = hashlib.sha256(asset.read_bytes()).hexdigest()[:16]
    versioned = asset.with_name(asset.stem + '.' + stamp + asset.suffix)
    asset.rename(versioned)
    markup = markup.replace(name, versioned.name)
page.write_text(markup)
shutil.copy2(ROOT / 'CNAME', out / 'CNAME')
(out / '.nojekyll').write_text('')
revision = os.environ.get('GITHUB_SHA') or subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
add_worker(out)
receipt = {'product': 'AdigunElectPlan', 'source_commit': revision, 'native_release': 'AdigunElectPlan-native-studio-20261219', 'native_source_commit': candidate['sourceCommit'], 'native_build_mode': build_mode, 'native_engine_modified': True, 'native_source_inputs_sha256': hashlib.sha256(json.dumps(candidate['nativeInputs'], sort_keys=True).encode()).hexdigest(), 'native_validation_run': candidate['validationRun'], 'native_ci_verified': os.environ.get('ELECTPLAN_NATIVE_CI_VERIFIED') == '1', 'scope': 'Owner-approved native Studio layout and display-branding milestone. Original technical identifiers, project formats and sample authorship preserved. Native Yoruba/Pidgin and hosted account/parts/project services remain incomplete; header utilities follow in a separate PR.', 'files': {p.relative_to(out).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(out.rglob('*')) if p.is_file()}}
receipt['edge_files'] = {p.relative_to(out).as_posix(): hashlib.sha256(p.read_bytes().replace(b'<!--email_off-->', b'').replace(b'<!--/email_off-->', b'')).hexdigest() for p in native.glob('*LICENSES.html')}
(out / 'release.json').write_text(json.dumps(receipt, indent=2) + '\n')
print(json.dumps({'files': len(receipt['files']), 'source_commit': revision, 'native_source_commit': candidate['sourceCommit'], 'native_build_mode': build_mode}))
