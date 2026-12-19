import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from audit_source import audit


class ProvenanceTests(unittest.TestCase):
    def test_only_exact_reviewed_native_changes_are_allowed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'development').mkdir()
            original = b'upstream code'
            blob = hashlib.sha1(b'blob ' + str(len(original)).encode() + b'\0' + original).hexdigest()
            provenance = {'files': [{'path': 'native.rs', 'git_blob': blob}]}
            scope = {'schemaVersion': 1, 'product': 'AdigunElectPlan', 'changes': {}}
            (root / 'UPSTREAM.json').write_text(json.dumps(provenance))
            record = root / 'development/native-fork-scope.json'
            record.write_text(json.dumps(scope))
            target = root / 'native.rs'
            target.write_bytes(original)
            self.assertEqual(audit(root)['exactReviewedForkFiles'], 0)
            target.write_bytes(b'owner-reviewed native UI')
            with self.assertRaises(AssertionError):
                audit(root)
            scope['changes']['native.rs'] = {'upstreamGitBlob': blob, 'productSHA256': hashlib.sha256(target.read_bytes()).hexdigest(), 'scope': 'Native floating Studio'}
            record.write_text(json.dumps(scope))
            self.assertEqual(audit(root)['exactReviewedForkFiles'], 1)
            target.write_bytes(b'unreviewed follow-up')
            with self.assertRaises(AssertionError):
                audit(root)
            target.write_bytes(original)
            with self.assertRaises(AssertionError):
                audit(root)
            provenance['files'][0]['path'] = '../outside'
            (root / 'UPSTREAM.json').write_text(json.dumps(provenance))
            with self.assertRaises(AssertionError):
                audit(root)


if __name__ == '__main__':
    unittest.main()
