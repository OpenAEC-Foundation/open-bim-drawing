"""Changing a frozen input must prevent accepting a reference export."""
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("compat_manifest", Path(__file__).parents[1] / "compat_manifest.py")
compat = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(compat)

class FreezeTests(unittest.TestCase):
    def reject_edited_export(self,edit):
        root=Path(__file__).resolve().parents[2]
        source=root/"crates/bim-drawing/tests/baselines/ocs-f50150bf.json"
        reference=json.loads(source.read_bytes());edit(reference)
        target=self.root/source.name;target.write_bytes(json.dumps(reference).encode())
        result=subprocess.run(["python",str(Path(compat.__file__)),"check-reference","--reference",str(target),"--fixtures",str(root/"crates/bim-drawing/tests/fixtures/cases.json"),"--evidence",str(root/"docs/provenance/reference-sources.json")],capture_output=True)
        self.assertNotEqual(result.returncode,0,"edited export was accepted")

    def test_edited_export_lines_are_rejected(self):
        def duplicate(reference):
            case=next(c for c in reference["cases"] if c["id"]=="box_cut")
            case["cut"].append(case["cut"][0].copy())
        self.reject_edited_export(duplicate)

    def test_changed_verifier_identity_is_rejected(self):
        self.reject_edited_export(lambda reference:reference.update(verifier_sha256="edited-verifier"))
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        def git(*args):
            return subprocess.check_output(["git", "-C", str(self.root), *args], stderr=subprocess.STDOUT).decode().strip()
        self.git = git
        git("init", "-q")
        (self.root / "kernel.rs").write_bytes(b"fn original() {}\n")
        (self.root / "other.rs").write_bytes(b"fn other() {}\n")
        git("add", ".")
        git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qm", "base")
        self.base = git("rev-parse", "HEAD")
        self.declaration = "#[cfg(test)]\nmod compat;\n"
        with (self.root / "kernel.rs").open("ab") as f:
            f.write(self.declaration.encode())
        (self.root / "helper.rs").write_bytes(b"fn exporter() {}\n")
        self.fixtures = self.root / "fixtures.json"
        self.fixtures.write_text('{"schema":1,"cases":[]}')
        self.manifest = self.root / "manifest.json"

    def prepare(self):
        return compat.prepare(self.root, self.base, ["kernel.rs"], ["helper.rs"], self.declaration, self.fixtures, self.root / "reference.json", "fixture")

    def test_unchanged_snapshot_verifies(self):
        data = self.prepare()
        compat.verify(data)

    def test_changed_fixture_is_rejected(self):
        data = self.prepare()
        self.fixtures.write_text('{"schema":1,"cases":[{"id":"changed"}]}')
        with self.assertRaises(ValueError):
            compat.verify(data)

    def test_changed_kernel_is_rejected(self):
        data = self.prepare()
        (self.root / "kernel.rs").write_text("fn changed() {}")
        with self.assertRaises(ValueError):
            compat.verify(data)

    def test_changed_helper_is_rejected(self):
        data = self.prepare()
        (self.root / "helper.rs").write_text("fn different_exporter() {}")
        with self.assertRaises(ValueError):
            compat.verify(data)

    def test_unreviewed_source_change_is_rejected(self):
        (self.root / "other.rs").write_text("fn different_algorithm() {}")
        with self.assertRaises(ValueError):
            self.prepare()

    def test_changed_original_body_is_rejected_at_prepare(self):
        (self.root / "kernel.rs").write_text("fn changed() {}\n" + self.declaration)
        with self.assertRaises(ValueError):
            self.prepare()

    def test_changed_fixture_hash_fails_closed(self):
        fixtures = {"schema":1,"cases":[]}
        reference = {"schema":1,"consumer":"ocs","base_sha":self.base,
            "originals":{},"files":{},"source_attribution":True,"profile":compat.PROFILE,
            "fixture_sha256":"stale","cases":[]}
        evidence = {"ocs":{"base_sha":self.base,"originals":{},"files":{}}}
        with self.assertRaises(ValueError):
            compat.verify_reference(reference, fixtures, self.fixtures.read_bytes(), evidence)

    def test_missing_reference_is_an_error(self):
        missing = self.root / "not-exported.json"
        result = subprocess.run(["python", str(Path(compat.__file__)), "check-reference", "--reference", str(missing), "--fixtures", str(self.fixtures), "--evidence", str(missing)], capture_output=True)
        self.assertNotEqual(result.returncode,0)

if __name__ == "__main__":
    unittest.main()
