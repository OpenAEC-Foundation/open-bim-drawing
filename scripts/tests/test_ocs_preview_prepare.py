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
    def test_warning_text_is_localized_and_repeatable(self):
        original='ifc2plan =\n    .create = Create Floor Plan\n'
        changed=preview.warning_locale(original,'Geometry warning. You can still create a plan.')
        self.assertIn('.geometry-warning = Geometry warning.',changed)
        self.assertEqual(preview.warning_locale(changed,'Geometry warning. You can still create a plan.'),changed)

    def test_reader_manifest_is_optional_and_idempotent(self):
        original='[features]\ntest-hooks = []\n[dependencies]\n'
        result=preview.reader_manifest(original,Path('C:/drawing'))
        parsed=tomllib.loads(result)
        self.assertIn('dep:bim-drawing-ifc',parsed['features']['shared-projection'])
        self.assertTrue(parsed['dependencies']['bim-drawing-ifc']['optional'])
        self.assertEqual(parsed['dependencies']['bim-drawing-ifc']['path'],'C:/drawing/crates/bim-drawing-ifc')
        self.assertEqual(preview.reader_manifest(result,Path('C:/drawing')),result)

    def test_existing_reader_lock_graph_is_preserved(self):
        existing=preview.preview_lockfile(PRISTINE)
        self.assertEqual(preview.preview_lockfile(existing),existing)

    def test_changed_checkout_updates_both_paths(self):
        original='[features]\ntest-hooks = []\n[dependencies]\n'
        first=preview.reader_manifest(original,Path('C:/old'))
        changed=tomllib.loads(preview.reader_manifest(first,Path('C:/new')))
        for name in ['bim-drawing','bim-drawing-ifc']:
            self.assertEqual(changed['dependencies'][name]['path'],f'C:/new/crates/{name}')

    def test_source_descriptor_is_provided_at_both_load_sites(self):
        for label in ['&path', '&path.to_string_lossy()']:
            original='ifc_plan::load_model(&bytes)'
            result=preview.source_load_site(original,label)
            self.assertIn('load_model_for_source(&bytes, ifc_plan::source_basename('+label+'))',result)
            self.assertEqual(preview.source_load_site(result,label),result)

    def test_pristine_lock_gets_package_and_dependency(self):
        value=tomllib.loads(preview.preview_lockfile(PRISTINE))
        packages={p["name"]:p for p in value["package"]}
        self.assertEqual(packages["bim-drawing"],{"name":"bim-drawing","version":"0.1.0"})
        self.assertEqual(packages["ocs_io"]["dependencies"],["base64","bim-drawing","bim-drawing-ifc","serde_json"])
        self.assertEqual(packages['bim-drawing-ifc']['dependencies'],['bim-drawing','ifc-lite-core','ifc-lite-geometry','ifc-lite-processing','sha2 0.11.1'])
        self.assertEqual(packages["bit-set"]["version"],"0.8.0")

    def test_second_preparation_is_byte_identical(self):
        first=preview.preview_lockfile(PRISTINE)
        self.assertEqual(preview.preview_lockfile(first),first)

    def test_version_qualified_dependency_in_original_lock(self):
        original=PRISTINE.replace('"base64"','"base64 0.23.1"')
        updated=tomllib.loads(preview.preview_lockfile(original))
        package=next(p for p in updated['package'] if p['name']=='ocs_io')
        self.assertEqual(package['dependencies'],['base64 0.23.1','bim-drawing','bim-drawing-ifc','serde_json'])

    def test_conflicting_package_is_rejected(self):
        conflicting=PRISTINE+'\n[[package]]\nname = "bim-drawing"\nversion = "9.0.0"\n'
        with self.assertRaises(ValueError):
            preview.preview_lockfile(conflicting)

    def test_partial_reader_lock_graph_is_rejected(self):
        complete=preview.preview_lockfile(PRISTINE)
        invalid=complete.replace(' "bim-drawing-ifc",\n','')
        with self.assertRaises(ValueError): preview.preview_lockfile(invalid)

    def test_load_sites_preserve_old_basename_identity(self):
        old='ifc_plan::load_model(&bytes)'
        for label in ['&path','&path.to_string_lossy()']:
            self.assertIn('source_basename(',preview.source_load_site(old,label))

if __name__=="__main__":unittest.main()
