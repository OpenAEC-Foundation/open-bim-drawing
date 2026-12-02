"""Lock bootstrap for the pinned, opt-in OCS preview."""
import importlib.util
from pathlib import Path
import tomllib
import unittest

spec=importlib.util.spec_from_file_location("prepare_preview",Path(__file__).parents[1]/"prepare_ocs_projection_preview.py")
preview=importlib.util.module_from_spec(spec)
spec.loader.exec_module(preview)

PRISTINE='''version = 4

[[package]]
name = "bit-set"
version = "0.8.0"

[[package]]
name = "ocs_io"
version = "0.1.0"
dependencies = [
 "base64",
 "serde_json",
]
'''

class PreviewLockTests(unittest.TestCase):
    def test_pristine_lock_gets_package_and_dependency(self):
        value=tomllib.loads(preview.preview_lockfile(PRISTINE))
        packages={p["name"]:p for p in value["package"]}
        self.assertEqual(packages["bim-drawing"],{"name":"bim-drawing","version":"0.1.0"})
        self.assertEqual(packages["ocs_io"]["dependencies"],["base64","bim-drawing","serde_json"])
        self.assertEqual(packages["bit-set"]["version"],"0.8.0")

    def test_second_preparation_is_byte_identical(self):
        first=preview.preview_lockfile(PRISTINE)
        self.assertEqual(preview.preview_lockfile(first),first)

    def test_version_qualified_dependency_in_original_lock(self):
        original=PRISTINE.replace('"base64"','"base64 0.23.1"')
        updated=tomllib.loads(preview.preview_lockfile(original))
        package=next(p for p in updated['package'] if p['name']=='ocs_io')
        self.assertEqual(package['dependencies'],['base64 0.23.1','bim-drawing','serde_json'])

    def test_conflicting_package_is_rejected(self):
        conflicting=PRISTINE+'\n[[package]]\nname = "bim-drawing"\nversion = "9.0.0"\n'
        with self.assertRaises(ValueError):
            preview.preview_lockfile(conflicting)

if __name__=="__main__":unittest.main()
