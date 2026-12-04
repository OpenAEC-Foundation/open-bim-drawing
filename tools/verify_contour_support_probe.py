"""Light integrity verifier only; never launches a build."""
from pathlib import Path
import argparse
from datetime import datetime, timezone
import hashlib
import json
import subprocess
import uuid
import math
ROOT = Path(__file__).resolve().parents[1]
CASE_IDS = ['ramp','crossing','occluder','self-occluder','subpixel-occluder',
            'tied-surfaces','stacked-surfaces','horizontal-cylinder-24','ring-hole',
            'real-1mm-gap','roof-interior-ridge','ramp-clipped','box-whole-band',
            'box-clipped-no-caps','coplanar-contact','edge-on-control',
            'near-edge-on-control','mm-rebased','repeated-placements',
            'equal-id-two-sources','ifc-placed-walls-40','ifc-placed-walls-41',
            'ifc-millimetre-walls-40','ifc-wall-with-opening-41']
def digest(path):
    if Path(path).stat().st_size>8*1024*1024:raise ValueError('input byte limit')
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def freeze_path(run):
    run=Path(run)
    return run.with_name(run.name+'.freeze.json')
def inputs(root):
    paths={p for pattern in ['Cargo.toml','Cargo.lock','build.rs','.cargo/config.toml','crates/*/Cargo.toml','crates/*/build.rs','crates/*/src/**/*.rs','crates/*/tests/**/*.rs','crates/*/tests/fixtures/**/*','tools/*contour_support_probe.py'] for p in root.glob(pattern) if p.is_file()}
    return {p.relative_to(root).as_posix():digest(p) for p in sorted(paths)}
def load(path):
    path=Path(path)
    if not path.is_file() or path.stat().st_size>8*1024*1024:
        raise ValueError('missing or oversized JSON: '+str(path))
    return json.loads(path.read_text(encoding='utf-8-sig'))
def bounded_run(run,root):
    run=Path(run).resolve()
    if run.parent!=(root/'compat-runs').resolve() or not run.name.replace('-','').replace('_','').isalnum():
        raise ValueError('run must be a named direct child of compat-runs')
    return run
def freeze(run, root=ROOT):
    root=Path(root).resolve();run=bounded_run(run,root)
    if run.exists() or freeze_path(run).exists():raise ValueError('freeze requires fresh run')
    try:
        revision=subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True,stderr=subprocess.DEVNULL).strip()
    except subprocess.CalledProcessError:
        if root==ROOT:raise
        revision='unversioned-unit-fixture'
    state={'schema':'contour-support-freeze-v1','run_id':str(uuid.uuid4()),'created_utc':datetime.now(timezone.utc).isoformat(),'root':str(root),'revision':revision,'inputs':inputs(root),'case_ids':sorted(CASE_IDS),'invocations':{}}
    for role,package,test in [('producer','bim-drawing-ifc','contour_evaluation::support_probe::report::emit_support_probe'),('consumer','bim-drawing','engine::contour_visibility_probe::run_generated_packets')]:
        receipt=run.with_name(run.name+'.'+role+'.json')
        if receipt.exists():raise ValueError('receipt path already exists')
        state['invocations'][role]={'cwd':str(root),'argv':['cargo','test','--locked','-p',package,'--lib',test,'--','--ignored','--exact','--test-threads=1'],'receipt':str(receipt)}
    with freeze_path(run).open('x',encoding='utf-8') as f:json.dump(state,f,indent=2)
    return state
def check(run, root=ROOT):
    root=Path(root).resolve();run=bounded_run(run,root);state=load(freeze_path(run))
    if state['schema']!='contour-support-freeze-v1' or state.get('case_ids')!=sorted(CASE_IDS) or Path(state['root'])!=root or state['inputs']!=inputs(root):raise ValueError('source freeze changed')
    manifest=load(run/'manifest.json')
    if manifest.get('schema')!='contour-support-manifest-v1' or manifest['run_id']!=state['run_id'] or manifest['freeze_digest']!=digest(freeze_path(run)):raise ValueError('manifest/freeze mismatch')
    files=manifest['files']
    if not isinstance(files,list) or not 1<=len(files)<=24:raise ValueError('case limit')
    names=set();ids=set()
    for entry in files:
        name=entry['name']
        if Path(name).name!=name or not name.endswith('.json') or not name[:-5].replace('-','').replace('_','').isalnum() or name in names:raise ValueError('unsafe/duplicate packet name')
        names.add(name);path=run/name
        if digest(path)!=entry['sha256']:raise ValueError('packet hash changed')
        packet=load(path)
        if packet['schema']!='contour-support-probe-v1' or packet['run_id']!=state['run_id'] or packet['freeze_digest']!=manifest['freeze_digest'] or packet['id'] in ids:raise ValueError('packet identity/version mismatch')
        ids.add(packet['id'])
    if {p.name for p in run.glob('*.json')}!=names|{'manifest.json'}:raise ValueError('unexpected packet payload')
    if ids!=set(state['case_ids']) or len(ids)!=len(state['case_ids']):raise ValueError('frozen case roster changed')
    return state,manifest,ids

def ranges_cover(ranges, tolerance=1e-12):
    end=0.
    for lo,hi in sorted(ranges):
        if not (math.isfinite(lo) and math.isfinite(hi) and 0<=lo<hi<=1) or lo>end+tolerance:return False
        end=max(end,hi)
    return end>=1-tolerance

