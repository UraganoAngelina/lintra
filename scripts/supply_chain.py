"""T-MIG-P8-02: supply chain of the desktop executable (licenses, SBOM, locks).

Subcommands, run from any directory:
  sbom        write apps/lintra-desktop/sbom.cdx.json (CycloneDX 1.6) from the
              two locks of the desktop app;
  check       offline gate: the committed SBOM equals the regenerated one (a
              lock change without a new SBOM fails) and every shipped
              component satisfies the license policy;
  advisories  network gate (osv.dev): no known advisory on a locked package
              without a valid exception in supply-chain-exceptions.json.

Inventory. For each official target (Windows MSVC, Linux GNU) Cargo's
resolved graph is walked from lintra-desktop. A crate is *linked* when it is
reached through normal dependencies without passing a proc-macro: its code
ends up in the executable. Everything else reached through build
dependencies or proc-macros is *build-only*. npm packages of package-lock are
runtime (in the bundle) or dev (build tooling). Linked crates and npm runtime
packages are the shipped components (CycloneDX scope "required"); the rest is
inventoried with scope "excluded".

License policy (approved by the author on 2 December 2026) for shipped
components: the SPDX expression must be satisfiable with ALLOWED alone; or with
MPL-2.0, only for an unmodified registry package whose name and version have
a notice block in assets-provenance.json. A missing license fails, except for
first-party packages that live in this repository. Build-only and dev
components are inventoried, not restricted: they are not distributed.

Advisory policy (same approval): every advisory that osv.dev reports for a
locked version, shipped or not, fails the gate unless an exception names the
advisory (or one of its aliases), the ecosystem, the package and the version,
gives a reason and a review date not in the past. An exception that no longer matches an advisory, or has expired,
also fails: exceptions do not outlive their reason. Only public package names
and versions are sent; a network or protocol error fails closed.
"""
import argparse
import base64
import datetime
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[1]
APP = ROOT / "apps" / "lintra-desktop"
SBOM = APP / "sbom.cdx.json"
EXCEPTIONS = APP / "supply-chain-exceptions.json"
PROVENANCE = APP / "assets-provenance.json"
CARGO_LOCK = APP / "src-tauri" / "Cargo.lock"
NPM_LOCK = APP / "package-lock.json"
TARGETS = {"windows": "x86_64-pc-windows-msvc", "linux": "x86_64-unknown-linux-gnu"}
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
ALLOWED = frozenset({
    "MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0",
    "Unlicense", "0BSD", "CC0-1.0", "MIT-0", "BlueOak-1.0.0", "Apache-2.0 WITH LLVM-exception",
})
WEAK_COPYLEFT = "MPL-2.0"
OSV = "https://api.osv.dev/v1/querybatch"
ECOSYSTEM = {"cargo": "crates.io", "npm": "npm"}


class PolicyError(Exception):
    """A supply-chain rule does not hold; the message names the package."""


def lf_sha256(path):
    """Hash of a text file with CRLF folded, so a Windows checkout agrees."""
    return hashlib.sha256(path.read_bytes().replace(b"\r\n", b"\n")).hexdigest()


def normalize_license(text):
    """SPDX expression from a Cargo/npm license field; legacy "A/B" means "A OR B"."""
    if not text:
        return None
    return re.sub(r"\s*/\s*", " OR ", text.strip())


def satisfiable(expression, allowed):
    """True when the SPDX expression can be met using only `allowed` licenses.

    Grammar: or := and ("OR" and)*; and := atom ("AND" atom)*;
    atom := "(" or ")" | id ["WITH" id]. An unparsable expression is an error.
    """
    tokens = re.findall(r"\(|\)|[^\s()]+", expression)
    position = 0

    def peek():
        return tokens[position] if position < len(tokens) else None

    def take():
        nonlocal position
        token = peek()
        if token is None:
            raise PolicyError(f"incomplete license expression {expression!r}")
        position += 1
        return token

    def parse_or():
        result = parse_and()
        while peek() == "OR":
            take()
            result = parse_and() or result
        return result

    def parse_and():
        result = parse_atom()
        while peek() == "AND":
            take()
            result = parse_atom() and result
        return result

    def parse_atom():
        token = take()
        if token == "(":
            result = parse_or()
            if take() != ")":
                raise PolicyError(f"unbalanced license expression {expression!r}")
            return result
        if token in ("OR", "AND", "WITH", ")"):
            raise PolicyError(f"malformed license expression {expression!r}")
        if peek() == "WITH":
            take()
            token = f"{token} WITH {take()}"
        return token in allowed

    result = parse_or()
    if peek() is not None:
        raise PolicyError(f"malformed license expression {expression!r}")
    return result


