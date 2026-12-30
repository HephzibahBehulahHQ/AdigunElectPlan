import copy
import hashlib
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
import verify_native_candidate as native


class NativeCIGateTests(unittest.TestCase):
    def setUp(self):
        self.record = {'repository': 'HephzibahBehulahHQ/AdigunElectPlan', 'validationRun': 123, 'sourceCommit': 'exact-source', 'validationWorkflow': '.github/workflows/studio-preview.yml', 'validationJobs': ['native-checks', 'native-lints']}
        self.run = {'head_sha': 'exact-source', 'path': '.github/workflows/studio-preview.yml'}
        self.jobs = [{'name': name, 'status': 'completed', 'conclusion': 'success', 'steps': [{'name': command, 'conclusion': 'success'} for command in commands]} for name, commands in [('native-checks', native.REQUIRED[:1]), ('native-lints', native.REQUIRED[1:])]]

    def check(self, run=None, jobs=None):
        with patch.object(native, 'api', side_effect=[run or self.run, {'jobs': self.jobs if jobs is None else jobs}]):
            native.check_ci(self.record)

    def test_exact_source_and_three_successful_commands(self):
        self.check()

    def test_wrong_source_missing_lints_and_skipped_commands_rejected(self):
        with self.assertRaises(AssertionError):
            self.check(run={**self.run, 'head_sha': 'other-source'})
        with self.assertRaises(AssertionError):
            self.check(jobs=self.jobs[:1])
        for conclusion in ['skipped', 'failure', 'cancelled']:
            jobs = copy.deepcopy(self.jobs)
            jobs[1]['steps'][1]['conclusion'] = conclusion
            with self.assertRaises(AssertionError):
                self.check(jobs=jobs)
        jobs = copy.deepcopy(self.jobs)
        jobs[0]['status'] = 'in_progress'
        with self.assertRaises(RuntimeError):
            self.check(jobs=jobs)


class NativeSourceGateTests(unittest.TestCase):
    def test_native_fingerprint_normalizes_windows_text_line_endings(self):
        self.assertEqual(native.native_source_bytes('Cargo.toml', b'package\r\nname = "electplan"\r\n'), b'package\nname = "electplan"\n')
        binary = b'\xff\xfe\r\n\x00asset'
        self.assertEqual(native.native_source_bytes('site/assets/icon.png', binary), binary)

    def test_pwa_metadata_and_assets_do_not_invalidate_candidate_but_body_and_native_changes_do(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(['git', 'init', '-q', directory], check=True)
            cargo_source = b'reviewed native source\r\n'
            (root / 'Cargo.toml').write_bytes(cargo_source)
            (root / 'development').mkdir()
            (root / 'development/note.md').write_text('release note')
            (root / 'site').mkdir()
            baseline_index = b'<!doctype html><html><head><meta charset="utf-8"><link rel="manifest" href="manifest.webmanifest"><meta name="theme-color" content="#0b172a"><title>Reviewed editor</title></head><body><main>Native editor landing</main></body></html>'
            (root / 'site/index.html').write_bytes(baseline_index)
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            record = {'schemaVersion': 1, 'product': 'AdigunElectPlan', 'repository': 'HephzibahBehulahHQ/AdigunElectPlan', 'nativeInputs': {
                'Cargo.toml': hashlib.sha256((root / 'Cargo.toml').read_bytes()).hexdigest(),
                'site/index.html': hashlib.sha256(native.native_source_bytes('site/index.html', baseline_index)).hexdigest(),
                'site/_headers': hashlib.sha256(b'previous headers').hexdigest(),
                'site/robots.txt': hashlib.sha256(b'previous robots').hexdigest(),
                'site/sitemap.xml': hashlib.sha256(b'previous sitemap').hexdigest(),
                'site/manifest.webmanifest': hashlib.sha256(b'previous manifest').hexdigest(),
                'site/assets/electplan-192.png': hashlib.sha256(b'previous 192px icon').hexdigest(),
                'site/assets/electplan-512.png': hashlib.sha256(b'previous 512px icon').hexdigest(),
            }}
            with patch.object(native, 'ROOT', root):
                self.assertEqual(native.source(record), 2)
                (root / 'development/note.md').write_text('updated release note')
                self.assertEqual(native.source(record), 2)

                pwa_index = baseline_index.replace(
                    b'<head>',
                    b'<head><meta name="referrer" content="strict-origin-when-cross-origin"><meta name="theme-color" content="#0B172A"><link rel="canonical" href="https://adigunelectplan.hephzibahbehulah.com/"><meta name="description" content="Explore electrical schematics, built-in parts and examples, and 3D panel layout in the native browser editor.">',
                ).replace(
                    b'<link rel="manifest" href="manifest.webmanifest"><meta name="theme-color" content="#0b172a">',
                    b'<link rel="manifest" href="./manifest.webmanifest">',
                )
                self.assertEqual(native.native_source_bytes('site/index.html', pwa_index), baseline_index)
                (root / 'site/index.html').write_bytes(pwa_index)
                (root / 'site/_headers').write_text('/*\n  X-Content-Type-Options: nosniff\n')
                (root / 'site/robots.txt').write_text('Sitemap: https://adigunelectplan.hephzibahbehulah.com/sitemap.xml\n')
                (root / 'site/sitemap.xml').write_text('<urlset><url><loc>https://adigunelectplan.hephzibahbehulah.com/</loc></url></urlset>\n')
                (root / 'site/manifest.webmanifest').write_text('{}')
                (root / 'site/assets').mkdir()
                (root / 'site/assets/electplan-192.png').write_bytes(b'192px install icon')
                (root / 'site/assets/electplan-512.png').write_bytes(b'512px install icon')
                subprocess.run(['git', 'add', '.'], cwd=root, check=True)
                self.assertEqual(native.source(record), 2)

                (root / 'site/index.html').write_bytes(pwa_index.replace(b'Native editor landing', b'Changed renderer/body'))
                with self.assertRaises(AssertionError):
                    native.source(record)
                (root / 'site/index.html').write_bytes(pwa_index)
                (root / 'Cargo.toml').write_bytes(b'different native source\r\n')
                with self.assertRaises(AssertionError):
                    native.source(record)
                (root / 'Cargo.toml').write_text('reviewed native source')
                (root / 'native.rs').write_text('new unreviewed source')
                subprocess.run(['git', 'add', 'native.rs'], cwd=root, check=True)
                with self.assertRaises(AssertionError):
                    native.source(record)


if __name__ == '__main__':
    unittest.main()
