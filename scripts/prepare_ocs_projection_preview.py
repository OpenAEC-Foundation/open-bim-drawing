"""Install the opt-in evaluation adapter in the task-owned pinned OCS checkout."""
import argparse
from pathlib import Path
import subprocess
import re
import tomllib
import hashlib
import json

PIN = "f50150bf4bda58d18b9e7376ae480d23ede67721"

def reader_manifest(s, core):
    if 'shared-projection = ' not in s:
        s=s.replace('test-hooks = []','test-hooks = []\nshared-projection = ["dep:bim-drawing", "dep:bim-drawing-ifc"]')
    else:
        s=s.replace('shared-projection = ["dep:bim-drawing"]', 'shared-projection = ["dep:bim-drawing", "dep:bim-drawing-ifc"]')
    for name in ['bim-drawing','bim-drawing-ifc']:
        dependency=f'{name} = {{ path = "{(core/"crates"/name).as_posix()}", optional = true }}'
        if name+' = ' not in s:
            s=s.replace('[dependencies]','[dependencies]\n'+dependency,1)
        else:
            s=re.sub(r'^'+re.escape(name)+r' = .*$',lambda _:dependency,s,flags=re.M)
    return s

def source_load_site(s, label):
    old=f'ifc_plan::load_model_for_source(&bytes, {label})'
    new=f'ifc_plan::load_model_for_source(&bytes, ifc_plan::source_basename({label}))'
    return s.replace('ifc_plan::load_model(&bytes)',new).replace(old,new)

def reader_module(s):
    s=s.replace('pub fn source_basename(path: &str) -> &str { path }','pub fn source_basename(path: &str) -> &str { std::path::Path::new(path).file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path) }')
    if 'mod prepared_loader;' in s:
        if 'pub fn source_basename(' not in s:
            s += '\npub fn source_basename(path: &str) -> &str { std::path::Path::new(path).file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path) }\n'
        return s
    s=s.replace('    meshes: Vec<Mesh>,','    #[cfg(not(feature = "shared-projection"))]\n    meshes: Vec<Mesh>,\n    #[cfg(feature = "shared-projection")]\n    prepared: bim_drawing_ifc::PreparedIfc,\n    #[cfg(feature = "shared-projection")]\n    pub preparation_warnings: Vec<String>,',1)
    for target in ['use ifc_lite_core::','use ifc_lite_geometry::','use ifc_lite_processing::','use sha2::','fn global_id(','fn read_project_and_storeys(','pub fn load_model(']:
        s=s.replace(target,'#[cfg(not(feature = "shared-projection"))]\n'+target,1)
    # Keep the original synthetic mesh constructor only on its legacy route.
    s=s.replace('    #[test]\n    fn coincident_geometry_retains_both_ifc_sources()', '    #[cfg(not(feature = "shared-projection"))]\n    #[test]\n    fn coincident_geometry_retains_both_ifc_sources()')
    s += '''
#[cfg(feature = "shared-projection")]
mod prepared_loader;
#[cfg(feature = "shared-projection")]
pub fn load_model(bytes: &[u8]) -> Result<PlanModel, String> {
    load_model_for_source(bytes, "ocs-preview-input")
}
pub fn source_basename(path: &str) -> &str {
    std::path::Path::new(path).file_name().and_then(std::ffi::OsStr::to_str).unwrap_or(path)
}
pub fn load_model_for_source(bytes: &[u8], source: &str) -> Result<PlanModel, String> {
    #[cfg(feature = "shared-projection")]
    { prepared_loader::load(bytes, source) }
    #[cfg(not(feature = "shared-projection"))]
    { let _ = source; load_model(bytes) }
}
'''
    return s