def cargo_graph(target):
    """Linked and build-only package ids for one target, plus the package table."""
    output = subprocess.run(
        ["cargo", "metadata", "--manifest-path", str(APP / "src-tauri" / "Cargo.toml"), "--locked",
         "--format-version", "1", "--filter-platform", target],
        check=True, capture_output=True).stdout
    metadata = json.loads(output.decode("utf-8"))
    return walk(metadata)


def walk(metadata):
    """Split the resolved graph reachable from the root into linked and build-only ids."""
    nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
    packages = {package["id"]: package for package in metadata["packages"]}

    def macro(identifier):
        return any("proc-macro" in target["kind"] for target in packages[identifier]["targets"])

    def reach(kinds, stop_at_macros):
        seen, stack = set(), [metadata["resolve"]["root"]]
        while stack:
            identifier = stack.pop()
            if identifier in seen or (stop_at_macros and macro(identifier)):
                continue
            seen.add(identifier)
            stack += [dep["pkg"] for dep in nodes[identifier]["deps"]
                      if any(kind["kind"] in kinds for kind in dep["dep_kinds"])]
        return seen

    linked = reach({None}, True)
    return linked, reach({None, "build"}, False) - linked, packages


def cargo_checksums():
    """Registry checksum of each locked crate, by (name, version)."""
    lock = tomllib.loads(CARGO_LOCK.read_text(encoding="utf-8"))
    return {(item["name"], item["version"]): item.get("checksum") for item in lock["package"]}


def purl(ecosystem, name, version):
    """Package URL; an npm scope's "@" is percent-encoded as the spec requires."""
    return f"pkg:{ecosystem}/{name.replace('@', '%40')}@{version}"


def component(ecosystem, name, version, license_text, scope, digest, properties):
    """One CycloneDX library component with deterministic key order."""
    item = {"type": "library", "bom-ref": purl(ecosystem, name, version), "name": name,
            "version": version, "scope": scope, "purl": purl(ecosystem, name, version)}
    expression = normalize_license(license_text)
    if expression:
        item["licenses"] = [{"expression": expression}]
    if digest:
        item["hashes"] = [digest]
    item["properties"] = [{"name": key, "value": value} for key, value in sorted(properties.items())]
    return item


def cargo_components(graphs):
    """Components of every crate reached on at least one target."""
    checksums = cargo_checksums()
    roles = {}
    for name, (linked, build, packages) in graphs.items():
        for identifier in linked | build:
            package = packages[identifier]
            key = (package["name"], package["version"], package["source"])
            entry = roles.setdefault(key, {"package": package, "linked": [], "build-only": []})
            entry["linked" if identifier in linked else "build-only"].append(name)
    items = []
    for (name, version, source), entry in roles.items():
        properties = {"lintra:source": source or "first-party"}
        for role in ("linked", "build-only"):
            if entry[role]:
                properties[f"lintra:{role}"] = ",".join(sorted(entry[role]))
        checksum = checksums.get((name, version)) if source else None
        digest = {"alg": "SHA-256", "content": checksum} if checksum else None
        if source is None:
            # First-party crates must be this repository's own code.
            manifest = Path(entry["package"]["manifest_path"]).resolve()
            if ROOT not in manifest.parents:
                raise PolicyError(f"{name} {version}: path dependency outside the repository")
        scope = "required" if entry["linked"] else "excluded"
        items.append(component("cargo", name, version, entry["package"]["license"], scope, digest, properties))
    return items


