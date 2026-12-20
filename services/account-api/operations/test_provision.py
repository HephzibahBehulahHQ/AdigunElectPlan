import json
import os
import unittest
from unittest.mock import patch
import provision as p


class Setup(unittest.TestCase):
    def setUp(self):
        self.names = {"OTHER": "other"}
        self.writes = []
        self.ready = True
        self.partial = False

    def fake(self, *args, material=None):
        if args[:2] == ("secrets", "list"):
            return json.dumps([{"name": n, "digest": h} for n, h in self.names.items()])
        if "--read-only" in args:
            return json.dumps({"rows": [{"readiness": "electplan-empty-v1"}] if self.ready else []})
        self.writes.append(args)
        if material:
            data = dict(line.split("=") for line in material.decode().splitlines())
            self.assertEqual(set(data), {p.KEY, p.PROOF})
            self.assertNotEqual(data[p.KEY], data[p.PROOF])
            for name, value in data.items():
                self.assertRegex(value, "^[a-f0-9]{72}$")
                self.assertNotIn(value, str(args))
                self.names[name] = p.digest(value)
            if self.partial:
                del self.names[p.KEY]
        else:
            self.assertIn(self.names[p.PROOF], args[2])
            self.assertIn("on conflict (singleton) do nothing", args[2])
            self.assertNotIn(self.names[p.KEY], args[2])
            return '[{"result":"electplan-installed-v1"}]'

    def test_preflight(self):
        p.setup(run=self.fake)
        self.assertFalse(self.writes)

    def test_refuse_existing(self):
        self.ready = False
        with self.assertRaises(RuntimeError):
            p.setup(True, self.fake)
        self.ready = True
        self.names[p.PROOF] = "existing"
        with self.assertRaises(RuntimeError):
            p.setup(True, self.fake)
        self.assertFalse(self.writes)

    def test_install_once(self):
        p.setup(True, self.fake)
        with self.assertRaises(RuntimeError):
            p.setup(True, self.fake)
        self.assertEqual(len(self.writes), 2)

    def test_partial(self):
        self.partial = True
        with self.assertRaises(RuntimeError):
            p.setup(True, self.fake)
        self.assertEqual(len(self.writes), 1)

    def test_memory_file(self):
        def check(argv, **kwargs):
            self.assertIn(p.TARGET, argv)
            self.assertNotIn("fixture", str(argv))
            self.fd, = kwargs["pass_fds"]
            self.assertEqual(os.read(self.fd, 32), b"fixture")
            return p.subprocess.CompletedProcess(argv, 0, b"")
        with patch.object(p.subprocess, "run", check):
            p.cli("secrets", "set", material=b"fixture")
        with self.assertRaises(OSError):
            os.fstat(self.fd)

    def test_reject_ambiguous_cli(self):
        for invalid in [b"{}", b"null", b"[]", b'[{"unexpected":1}]']:
            with self.assertRaises(ValueError):
                p.setup(True, lambda *args: invalid)
