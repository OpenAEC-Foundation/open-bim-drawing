import json
from pathlib import Path
import tempfile
import unittest
import verify_contour_support_probe as probe

class IntegrityTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(prefix='contour-integrity-')
        self.root = Path(self.tmp.name)
        (self.root/'compat-runs').mkdir()
        (self.root/'Cargo.toml').write_text('[workspace]\n')
        self.run = self.root/'compat-runs'/'run'
    def tearDown(self):
        self.tmp.cleanup()
    def producer(self):
        state=probe.freeze(self.run,self.root)
        self.assertFalse(self.run.exists())
        self.run.mkdir()
        packet={'run_id':state['run_id'],'freeze_digest':probe.digest(probe.freeze_path(self.run)),'id':'ramp','schema':'contour-support-probe-v1'}
        packet.update({'input_kind':'IFCliteContours','helper_status':'Contours','expected':{'helper_status':'Contours','recovery':'Complete','subpixel':False},'recovery':{'failure':None,'certificate_valid':True,'unresolved':[],'spans':[{}],'oracle_depth_error':0.},'candidates':[{}]})
        (self.run/'ramp.json').write_text(json.dumps(packet))
        manifest={'run_id':state['run_id'],'freeze_digest':packet['freeze_digest'],'files':[{'name':'ramp.json','sha256':probe.digest(self.run/'ramp.json')}]}
        (self.run/'manifest.json').write_text(json.dumps(manifest))
        return state
    def test_freeze_is_fresh_and_detects_changed_source(self):
        probe.freeze(self.run,self.root)
        with self.assertRaises((ValueError,FileExistsError)):probe.freeze(self.run,self.root)
        (self.root/'Cargo.toml').write_text('changed')
        with self.assertRaises(ValueError):probe.check(self.run,self.root)
    def test_packet_hash_and_run_identity_are_verified(self):
        self.producer();probe.check(self.run,self.root)
        (self.run/'ramp.json').write_text('{}')
        with self.assertRaises(ValueError):probe.check(self.run,self.root)
    def test_missing_results_and_wrong_receipts_are_rejected(self):
        state=self.producer()
        with self.assertRaises(ValueError):probe.accept(self.run,self.run/'wrong',self.run/'also-wrong',self.root)
        paths=[]
        for role in ['producer','consumer']:
            path=Path(state['invocations'][role]['receipt']);paths.append(path)
            path.write_text(json.dumps({'admitted':True,'drain_confirmed':True,'exit_code':0,'request_id':role,'finished_utc':'2099-01-01T00:00:00+00:00'}))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
        (self.run/'consumer').mkdir()
        (self.run/'consumer'/'result.json').write_text(json.dumps({'run_id':state['run_id'],'freeze_digest':probe.digest(probe.freeze_path(self.run)),'cases':[{'id':'ramp','status':'Evaluated','matches_expected':True,'tokens_preserved':True}]}))
        probe.accept(self.run,*paths,self.root)
        result_path=self.run/'consumer'/'result.json'
        result=json.loads(result_path.read_text());result['cases'][0]['status']='NotAttempted';result_path.write_text(json.dumps(result))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
        result['cases'][0]['status']='Evaluated';result_path.write_text(json.dumps(result))
        data=json.loads(paths[1].read_text());data['drain_confirmed']=False;paths[1].write_text(json.dumps(data))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)

if __name__=='__main__':unittest.main()
