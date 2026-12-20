"""Generate a per-release worker containing only this package's public Studio assets."""
from pathlib import Path
import hashlib
import json


def add_worker(out):
    def include(p):
        if p.parent == out:
            return p.name in {'index.html', 'manifest.webmanifest'} or (
                p.name != 'studio-worker.js' and p.suffix in {'.css', '.js', '.mjs'})
        if p.is_relative_to(out / 'studio'):
            return p.suffix in {'.wasm', '.js', '.tsv', '.ico', '.svg'} or p.name == 'index.html'
        if p.is_relative_to(out / 'assets'):
            return p.suffix in {'.jpg', '.png', '.webp', '.ttf'} or p.name in {'catalogue.json', 'navigation.json'}
        return False

    files = {p.relative_to(out).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
             for p in sorted(out.rglob('*')) if p.is_file() and include(p)}
    assert 'index.html' in files and 'studio/index.html' in files and any(p.endswith('.wasm') for p in files)
    data = json.dumps(files, sort_keys=True)
    tag = hashlib.sha256(data.encode()).hexdigest()
    worker = Path(__file__).with_name('offline-worker.js').read_text()
    (out / 'studio-worker.js').write_text(worker.replace('__BUILD__', tag).replace('__FILES__', data))
