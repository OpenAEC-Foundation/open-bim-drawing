"""Install the opt-in evaluation adapter in the task-owned pinned OCS checkout."""
import argparse
from pathlib import Path
import subprocess
import re
import tomllib

PIN = "f50150bf4bda58d18b9e7376ae480d23ede67721"

def preview_lockfile(text):
    """Add only the dependency-free local package and the ocs_io dependency."""
    packages=tomllib.loads(text)["package"]
    existing=[p for p in packages if p["name"]=="bim-drawing"]
    if existing and existing!=[{"name":"bim-drawing","version":"0.1.0"}]:
        raise ValueError("Conflicting bim-drawing lock entry")
    if not existing:
        following=next((m for m in re.finditer(r'\n\[\[package\]\]\nname = "([^"]+)"\n',text) if m.group(1)>"bim-drawing"),None)
        if following is None: raise ValueError("Unrecognized pinned OCS lock layout")
        entry='\n[[package]]\nname = "bim-drawing"\nversion = "0.1.0"\n'
        text=text[:following.start()]+entry+text[following.start():]
    match=re.search(r'\n\[\[package\]\]\nname = "ocs_io"\n.*?(?=\n\[\[package\]\]|\Z)',text,re.S)
    if match is None: raise ValueError("Missing ocs_io lock entry")
    block=match.group()
    if ' "bim-drawing",\n' not in block:
        base64=re.search(r' "base64(?: [^"\n]+)?",\n',block)
        if base64 is None: raise ValueError("Unrecognized ocs_io dependencies")
        anchor=base64.group()
        block=block.replace(anchor,anchor+' "bim-drawing",\n',1)
        text=text[:match.start()]+block+text[match.end():]
    return text

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ocs", required=True, type=Path)
    args = parser.parse_args()
    repo=args.ocs.resolve()
    core=Path(__file__).resolve().parents[1]
    head=subprocess.check_output(["git","-C",str(repo),"rev-parse","HEAD"],text=True).strip()
    if head!=PIN:
        raise SystemExit("This preview patch supports only the inspected pinned OCS revision")
    # Validate the lock transformation before writing any source/manifests.
    preview_lockfile((repo/'Cargo.lock').read_text(encoding='utf-8'))
    def update(name, transform):
        path=repo/name
        old=path.read_text(encoding="utf-8")
        new=transform(old)
        if new!=old:
            path.write_text(new,encoding="utf-8",newline="\n")
    def module(s):
        if 'mod shared_projection;' in s:
            return s
        assert 'use section::{plan_at, SourceSegment};' in s
        s=s.replace('use section::{plan_at, SourceSegment};','use section::SourceSegment;\n#[cfg(not(feature = "shared-projection"))]\nuse section::plan_at;\n#[cfg(feature = "shared-projection")]\nmod shared_projection;')
        old='let geometry = drawing_lines(plan_at(&model.meshes, low, high), model.anchor)?;'
        assert old in s
        return s.replace(old,'#[cfg(not(feature = "shared-projection"))]\n    '+old+'\n    #[cfg(feature = "shared-projection")]\n    let geometry = shared_projection::drawing_lines(model, file, cut_elevation, depth)?;')
    def io_manifest(s):
        if 'bim-drawing = ' in s: return s
        s=s.replace('test-hooks = []','test-hooks = []\nshared-projection = ["dep:bim-drawing"]')
        dependency=f'bim-drawing = {{ path = "{(core/"crates/bim-drawing").as_posix()}", optional = true }}'
        return s.replace('[dependencies]','[dependencies]\n'+dependency,1)
    def root_manifest(s):
        if 'shared-projection = ' in s:return s
        return s.replace('[features]','[features]\nshared-projection = ["ocs_io/shared-projection"]',1)
    update('crates/ocs_io/src/ifc_plan/mod.rs',module)
    update('crates/ocs_io/Cargo.toml',io_manifest)
    update('Cargo.toml',root_manifest)
    update('Cargo.lock',preview_lockfile)
    destination=repo/'crates/ocs_io/src/ifc_plan/shared_projection.rs'
    adapter=(core/'integrations/ocs/shared_projection.rs').read_bytes()
    if not destination.exists() or destination.read_bytes()!=adapter:
        destination.write_bytes(adapter)
    print(f'Prepared opt-in OCS projection preview at {repo}')

if __name__=='__main__':main()
