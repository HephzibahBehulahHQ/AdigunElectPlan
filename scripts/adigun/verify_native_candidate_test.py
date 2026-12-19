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
    def test_native_changes_and_unreviewed_additions_fail_but_release_notes_do_not(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(['git', 'init', '-q', directory], check=True)
            (root / 'Cargo.toml').write_text('reviewed native source')
            (root / 'development').mkdir()
            (root / 'development/note.md').write_text('release note')
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            record = {'schemaVersion': 1, 'product': 'AdigunElectPlan', 'repository': 'HephzibahBehulahHQ/AdigunElectPlan', 'nativeInputs': {'Cargo.toml': hashlib.sha256((root / 'Cargo.toml').read_bytes()).hexdigest()}}
            with patch.object(native, 'ROOT', root):
                self.assertEqual(native.source(record), 1)
                (root / 'development/note.md').write_text('updated release note')
                self.assertEqual(native.source(record), 1)
                (root / 'Cargo.toml').write_text('different native source')
                with self.assertRaises(AssertionError):
                    native.source(record)
                (root / 'Cargo.toml').write_text('reviewed native source')
                (root / 'native.rs').write_text('new unreviewed source')
                subprocess.run(['git', 'add', 'native.rs'], cwd=root, check=True)
                with self.assertRaises(AssertionError):
                    native.source(record)


if __name__ == '__main__':
    unittest.main()
