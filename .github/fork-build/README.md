# OpenECraft fork build

[Fork Windows build](https://github.com/boogy777-lgtm/OpenECraft/actions/workflows/fork-build.yml)
checks upstream `nilres/OpenECraft:master` daily at 03:41 UTC. **Run workflow**
on the fork's `master` to build immediately. Leave `upstream_sha` empty for the
current upstream head, or enter a full SHA from its history.

The workflow takes the ordered stack from [`overlays.json`](overlays.json),
which pins the reviewed ports of PRs #461, #463 and #464 (arcs before trim),
followed by the assistant's HTTP 415 fix. A final build-check commit keeps the
existing clamping behavior explicit in the upstream move/copy dialogs and
cleans up the symbol editor port. Upstream and the overlay branch are fetched
read-only. Work happens in a new checkout; it does not change either
repository or the existing PR branches.

An installer is available in **Artifacts** on a successful run. The ZIP
contains the Windows x64 setup, `SHA256SUMS` and `fork-build.json` with the
upstream, overlay and built commit IDs. Scheduled runs skip a candidate if
an installer for the same source and workflow revision is still available.
The installer is unsigned and uses the original OpenECraft installation
identity.

## Adaptation after a failed run

Take the exact upstream SHA, overlay list and conflict paths from the
`fork-build-diagnostics` artifact, and compiler or test output from the
failed step. In a clone of the fork, reproduce the candidate:

```shell
python .github/fork-build/replay.py candidate fork-build.json --upstream-sha <upstream-sha>
```

The script needs Git 2.45 or newer and Python 3. It leaves the candidate
checkout at the conflict. Give the LLM the report, the failed test or conflict,
and the original PR links in `overlays.json`. Ask it to preserve the feature,
adapt it to the new code, and run the affected tests first. The assistant
regression is `a_chat_request_sends_one_json_content_type`; it uses no real key.

Review the diff, run the checks in `windows/action.yml`, and push the revised
linear stack to a **new** `fork/overlays/…` branch on the fork. Update `ref` and
the ordered commit IDs in `overlays.json` on the fork's `master`, then dispatch
the workflow for that upstream SHA. Keep prior overlay branches so older runs
can be reconstructed from their recorded pipeline and upstream SHAs. If a
change is already in upstream, confirm its behavior before removing the
overlay from the stack.
