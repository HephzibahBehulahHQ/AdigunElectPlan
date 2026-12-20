import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


class SourceTimesTest(unittest.TestCase):
    def test_real_commit_times_preserve_changed_files_and_all_content(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            scripts = root / 'scripts/adigun'
            scripts.mkdir(parents=True)
            shutil.copy2(Path(__file__).with_name('restore_source_times.py'), scripts)
            subprocess.run(['git', 'init', '-q'], cwd=root, check=True)
            subprocess.run(['git', 'config', 'user.name', 'Test'], cwd=root, check=True)
            subprocess.run(['git', 'config', 'user.email', 'test@example.invalid'], cwd=root, check=True)
            for name in ['unchanged.rs', 'changed.rs']:
                (root / name).write_text('original')
            env = dict(os.environ, GIT_AUTHOR_DATE='1700000000 +0000', GIT_COMMITTER_DATE='1700000000 +0000')
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            subprocess.run(['git', 'commit', '-qm', 'Initial'], cwd=root, env=env, check=True)
            (root / 'changed.rs').write_text('new real content')
            env.update(GIT_AUTHOR_DATE='1700000060 +0000', GIT_COMMITTER_DATE='1700000060 +0000')
            subprocess.run(['git', 'commit', '-qam', 'Change'], cwd=root, env=env, check=True)
            # A feature authored before the cached main build is integrated later.
            subprocess.run(['git', 'checkout', '-qb', 'feature'], cwd=root, check=True)
            (root / 'merged.rs').write_text('real feature')
            env.update(GIT_AUTHOR_DATE='1700000070 +0000', GIT_COMMITTER_DATE='1700000070 +0000')
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            subprocess.run(['git', 'commit', '-qm', 'Feature'], cwd=root, env=env, check=True)
            subprocess.run(['git', 'checkout', '-q', '-'], cwd=root, check=True)
            (root / 'main.rs').write_text('cached main')
            env.update(GIT_AUTHOR_DATE='1700000080 +0000', GIT_COMMITTER_DATE='1700000080 +0000')
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            subprocess.run(['git', 'commit', '-qm', 'Main'], cwd=root, env=env, check=True)
            env.update(GIT_AUTHOR_DATE='1700000090 +0000', GIT_COMMITTER_DATE='1700000090 +0000')
            subprocess.run(['git', 'merge', '--no-ff', '-qm', 'Integrate', 'feature'], cwd=root, env=env, check=True)
            before = {name: (root / name).read_bytes() for name in ['unchanged.rs', 'changed.rs', 'merged.rs']}
            subprocess.run(['python3', str(scripts / 'restore_source_times.py')], cwd=root, check=True, stdout=subprocess.PIPE)
            self.assertEqual(int((root / 'unchanged.rs').stat().st_mtime), 1700000000)
            self.assertEqual(int((root / 'changed.rs').stat().st_mtime), 1700000060)
            self.assertEqual(int((root / 'merged.rs').stat().st_mtime), 1700000090)
            self.assertEqual(before, {name: (root / name).read_bytes() for name in before})


if __name__ == '__main__':
    unittest.main()
