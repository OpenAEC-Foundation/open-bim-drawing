import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import qualify_silhouette_probe as probe

class QualificationTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        self.roster=patch.object(probe.base,'CASE_IDS',['ramp']);self.roster.start()
        (self.root/'compat-runs').mkdir();(self.root/'Cargo.toml').write_text('[workspace]')
        archive=self.root/probe.ARCHIVE;archive.mkdir(parents=True)
        (archive/'ramp.json').write_text('{"id":"ramp"}')
        (archive/'freeze.json').write_text('{}')
        (archive/'manifest.json').write_text(json.dumps({'freeze_digest':probe.base.digest(archive/'freeze.json'),'files':[{'name':'ramp.json','sha256':probe.base.digest(archive/'ramp.json')}]}))
        self.run=self.root/'compat-runs'/'direct-a';self.state=probe.freeze(self.run,self.root);self.run.mkdir()
        self.receipt=self.run.with_suffix('.receipt.json');self.receipt.write_text(json.dumps({'admitted':True,'drain_confirmed':True,'exit_code':0,'request_id':'real-unit-fixture','finished_utc':'2099-01-01T00:00:00+00:00'}))
        self.row={'id':'ramp','run_id':self.state['run_id'],'input_packet_utf8':(archive/'ramp.json').read_text(),'direct_status':'Computed','direct_candidates':[{}],'direct_visible':[],'support_certificate':True,'tokens_preserved':True,'oracle':[[[0,0],[2,0]],[[2,0],[2,1]],[[2,1],[0,1]],[[0,1],[0,0]]],'direct_measure':{'matches':True,'coverage':1.},'visibility_depth_status':'WithinRecordedBias','direct_visible_depth_surplus_m':0.,'depth_bias_m':.02,'baseline_measure':{'matches':True,'coverage':1.},'baseline_raw_measure':{'matches':True,'coverage':1.},'direct_raw_measure':{'matches':True,'coverage':1.},'helper_status':'Evaluated','helper_measure':{'matches':True,'coverage':1.},'helper_raw_measure':{'matches':True,'coverage':1.},'helper_outline_measure':{'matches':True,'coverage':1.}}
        self.write([self.row])
    def tearDown(self):self.roster.stop();self.tmp.cleanup()
    def write(self,rows):
        (self.run/'result.json').write_text(json.dumps({'schema':'direct-silhouette-result-v1','run_id':self.state['run_id'],'cases':rows}))
    def accept(self):return probe.accept(self.run,self.receipt,self.root)
    def test_stale_source_or_replaced_archive_is_rejected(self):
        self.accept();(self.root/'Cargo.toml').write_text('changed')
        with self.assertRaises(ValueError):self.accept()
    def test_missing_case_or_lost_consumed_bytes_is_rejected(self):
        self.write([])
        with self.assertRaises(ValueError):self.accept()
        self.row['input_packet_utf8']='{}';self.write([self.row])
        with self.assertRaises(ValueError):self.accept()
    def test_unqualified_visibility_refusal_or_receipt_is_not_success(self):
        for field in ['measure','source','status','receipt']:
            with self.subTest(field=field):
                row=json.loads(json.dumps(self.row))
                if field=='measure':row['direct_measure']['matches']=False
                if field=='source':row['support_certificate']=False
                if field=='status':row['direct_status']='Unsupported'
                if field=='receipt':
                    data=probe.base.load(self.receipt);data['drain_confirmed']=False;self.receipt.write_text(json.dumps(data))
                self.write([row])
                with self.assertRaises(ValueError):self.accept()
    def test_required_measurements_cannot_be_erased_or_nonfinite(self):
        for field in ['oracle','depth','nan','raw','baseline']:
            with self.subTest(field=field):
                row=json.loads(json.dumps(self.row))
                if field=='oracle':row['oracle']=None;row['direct_measure']=None
                if field=='depth':row['direct_visible_depth_surplus_m']=None;row['visibility_depth_status']='NotMeasured'
                if field=='nan':row['direct_visible_depth_surplus_m']=float('nan')
                if field=='raw':row['direct_raw_measure']=None
                if field=='baseline':row['baseline_measure']=None
                self.write([row])
                with self.assertRaises(ValueError):self.accept()
if __name__=='__main__':unittest.main()
