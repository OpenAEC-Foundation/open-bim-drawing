"""Freeze/qualify the bounded direct-edge experiment; never starts a build."""
import argparse
from datetime import datetime, timezone
import hashlib
import math
import json
from pathlib import Path
import subprocess
import uuid
import verify_contour_support_probe as base

ROOT=base.ROOT
ARCHIVE=Path('docs/verification/contour-support/evidence')
TEST='engine::contour_visibility_probe::silhouette_probe::comparison::execution::emit_comparison'
def expectations():
    no_oracle={'ifc-placed-walls-40','ifc-placed-walls-41','ifc-millimetre-walls-40','ifc-wall-with-opening-41'}
    edges={i:4 for i in base.CASE_IDS if i not in no_oracle}
    edges.update({'ring-hole':8,'real-1mm-gap':8,'roof-interior-ridge':5,'repeated-placements':8,'ramp-clipped':3,'edge-on-control':1,'near-edge-on-control':1})
    depth={'ramp','mm-rebased','ramp-clipped','edge-on-control','crossing','occluder','self-occluder','subpixel-occluder','stacked-surfaces'}
    no_helper={'box-clipped-no-caps','edge-on-control','near-edge-on-control'}
    return {i:{'oracle_edges':edges.get(i),'depth_required':i in depth,'source_objects':[0,1] if i=='equal-id-two-sources' else None,'helper_visibility':i not in no_helper,'refused':i=='tied-surfaces'} for i in sorted(base.CASE_IDS)}
def finite(value):return isinstance(value,(int,float)) and not isinstance(value,bool) and math.isfinite(value)
def metric(value):
    if not isinstance(value,dict) or not isinstance(value.get('matches'),bool) or not finite(value.get('coverage')) or not 0<=value['coverage']<=1+1e-10:raise ValueError('required measurement absent/nonfinite')
def snapshot(root):
    result=base.inputs(root)
    for path in list((root/ARCHIVE).rglob('*.json'))+list((root/'tools').glob('*silhouette_probe.py')):
        result[path.relative_to(root).as_posix()]=base.digest(path)
    return result
def freeze(run,root=ROOT):
    root=Path(root).resolve();run=base.bounded_run(run,root)
    if run.exists() or base.freeze_path(run).exists() or run.with_suffix('.receipt.json').exists():raise ValueError('fresh paths required')
    revision=subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True,stderr=subprocess.DEVNULL).strip() if root==ROOT else 'unit-fixture'
    state={'schema':'direct-silhouette-freeze-v1','run_id':str(uuid.uuid4()),'root':str(root),'created_utc':datetime.now(timezone.utc).isoformat(),'revision':revision,'inputs':snapshot(root),'case_ids':sorted(base.CASE_IDS),'expectations':expectations(),'invocation':{'cwd':str(root),'argv':['cargo','test','--locked','-p','bim-drawing','--lib',TEST,'--','--ignored','--exact','--test-threads=1'],'receipt':str(run.with_suffix('.receipt.json'))}}
    with base.freeze_path(run).open('x',encoding='utf-8',newline='\n') as f:json.dump(state,f,indent=2)
    return state