def nominal_coverage(packet):
    recovery=packet['recovery']
    for edge in range(len(packet['edges'])):
        spans=[s['interval'] for s in recovery['spans'] if s['edge']==edge]
        if not ranges_cover(spans):raise ValueError('missing nominal contour interval')
    expected=packet['expected'].get('nominal_rings')
    if expected is None:return
    def edges(rings):
        return [(ring[i],ring[(i+1)%len(ring)]) for ring in rings for i in range(len(ring))]
    wanted=edges(expected);actual=edges(packet['rings'])
    def covered(a,b,others):
        dx,dy=b[0]-a[0],b[1]-a[1];length=math.hypot(dx,dy)
        if length==0:return False
        intervals=[]
        for c,d in others:
            if all(abs((q[0]-a[0])*dy-(q[1]-a[1])*dx)/length<=1e-4 for q in [c,d]):
                ts=sorted(((q[0]-a[0])*dx+(q[1]-a[1])*dy)/(length*length) for q in [c,d])
                lo,hi=max(0.,ts[0]),min(1.,ts[1])
                if hi>lo:intervals.append([lo,hi])
        return ranges_cover(intervals, 1e-4/length)
    if not all(covered(a,b,actual) for a,b in wanted) or not all(covered(a,b,wanted) for a,b in actual):
        raise ValueError('independent nominal ring coverage failed')
def accept(run, producer_receipt, consumer_receipt, root=ROOT):
    run=Path(run).resolve();state,manifest,ids=check(run,root);requests=set()
    for role,path in [('producer',producer_receipt),('consumer',consumer_receipt)]:
        if Path(path).resolve()!=Path(state['invocations'][role]['receipt']).resolve():raise ValueError('wrong receipt destination')
        receipt=load(path)
        if receipt.get('admitted') is not True or receipt.get('drain_confirmed') is not True or receipt.get('exit_code')!=0:raise ValueError('payload not successfully drained')
        request=receipt.get('request_id')
        if not request or request in requests or datetime.fromisoformat(receipt['finished_utc'])<datetime.fromisoformat(state['created_utc']):raise ValueError('stale/duplicate receipt')
        requests.add(request)
    results=load(run/'consumer'/'result.json')
    if results.get('schema')!='contour-support-visibility-v1' or results['run_id']!=state['run_id'] or results['freeze_digest']!=manifest['freeze_digest']:raise ValueError('result freeze mismatch')
    rows=results['cases']
    if len(rows)!=len(ids) or {r['id'] for r in rows}!=ids:raise ValueError('missing/duplicate results')
    packets={p['id']:p for p in (load(run/e['name']) for e in manifest['files'])}
    hashes={load(run/e['name'])['id']:e['sha256'] for e in manifest['files']}
    for row in rows:
        p=packets[row['id']];expected=p['expected'];recovery=p['recovery']
        raw=row.get('input_packet_utf8')
        if row.get('run_id')!=state['run_id'] or not isinstance(raw,str) or hashlib.sha256(raw.encode('utf-8')).hexdigest()!=hashes[row['id']]:raise ValueError('consumed packet bytes/run mismatch')
        if p['helper_status']!=expected['helper_status']:raise ValueError('unexpected helper status: '+row['id'])
        if not recovery.get('supports') or recovery['failure'] is not None:
            if recovery.get('certificate_valid') is not None or recovery.get('uv_error') is not None:raise ValueError('uncomputed recovery reported measurements')
        if recovery['failure']!=expected['failure']:raise ValueError('unexpected recovery failure class')
        if expected['recovery']=='Complete':
            if recovery['failure'] is not None or recovery['certificate_valid'] is not True or recovery['unresolved'] or not recovery['spans'] or recovery['oracle_depth_error'] is None or recovery['oracle_depth_error']>1e-5:raise ValueError('required recovery failed: '+row['id'])
            nominal_coverage(p)
        elif expected['recovery']=='Unresolved':
            if not recovery['unresolved'] or recovery['spans']:raise ValueError('expected unresolved case changed')
            if sorted({u['reason'] for u in recovery['unresolved']})!=expected['unresolved_reasons']:raise ValueError('unexpected uncertainty class')
        elif expected['recovery']=='NoContour':
            if p['helper_status']!='Empty' or recovery['spans'] or p['candidates']:raise ValueError('expected NoContour case changed')
        else:raise ValueError('unknown recovery expectation')
        expected_status='RasterLimit' if expected.get('subpixel') else 'Evaluated'
        if p['input_kind']=='DirectLiftingControl' or expected['recovery']=='NoContour':expected_status='NotAttempted'
        if row['status']!=expected_status:raise ValueError('required visibility was skipped: '+row['id'])
        if row.get('tokens_preserved') is not True:raise ValueError('support tokens lost')
        if row['status'] in ['Evaluated','RasterLimit'] and row['matches_expected'] is not True:raise ValueError('qualified visibility expectation failed: '+row['id'])
        if row['status'] not in ['Evaluated','RasterLimit','NotAttempted']:raise ValueError('unknown result status')
    return {'status':'accepted-experiment-evidence','run_id':state['run_id'],'cases':len(rows),'requests':sorted(requests)}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('action',choices=['freeze','check','accept']);parser.add_argument('run',type=Path)
    parser.add_argument('--producer-receipt',type=Path);parser.add_argument('--consumer-receipt',type=Path)
    args=parser.parse_args()
    if args.action=='freeze':out=freeze(args.run)
    elif args.action=='check':
        state,_,ids=check(args.run);out={'status':'freeze-and-packets-valid','run_id':state['run_id'],'cases':len(ids)}
    else:
        if not args.producer_receipt or not args.consumer_receipt:parser.error('accept requires both receipts')
        out=accept(args.run,args.producer_receipt,args.consumer_receipt)
    print(json.dumps(out,indent=2))
if __name__=='__main__':main()