def npm_components(lock):
    """Components of every package of package-lock (runtime "required", dev "excluded")."""
    items = []
    for path, entry in lock["packages"].items():
        if not path:
            continue
        name = entry.get("name") or path.rsplit("node_modules/", 1)[-1]
        dev = bool(entry.get("dev") or entry.get("devOptional"))
        digest = None
        integrity = entry.get("integrity", "")
        if integrity.startswith("sha512-"):
            digest = {"alg": "SHA-512", "content": base64.b64decode(integrity[7:]).hex()}
        properties = {"lintra:source": entry.get("resolved", "missing"),
                      "lintra:npm-role": "dev" if dev else "runtime"}
        items.append(component("npm", name, entry["version"], entry.get("license"),
                               "excluded" if dev else "required", digest, properties))
    return items


def build_sbom(graphs, npm_lock):
    """The whole SBOM document; no timestamp, so equal inputs give equal bytes."""
    root = npm_lock["packages"][""]
    items = cargo_components(graphs) + npm_components(npm_lock)
    items.sort(key=lambda item: (item["purl"], json.dumps(item["properties"])))
    references = [item["bom-ref"] for item in items]
    duplicates = sorted({reference for reference in references if references.count(reference) > 1})
    if duplicates:
        # CycloneDX needs unique bom-refs; two sources for one version must be decided, not merged.
        raise PolicyError(f"same package version from two places: {', '.join(duplicates)}")
    return {
        "bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
        "metadata": {
            "component": {"type": "application", "bom-ref": "lintra-desktop", "name": "lintra-desktop",
                          "version": root["version"]},
            "properties": [
                {"name": "lintra:generator", "value": "scripts/supply_chain.py sbom (T-MIG-P8-02)"},
                {"name": "lintra:cargo-lock-sha256", "value": lf_sha256(CARGO_LOCK)},
                {"name": "lintra:npm-lock-sha256", "value": lf_sha256(NPM_LOCK)},
                {"name": "lintra:targets", "value": ",".join(f"{key}={value}" for key, value in sorted(TARGETS.items()))},
            ],
        },
        "components": items,
    }


def render(document):
    """Canonical bytes of a JSON document (LF, two-space indent, final newline)."""
    return (json.dumps(document, indent=2, ensure_ascii=False) + "\n").encode("utf-8")


def generate():
    """SBOM from the current locks (runs cargo metadata once per target)."""
    graphs = {name: cargo_graph(target) for name, target in TARGETS.items()}
    return build_sbom(graphs, json.loads(NPM_LOCK.read_text(encoding="utf-8")))


def noticed(provenance):
    """(ecosystem, name, version) of every package with a notice block."""
    return {(block["ecosystem"], item["name"], item["version"])
            for block in provenance["notices"]["blocks"] for item in block["packages"]}


def license_problems(sbom, provenance):
    """Policy violations of the shipped components; empty when the policy holds."""
    notices, problems = noticed(provenance), []
    for item in sbom["components"]:
        if item["scope"] != "required":
            continue
        ecosystem = item["purl"].split(":", 1)[1].split("/", 1)[0]
        properties = {entry["name"]: entry["value"] for entry in item["properties"]}
        label = f"{ecosystem} {item['name']} {item['version']}"
        if properties.get("lintra:source") == "first-party":
            continue
        if "licenses" not in item:
            problems.append(f"{label}: no license")
            continue
        expression = item["licenses"][0]["expression"]
        try:
            if satisfiable(expression, ALLOWED):
                continue
            if not satisfiable(expression, ALLOWED | {WEAK_COPYLEFT}):
                problems.append(f"{label}: license {expression} not allowed")
                continue
        except PolicyError as error:
            problems.append(f"{label}: {error}")
            continue
        registry = properties.get("lintra:source") == REGISTRY or properties.get("lintra:source", "").startswith(
            "https://registry.npmjs.org/")
        if not registry:
            problems.append(f"{label}: {WEAK_COPYLEFT} allowed only for an unmodified registry package")
        if (ecosystem, item["name"], item["version"]) not in notices:
            problems.append(f"{label}: {WEAK_COPYLEFT} needs a notice block in assets-provenance.json")
    return problems


def check():
    """Offline gate: SBOM up to date with the locks and license policy satisfied."""
    expected = render(generate())
    committed = SBOM.read_bytes().replace(b"\r\n", b"\n") if SBOM.exists() else b""
    problems = []
    if committed != expected:
        problems.append("sbom.cdx.json differs from the locks: run `python3 scripts/supply_chain.py sbom` and review")
    problems += license_problems(json.loads(expected), json.loads(PROVENANCE.read_text(encoding="utf-8")))
    return problems


