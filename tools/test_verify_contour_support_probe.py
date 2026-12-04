import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import verify_contour_support_probe as probe

class IntegrityTests(unittest.TestCase):
    def setUp(self):
        self.roster=patch.object(probe, 'CASE_IDS', ['ramp'], create=True);self.roster.start()
        self.tmp = tempfile.TemporaryDirectory(prefix='contour-integrity-')
        self.root = Path(self.tmp.name)
        (self.root/'compat-runs').mkdir()
        (self.root/'Cargo.toml').write_text('[workspace]\n')
        self.run = self.root/'compat-runs'/'run'
    def tearDown(self):
        self.tmp.cleanup();self.roster.stop()
    def producer(self):
        state=probe.freeze(self.run,self.root)
        self.assertFalse(self.run.exists())
        self.run.mkdir()
        packet={'run_id':state['run_id'],'freeze_digest':probe.digest(probe.freeze_path(self.run)),'id':'ramp','schema':'contour-support-probe-v1'}
        packet.update({'input_kind':'IFCliteContours','helper_status':'Contours','expected':{'helper_status':'Contours','recovery':'Complete','failure':None,'subpixel':False},'recovery':{'failure':None,'certificate_valid':True,'unresolved':[],'spans':[{'edge':0,'interval':[0,1]}],'oracle_depth_error':0.,'supports':[{}]},'candidates':[{'edge':0,'interval':[0,1]}],'edges':[[[0,0],[1,0]]],'rings':[]})
        (self.run/'ramp.json').write_text(json.dumps(packet))
        manifest={'schema':'contour-support-manifest-v1','run_id':state['run_id'],'freeze_digest':packet['freeze_digest'],'files':[{'name':'ramp.json','sha256':probe.digest(self.run/'ramp.json')}]}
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
        (self.run/'consumer'/'result.json').write_text(json.dumps({'schema':'contour-support-visibility-v1','run_id':state['run_id'],'freeze_digest':probe.digest(probe.freeze_path(self.run)),'cases':[{'run_id':state['run_id'],'input_packet_utf8':(self.run/'ramp.json').read_bytes().decode('utf-8'),'id':'ramp','status':'Evaluated','matches_expected':True,'tokens_preserved':True}]}))
        probe.accept(self.run,*paths,self.root)
        result_path=self.run/'consumer'/'result.json'
        result=json.loads(result_path.read_text());result['cases'][0]['status']='NotAttempted';result_path.write_text(json.dumps(result))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
        result['cases'][0]['status']='Evaluated';result_path.write_text(json.dumps(result))
        data=json.loads(paths[1].read_text());data['drain_confirmed']=False;paths[1].write_text(json.dumps(data))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)

    def accepted_fixture(self):
        state=self.producer();paths=[]
        for role in ['producer','consumer']:
            path=Path(state['invocations'][role]['receipt']);paths.append(path)
            path.write_text(json.dumps({'admitted':True,'drain_confirmed':True,'exit_code':0,'request_id':role,'finished_utc':'2099-01-01T00:00:00+00:00'}))
        (self.run/'consumer').mkdir()
        result={'schema':'contour-support-visibility-v1','run_id':state['run_id'],'freeze_digest':probe.digest(probe.freeze_path(self.run)),'cases':[{'run_id':state['run_id'],'input_packet_utf8':(self.run/'ramp.json').read_bytes().decode('utf-8'),'id':'ramp','status':'Evaluated','matches_expected':True,'tokens_preserved':True}]}
        (self.run/'consumer/result.json').write_text(json.dumps(result))
        probe.accept(self.run,*paths,self.root)
        return paths
    def mutate_packet(self, change, rebind=False):
        path=self.run/'ramp.json';p=probe.load(path);change(p);path.write_text(json.dumps(p))
        m=probe.load(self.run/'manifest.json');m['files'][0]['sha256']=probe.digest(path);(self.run/'manifest.json').write_text(json.dumps(m))
        if rebind:
            r=probe.load(self.run/'consumer/result.json');r['cases'][0]['input_packet_utf8']=path.read_bytes().decode('utf-8');(self.run/'consumer/result.json').write_text(json.dumps(r))
    def test_consumed_bytes_cannot_be_replaced_after_visibility(self):
        paths=self.accepted_fixture()
        self.mutate_packet(lambda p:p.update({'note':'changed after consumption'}))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
    def test_frozen_roster_cannot_shrink(self):
        self.producer()
        state=probe.load(probe.freeze_path(self.run));state['case_ids']=['ramp','hole']
        probe.freeze_path(self.run).write_text(json.dumps(state))
        packet=probe.load(self.run/'ramp.json');packet['freeze_digest']=probe.digest(probe.freeze_path(self.run));(self.run/'ramp.json').write_text(json.dumps(packet))
        m=probe.load(self.run/'manifest.json');m['freeze_digest']=packet['freeze_digest'];m['files'][0]['sha256']=probe.digest(self.run/'ramp.json');(self.run/'manifest.json').write_text(json.dumps(m))
        with self.assertRaises(ValueError):probe.check(self.run,self.root)
    def test_partial_nominal_domain_and_missing_hole_fail(self):
        paths=self.accepted_fixture()
        self.mutate_packet(lambda p:(p['recovery']['spans'][0].update({'interval':[0,.5]}),p['candidates'][0].update({'interval':[0,.5]})),True)
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
    def test_whole_missing_ring_cannot_remove_its_expectation(self):
        paths=self.accepted_fixture()
        outer=[[0,0],[4,0],[4,4],[0,4]];hole=[[1,1],[3,1],[3,3],[1,3]]
        self.mutate_packet(lambda p:(p.update({'rings':[outer]}),p['expected'].update({'nominal_rings':[outer,hole]})),True)
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
    def test_failure_class_cannot_be_replaced_by_resource_refusal(self):
        paths=self.accepted_fixture()
        self.mutate_packet(lambda p:(p.update({'input_kind':'DirectLiftingControl'}),p['expected'].update({'recovery':'Unresolved'}),p['recovery'].update({'failure':'ResourceLimit','unresolved':[{}],'spans':[]})),True)
        r=probe.load(self.run/'consumer/result.json');r['cases'][0]['status']='NotAttempted';(self.run/'consumer/result.json').write_text(json.dumps(r))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
    def test_raster_limit_does_not_excuse_an_unrelated_missing_side(self):
        paths=self.accepted_fixture()
        self.mutate_packet(lambda p:p['expected'].update({'subpixel':True}),True)
        r=probe.load(self.run/'consumer/result.json');r['cases'][0].update({'status':'RasterLimit','matches_expected':False});(self.run/'consumer/result.json').write_text(json.dumps(r))
        with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)
    def test_manifest_result_versions_and_row_run_are_checked(self):
        paths=self.accepted_fixture();path=self.run/'consumer/result.json';result=probe.load(path)
        for key in ['schema','run_id']:
            changed=json.loads(json.dumps(result));changed['cases'][0]['run_id']='another' if key=='run_id' else result['cases'][0]['run_id']
            if key=='schema':changed['schema']='future'
            path.write_text(json.dumps(changed))
            with self.subTest(field=key):
                with self.assertRaises(ValueError):probe.accept(self.run,*paths,self.root)

if __name__=='__main__':unittest.main()
