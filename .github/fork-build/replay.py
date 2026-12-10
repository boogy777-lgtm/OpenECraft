"""Replay the reviewed fork changes in a new Git checkout."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys


MANIFEST = Path(__file__).with_name("overlays.json")
PATCHES = MANIFEST.with_name("patches")
UPSTREAM = "https://github.com/nilres/OpenECraft.git"


def git(source, *args, capture=False, env=None):
    command = ["git", "-C", str(source), *args]
    return subprocess.run(
        command, check=True, text=True, capture_output=capture, env=env
    ).stdout


def commit_sha(value):
    if not re.fullmatch(r"[a-f0-9]{40}", value):
        raise ValueError(f"Expected a full Git commit SHA: {value!r}")
    return value


def replay(source, report_path, requested_sha):
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8"))
    report = {
        "upstream_ref": "master",
        "pipeline_sha": os.environ.get("GITHUB_SHA"),
        "patch_base": commit_sha(manifest["base"]),
        "overlays": [],
    }

    def save_report():
        report_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    source.mkdir()
    git(source, "init", "--quiet")
    try:
        git(source, "fetch", "--no-tags", UPSTREAM, "refs/heads/master")
        master = git(source, "rev-parse", "FETCH_HEAD", capture=True).strip()
        base = commit_sha(requested_sha) if requested_sha else master
        report["upstream_sha"] = base
        git(source, "merge-base", "--is-ancestor", base, master)
        git(source, "merge-base", "--is-ancestor", report["patch_base"], master)
        git(source, "switch", "--quiet", "--detach", base)
        git(source, "config", "user.name", "OpenECraft fork build")
        git(source, "config", "user.email", "openecraft-fork@users.noreply.github.com")
        date = git(source, "show", "-s", "--format=%cI", base, capture=True).strip()
        env = dict(os.environ, GIT_COMMITTER_DATE=date)
        for item in manifest["patches"]:
            patch = PATCHES / item["file"]
            entry = {**item, "status": "applying"}
            report["overlays"].append(entry)
            try:
                entry["sha256"] = hashlib.sha256(patch.read_bytes()).hexdigest()
                before = git(source, "rev-parse", "HEAD", capture=True).strip()
                git(source, "am", "--3way", "--no-gpg-sign", str(patch.resolve()), env=env)
            except (OSError, subprocess.CalledProcessError):
                entry["status"] = "failed"
                entry["git_status"] = git(source, "status", "--short", capture=True).splitlines()
                raise
            after = git(source, "rev-parse", "HEAD", capture=True).strip()
            entry.update(status="already applied" if before == after else "applied", result=after)
        report["build_sha"] = git(source, "rev-parse", "HEAD", capture=True).strip()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        report["error"] = str(error)
        raise
    finally:
        save_report()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="new directory for the candidate checkout")
    parser.add_argument("report", type=Path, help="path for the build provenance or conflict report")
    parser.add_argument("--upstream-sha", default="", help="commit on upstream master; default: master tip")
    args = parser.parse_args()
    try:
        replay(args.source, args.report, args.upstream_sha)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"Fork replay stopped: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