def osv_queries(sbom):
    """One OSV query per inventoried package version, first-party excluded."""
    queries = []
    for item in sbom["components"]:
        ecosystem = item["purl"].split(":", 1)[1].split("/", 1)[0]
        if any(entry["value"] == "first-party" for entry in item["properties"]):
            continue
        queries.append({"package": {"name": item["name"], "ecosystem": ECOSYSTEM[ecosystem]},
                        "version": item["version"]})
    return queries


def osv_batch(queries, opener=urllib.request.urlopen):
    """Advisory ids per query from osv.dev; any protocol surprise raises."""
    results = []
    for start in range(0, len(queries), 1000):
        chunk = queries[start:start + 1000]
        request = urllib.request.Request(OSV, data=json.dumps({"queries": chunk}).encode(),
                                         headers={"Content-Type": "application/json",
                                                  "User-Agent": "lintra-supply-chain"})
        with opener(request, timeout=60) as response:
            answer = json.loads(response.read().decode("utf-8"))
        batch = answer.get("results")
        if not isinstance(batch, list) or len(batch) != len(chunk):
            raise PolicyError("osv.dev answered with a different number of results")
        for result in batch:
            if result.get("next_page_token"):
                raise PolicyError("osv.dev paginated a result: too many advisories to judge here")
            results.append(sorted(vuln["id"] for vuln in result.get("vulns", [])))
    return results


def advisory_problems(queries, results, exceptions, today):
    """Advisories without a valid exception, and exceptions that are invalid or stale."""
    found = {(vuln, query["package"]["ecosystem"], query["package"]["name"], query["version"])
             for query, vulns in zip(queries, results) for vuln in vulns}
    problems, covered = [], set()
    for entry in exceptions:
        label = f"exception {entry.get('id')} {entry.get('package')}"
        try:
            review = datetime.date.fromisoformat(entry["review_by"])
        except (KeyError, TypeError, ValueError):
            problems.append(f"{label}: review_by missing or not a date")
            continue
        reason = entry.get("reason")
        if not isinstance(reason, str) or not reason.strip():
            problems.append(f"{label}: no reason")
            continue
        if review < today:
            problems.append(f"{label}: expired on {review}")
            continue
        # osv.dev reports one issue under each of its ids (RUSTSEC and GHSA): one exception covers them all.
        ids = [entry["id"], *entry.get("aliases", [])]
        keys = {(identifier, entry.get("ecosystem"), entry["package"], version)
                for identifier in ids for version in entry.get("versions", [])}
        matched = keys & found
        if not matched:
            problems.append(f"{label}: matches no current advisory, remove it")
        covered |= matched
    problems += [f"{ecosystem} {name} {version}: advisory {vuln} without exception"
                 for vuln, ecosystem, name, version in sorted(found - covered)]
    return problems


def advisories(today=None, opener=urllib.request.urlopen):
    """Network gate over the committed SBOM (which `check` binds to the locks)."""
    sbom = json.loads(SBOM.read_text(encoding="utf-8"))
    queries = osv_queries(sbom)
    exceptions = json.loads(EXCEPTIONS.read_text(encoding="utf-8"))["exceptions"]
    results = osv_batch(queries, opener)
    print(f"osv.dev: {len(queries)} package versions, {sum(map(len, results))} advisories")
    return advisory_problems(queries, results, exceptions, today or datetime.date.today())


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("command", choices=["sbom", "check", "advisories"])
    command = parser.parse_args(argv).command
    try:
        if command == "sbom":
            SBOM.write_bytes(render(generate()))
            print(f"wrote {SBOM.relative_to(ROOT)}")
            return 0
        problems = check() if command == "check" else advisories()
    except (PolicyError, OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"SUPPLY_CHAIN_ERROR {command}: {error}", file=sys.stderr)
        return 2
    for problem in problems:
        print(f"FAIL {problem}", file=sys.stderr)
    print(f"SUPPLY_CHAIN_{command.upper()}_{'FAIL' if problems else 'PASS'}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
