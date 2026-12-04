"""Freeze reference-export inputs. This tool never launches a build."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import subprocess
import sys

PROFILE = {"edge_snap_metres": 0.0001, "min_segment_metres": 0.0001,
           "cut_min_segment_metres": 0.0,
           "crease_degrees": 20, "long_side_pixels": 2048,
           "min_pixel_metres": 0.0001, "absolute_bias_metres": 0.02,
           "pixel_bias": 4, "edge_samples_per_pixel": 1.5}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], stderr=subprocess.PIPE)

def check_changes(repo, base, allowed):
    changed = set(git(repo, "diff", "--name-only", base, "--").decode().splitlines())
    untracked = git(repo, "ls-files", "--others", "--exclude-standard").decode().splitlines()
    changed.update(p for p in untracked if p.endswith(".rs"))
    if changed - set(allowed):
        raise ValueError("Unreviewed source changes: " + ", ".join(sorted(changed - set(allowed))))

def prepare(repo, base, kernels, helpers, declaration, fixtures, output, consumer):
    repo, fixtures, output = Path(repo).resolve(), Path(fixtures).resolve(), Path(output).resolve()
    base = git(repo, "rev-parse", base + "^{commit}").decode().strip()
    check_changes(repo, base, kernels + helpers)
    files, originals = {}, {}
    for i, name in enumerate(kernels):
        original = git(repo, "show", base + ":" + name)
        current = (repo / name).read_bytes()
        addition = declaration.encode() if i == 0 else b""
        if addition:
            if current.count(addition) != 1 or current.replace(addition, b"", 1) != original:
                raise ValueError("Original kernel changed: " + name)
        elif current != original:
            raise ValueError("Original kernel changed: " + name)
        originals[name] = sha(original)
        files[name] = sha(current)
    for name in helpers:
        files[name] = sha((repo / name).read_bytes())
    data = json.loads(fixtures.read_bytes())
    if data.get("schema") != 1 or not isinstance(data.get("cases"), list):
        raise ValueError("Invalid fixture schema")
    ids = [c["id"] for c in data["cases"]]
    if len(set(ids)) != len(ids) or any(not x for x in ids):
        raise ValueError("Invalid case IDs")
    return {"schema": 1, "consumer": consumer, "base_sha": base,
            "checkout_head": git(repo, "rev-parse", "HEAD").decode().strip(),
            "repo": str(repo), "files": files, "originals": originals,
            "kernels": kernels, "helpers": helpers, "declaration": declaration,
            "fixtures": str(fixtures), "fixture_sha256": sha(fixtures.read_bytes()),
            "case_ids": ids, "output": str(output), "profile": PROFILE,
            "verifier": str(Path(__file__).resolve()), "verifier_sha256": sha(Path(__file__).read_bytes())}

def verify(data):
    if data.get("schema") != 1:
        raise ValueError("Unsupported manifest schema")
    actual = prepare(data["repo"], data["base_sha"], data["kernels"], data["helpers"],
                     data["declaration"], data["fixtures"], data["output"], data["consumer"])
    if actual != data:
        raise ValueError("Frozen export input changed")

def canonical_sha(value):
    return sha(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())

def verify_reference(reference, fixtures, fixture_bytes, evidence, reference_bytes=None):
    consumer = reference.get("consumer")
    if reference.get("schema") != 1 or consumer not in evidence:
        raise ValueError("Invalid reference identity/schema")
    expected = evidence[consumer]
    for key in ("base_sha", "originals", "files"):
        if reference.get(key) != expected[key]:
            raise ValueError("Reference source mismatch: " + key)
    if reference.get("fixture_sha256") != sha(fixture_bytes):
        raise ValueError("Changed fixture bytes")
    if reference.get("profile") != PROFILE or reference.get("source_attribution") != (consumer == "ocs"):
        raise ValueError("Incorrect numerical profile or attribution capability")
    if fixtures.get("schema") != 1:
        raise ValueError("Invalid fixture schema")
    cases = reference.get("cases", [])
    if [c["id"] for c in cases] != [c["id"] for c in fixtures["cases"]]:
        raise ValueError("Missing, duplicate or reordered export cases")
    for case in cases:
        for role in ("cut", "projected"):
            if not isinstance(case.get(role), list):
                raise ValueError("Missing role array")
            for line in case[role]:
                ends = line.get("ends_metres")
                if not isinstance(ends, list) or len(ends) != 2 or any(not isinstance(p, list) or len(p) != 2 or any(not isinstance(v, (int, float)) or not math.isfinite(v) for v in p) for p in ends):
                    raise ValueError("Invalid exported coordinates")
                sources = line.get("sources")
                if consumer == "ocs":
                    if not isinstance(sources, list) or not sources or sources != sorted(set(sources)):
                        raise ValueError("Invalid exported source set")
                elif sources is not None:
                    raise ValueError("Suite reference must not invent source attribution")
    if reference_bytes is None or json.loads(reference_bytes) != reference:
        raise ValueError("Original export bytes required for integrity verification")
    if sha(reference_bytes) != expected.get("output_sha256"):
        raise ValueError("Export output changed after its recorded run")

def verify_run_record(reference, expected, root):
    record_bytes = (root / expected["run_record"]).read_bytes()
    if sha(record_bytes) != expected["run_record_sha256"]:
        raise ValueError("Changed independent export run record")
    record = json.loads(record_bytes)
    receipt = json.loads((root / record["receipt"]).read_bytes())
    manifest = json.loads((root / record["manifest"]).read_bytes())
    if (record.get("schema") != 1 or record.get("consumer") != reference["consumer"]
            or record.get("base_sha") != reference["base_sha"]
            or record.get("output_sha256") != expected["output_sha256"]
            or record.get("case_count") != len(reference["cases"])):
        raise ValueError("Run record does not identify this export")
    if (receipt.get("admitted") is not True or receipt.get("drain_confirmed") is not True
            or receipt.get("exit_code") != 0 or receipt.get("request_id") != record["request_id"]
            or canonical_sha(receipt) != record["receipt_canonical_sha256"]):
        raise ValueError("Export lacks a successful drained runner receipt")
    if canonical_sha(manifest) != record["manifest_canonical_sha256"]:
        raise ValueError("Changed generation manifest")
    for key in ("consumer", "base_sha", "files", "originals", "fixture_sha256", "profile", "verifier_sha256"):
        if reference.get(key) != manifest.get(key):
            raise ValueError("Export differs from its generation manifest: " + key)

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    prepare_cli = sub.add_parser("prepare")
    for name in ("repo", "base", "fixtures", "output", "manifest", "consumer", "declaration_file"):
        prepare_cli.add_argument("--" + name.replace("_", "-"), required=True)
    prepare_cli.add_argument("--kernel", action="append", required=True)
    prepare_cli.add_argument("--helper", action="append", required=True)
    verify_cli = sub.add_parser("verify")
    verify_cli.add_argument("--manifest", required=True)
    reference_cli = sub.add_parser("check-reference")
    for name in ("reference", "fixtures", "evidence"):
        reference_cli.add_argument("--" + name, required=True)
    args = parser.parse_args()
    if args.command == "prepare":
        data = prepare(args.repo, args.base, args.kernel, args.helper,
                       Path(args.declaration_file).read_bytes().decode(), args.fixtures,
                       args.output, args.consumer)
        Path(args.manifest).write_text(json.dumps(data, indent=2) + "\n")
    elif args.command == "verify":
        data = json.loads(Path(args.manifest).read_text())
        verify(data)
    else:
        reference_path = Path(args.reference)
        reference_bytes = reference_path.read_bytes()
        data = json.loads(reference_bytes)
        evidence_path = Path(args.evidence).resolve()
        evidence = json.loads(evidence_path.read_bytes())
        fixture_bytes = Path(args.fixtures).read_bytes()
        verify_reference(data, json.loads(fixture_bytes), fixture_bytes, evidence, reference_bytes)
        verify_run_record(data, evidence[data["consumer"]], evidence_path.parents[2])
        if reference_path.stem != data["consumer"] + "-" + data["base_sha"][:8]:
            raise ValueError("Reference filename does not match consumer/base")
        adapter = evidence_path.parents[2] / evidence[data["consumer"]]["adapter"]
        helper = evidence[data["consumer"]]["helper_path"]
        if data["files"].get(helper) != sha(adapter.read_bytes()):
            raise ValueError("Recorded exporter helper changed")
        print("Verified reference: " + data["consumer"])
        return
    print("Verified frozen inputs: " + data["consumer"] + " (" + str(len(data["case_ids"])) + " cases)")

if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        print("Reference verification failed: " + str(error), file=sys.stderr)
        sys.exit(1)