def preview_lockfile(text):
    """Apply the two-local-package delta produced by Cargo on the pinned graph."""
    packages=tomllib.loads(text)["package"]
    reader={"name":"bim-drawing-ifc","version":"0.1.0","dependencies":["bim-drawing","ifc-lite-core","ifc-lite-geometry","ifc-lite-processing","sha2 0.11.1"]}
    existing_reader=[p for p in packages if p["name"]=="bim-drawing-ifc"]
    io=next((p for p in packages if p["name"]=="ocs_io"),{})
    if not existing_reader and "bim-drawing-ifc" in io.get("dependencies",[]):
        raise ValueError("Missing reader lock package")
    if existing_reader and (existing_reader!=[reader] or "bim-drawing-ifc" not in io.get("dependencies",[])):
        raise ValueError("Incomplete or conflicting reader lock graph")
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
    if not existing_reader:
        entry='\n[[package]]\nname = "bim-drawing-ifc"\nversion = "0.1.0"\ndependencies = [\n'+''.join(f' "{d}",\n' for d in reader['dependencies'])+']\n'
        following=next(m for m in re.finditer(r'\n\[\[package\]\]\nname = "([^"]+)"\n',text) if m.group(1)>"bim-drawing-ifc")
        text=text[:following.start()]+entry+text[following.start():]
        match=re.search(r'\n\[\[package\]\]\nname = "ocs_io"\n.*?(?=\n\[\[package\]\]|\Z)',text,re.S)
        block=match.group().replace(' "bim-drawing",\n',' "bim-drawing",\n "bim-drawing-ifc",\n',1)
        text=text[:match.start()]+block+text[match.end():]
    return text