def accept(run,receipt,root=ROOT):
    root=Path(root).resolve();run=base.bounded_run(run,root);state=base.load(base.freeze_path(run))
    if state['schema']!='direct-silhouette-freeze-v1' or Path(state['root'])!=root or state['inputs']!=snapshot(root) or state['case_ids']!=sorted(base.CASE_IDS) or state.get('expectations')!=expectations():raise ValueError('stale source/archive/roster/expectations')
    if Path(receipt).resolve()!=Path(state['invocation']['receipt']):raise ValueError('wrong receipt path')
    receipt=base.load(receipt)
    if receipt.get('admitted') is not True or receipt.get('drain_confirmed') is not True or receipt.get('exit_code')!=0 or not receipt.get('request_id') or datetime.fromisoformat(receipt['finished_utc'])<datetime.fromisoformat(state['created_utc']):raise ValueError('not successfully admitted/drained for this run')
    archive=root/ARCHIVE;manifest=base.load(archive/'manifest.json')
    if base.digest(archive/'freeze.json')!=manifest['freeze_digest']:raise ValueError('reference freeze hash changed')
    entries={e['name'][:-5]:e for e in manifest['files']}
    if set(entries)!=set(state['case_ids']):raise ValueError('reference roster mismatch')
    for id,entry in entries.items():
        if entry['name']!=id+'.json' or base.digest(archive/entry['name'])!=entry['sha256']:raise ValueError('reference packet hash mismatch')
    result=base.load(run/'result.json');rows=result['cases']
    if result['schema']!='direct-silhouette-result-v1' or result['run_id']!=state['run_id'] or len(rows)!=len(state['case_ids']) or {r['id'] for r in rows}!=set(state['case_ids']):raise ValueError('missing/stale comparison cases')
    for row in rows:
        id=row['id'];raw=row.get('input_packet_utf8')
        if row.get('run_id')!=state['run_id'] or not isinstance(raw,str) or hashlib.sha256(raw.encode('utf-8')).hexdigest()!=entries[id]['sha256']:raise ValueError('consumed packet mismatch')
        expected=state['expectations'][id]
        fields=['baseline_measure','baseline_raw_measure','helper_raw_measure','helper_outline_measure']
        if expected['helper_visibility']:fields.append('helper_measure')
        elif row['helper_measure'] is not None:raise ValueError('uncomputed helper visibility reported')
        if expected['oracle_edges'] is not None:
            if not isinstance(row['oracle'],list) or len(row['oracle'])!=expected['oracle_edges']:raise ValueError('required analytic oracle erased')
            for line in row['oracle']:
                if not isinstance(line,list) or len(line)!=2 or any(not isinstance(p,list) or len(p)!=2 or not all(finite(n) for n in p) for p in line):raise ValueError('invalid analytic oracle')
            for field in fields:metric(row.get(field))
        elif row['oracle'] is not None or any(row.get(field) is not None for field in fields+['direct_measure','direct_raw_measure']):raise ValueError('unknown oracle invented')
        if id=='tied-surfaces':
            if row['direct_status']!='Unsupported' or row['direct_error'] not in ['Unsupported: more than two incident faces','Unsupported: inconsistent winding'] or row['direct_measure'] is not None or row['support_certificate'] is not None:raise ValueError('expected topology refusal changed')
            continue
        if row['direct_status']!='Computed' or row['tokens_preserved'] is not True:raise ValueError('direct route skipped or lost support tokens')
        if row['direct_candidates']:
            if row['support_certificate'] is not True:raise ValueError('source support invalid')
        elif id not in ['box-whole-band','box-clipped-no-caps'] or row['support_certificate'] is not None or not row.get('cut_lines'):raise ValueError('unqualified empty candidates')
        if expected['oracle_edges'] is not None:
            metric(row.get('direct_measure'));metric(row.get('direct_raw_measure'))
            if row['direct_measure']['matches'] is not True:raise ValueError('independent line expectation failed: '+id)
        if row['oracle'] is None and row['direct_measure'] is not None:raise ValueError('uncomputed oracle reported as measured')
        error=row.get('direct_visible_depth_surplus_m')
        if expected['depth_required']:
            if not finite(error) or error<0:raise ValueError('required depth measurement erased/nonfinite')
        elif error is not None:raise ValueError('unmeasured depth oracle invented')
        status='NotMeasured' if error is None else 'KnownRasterLeak' if error>(row.get('depth_bias_m') or 0.)+1e-5 else 'WithinRecordedBias'
        if row.get('visibility_depth_status')!=status:raise ValueError('depth limitation hidden or fabricated')
        if expected['source_objects'] is not None:
            proof=row.get('source_visibility')
            if not isinstance(proof,dict) or proof.get('matches') is not True or len(proof.get('objects',[]))!=2 or {o['object'] for o in proof['objects']}!={0,1}:raise ValueError('independent source coverage lost')
            for obj in proof['objects']:
                metric(obj['measure'])
                if obj['source']!=obj['object'] or obj['measure']['matches'] is not True:raise ValueError('coincident source relabelled/lost')
    return {'status':'accepted-direct-silhouette-experiment','run_id':state['run_id'],'cases':len(rows),'request_id':receipt['request_id']}
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('action',choices=['freeze','accept']);p.add_argument('run',type=Path);p.add_argument('--receipt',type=Path);a=p.parse_args()
    if a.action=='accept' and a.receipt is None:p.error('--receipt required')
    print(json.dumps(freeze(a.run) if a.action=='freeze' else accept(a.run,a.receipt),indent=2))
if __name__=='__main__':main()