def validate_pinned_lock(text):
    graph=tomllib.loads(text)
    graph['package']=[p for p in graph['package'] if p['name'] not in ['bim-drawing','bim-drawing-ifc']]
    for p in graph['package']:
        if p['name']=='ocs_io': p['dependencies']=[d for d in p['dependencies'] if d not in ['bim-drawing','bim-drawing-ifc']]
    digest=hashlib.sha256(json.dumps(graph,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    if digest!='b32be5392dee48a1cb03b45b30dd2635496dc4942c5f9cde4b5414e71d259996':
        raise ValueError("OCS dependencies differ from the inspected pinned lock graph")

def warning_ui_state(s):
    if 'pub warning: Option<String>' in s: return s
    s=s.replace('    pub error: Option<String>,','    pub error: Option<String>,\n    pub warning: Option<String>,',1)
    s=s.replace('            error: None,','            error: None,\n            warning: None,',1)
    s=s.replace('    depth: String,\n}', '    depth: String,\n    warning: Option<String>,\n}',1)
    s=s.replace('        dialog.depth = previous.depth.clone();','        dialog.depth = previous.depth.clone();\n        dialog.warning = previous.warning.clone();',1)
    s=s.replace('            depth: self.depth.clone(),','            depth: self.depth.clone(),\n            warning: self.warning.clone(),',1)
    s=s.replace('        self.choices = model','        self.warning = None;\n        self.choices = model',1)
    return s

def warning_locale(s, message):
    if '    .geometry-warning = ' in s: return s
    assert 'ifc2plan =\n' in s
    return s.replace('ifc2plan =\n','ifc2plan =\n    .geometry-warning = '+message+'\n',1)

def warning_command(s):
    if 'has_preparation_warnings' in s: return s
    return s.replace('state.set_model(model);','''#[cfg(feature = "shared-projection")]
                        let has_preparation_warnings = !model.preparation_warnings.is_empty();
                        state.set_model(model);
                        #[cfg(feature = "shared-projection")]
                        { state.warning = has_preparation_warnings.then(|| crate::tr!("ifc2plan", "geometry-warning")); }''',1)

def warning_ui(s):
    s=warning_ui_state(s)
    if '// IFC warning status area' in s: return s
    s=s.replace('{button, column, row,','{button, column, container, row, scrollable,',1)
    start=s.index('    if state.pending {',s.index('pub fn view('))
    end=s.index('    let ready =',start)
    s=s[:start]+'''    // IFC warning status area: reserve room during loading; keep the footer reachable.
    let status: Option<Element<'_, Message>> = if state.pending {
        Some(text(if state.model.is_some() { crate::tr!("ifc2plan", "generating") } else { crate::tr!("ifc2plan", "reading") }).size(12).into())
    } else if let Some(error) = &state.error {
        Some(text(error).size(12).style(|theme: &iced::Theme| text::Style { color: Some(theme.palette().danger.base.color) }).into())
    } else {
        state.warning.as_ref().map(|warning| text(warning).size(12).color(iced::Color::from_rgb(0.90,0.64,0.18)).into())
    };
    if let Some(status) = status {
        controls = controls.push(container(scrollable(status)).width(Fill).height(50));
    }
'''+s[end:]
    s+='\n#[cfg(all(test, not(target_arch = "wasm32")))]\nmod ifc_warning_ui_tests;\n'
    return s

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
    validate_pinned_lock((repo/'Cargo.lock').read_text(encoding='utf-8'))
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
    def root_manifest(s):
        if 'shared-projection = ' in s:return s
        return s.replace('[features]','[features]\nshared-projection = ["ocs_io/shared-projection"]',1)
    update('crates/ocs_io/src/ifc_plan/mod.rs',lambda s: reader_module(module(s)))
    update('crates/ocs_io/Cargo.toml',lambda s: reader_manifest(s,core))
    update('src/app/commands/ifc_plan.rs',lambda s: source_load_site(s,'&path'))
    update('src/app/commands/ifc_plan.rs',lambda s: s.replace('Ok(model) => state.set_model(model),', '''Ok(model) => {
                        #[cfg(feature = "shared-projection")]
                        for warning in &model.preparation_warnings {
                            self.command_line.push_output(&format!("IFC preparation: {warning}"));
                        }
                        state.set_model(model);
                    },'''))
    update('crates/ocs_io/src/io/xref/ifc_slice.rs',lambda s: source_load_site(s,'&path.to_string_lossy()'))
    update('src/app/commands/ifc_plan.rs',warning_command)
    update('crates/ocs_ui/src/ui/window/ifc_plan.rs',warning_ui)
    for language,message in {
        'en-US':'Geometry warning. You can still create a plan. Check the geometry; details are in the command history.',
        'nl-NL':'Geometriewaarschuwing. Je kunt een plattegrond maken. Controleer de geometrie; details staan in de commandogeschiedenis.',
    }.items():
        update(f'locales/{language}/opencadstudio.ftl',lambda s,message=message: warning_locale(s,message))
    ui_test=repo/'crates/ocs_ui/src/ui/window/ifc_plan/ifc_warning_ui_tests.rs'
    ui_test.parent.mkdir(exist_ok=True)
    ui_bytes=(core/'integrations/ocs/ifc_warning_ui_tests.rs').read_bytes()
    if not ui_test.exists() or ui_test.read_bytes()!=ui_bytes: ui_test.write_bytes(ui_bytes)
    update('Cargo.toml',root_manifest)
    update('Cargo.lock',preview_lockfile)
    for name in ['shared_projection.rs','prepared_loader.rs']:
        destination=repo/'crates/ocs_io/src/ifc_plan'/name
        adapter=(core/'integrations/ocs'/name).read_bytes()
        if not destination.exists() or destination.read_bytes()!=adapter:
            destination.write_bytes(adapter)
    baseline=repo/'tests/fixtures/ifc-xref/shared-before-loader.json'
    captured=(core/'docs/verification/ifc-preparation/ocs-before-loader.json').read_bytes()
    if not baseline.exists() or baseline.read_bytes()!=captured:
        baseline.write_bytes(captured)
    print('Installed reviewed two-package lock delta; checks/builds can use --locked.')
    print(f'Prepared opt-in OCS projection preview at {repo}')

if __name__=='__main__':main()
