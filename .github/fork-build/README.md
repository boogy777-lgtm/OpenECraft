# OpenECraft fork build

[Fork Windows build](https://github.com/boogy777-lgtm/OpenECraft/actions/workflows/fork-build.yml)
checks upstream `nilres/OpenECraft:master` daily at 03:41 UTC. **Run workflow**
on the fork's `master` to build immediately. Leave `upstream_sha` empty for the
current upstream head, or enter a full SHA from its history.

The workflow reads [`overlays.json`](overlays.json) and applies the files in
[`patches/`](patches/) in order with `git am --3way`. The three symbol-editor
features are separate patches (arcs before trim). The assistant HTTP 415 fix
and upstream build-check fixes have their own files. The build fetches
only upstream `master`; the patches come from the workflow's fork checkout.

An installer is available in **Artifacts** on a successful run. The ZIP
contains the Windows x64 setup, `SHA256SUMS` and `fork-build.json` with the
upstream and built commit IDs and the SHA-256 of every applied patch. Scheduled
runs skip a candidate if an installer for the same build is still available.
The installer is unsigned and uses the original OpenECraft installation
identity.

## Adaptation after a failed run

Take the exact upstream SHA, overlay list and conflict paths from the
`fork-build-diagnostics` artifact, and compiler or test output from the
failed step. In a clone of the fork, reproduce the candidate:

```shell
python .github/fork-build/replay.py candidate fork-build.json --upstream-sha <upstream-sha>
```

The script needs Git and Python 3. It leaves the candidate checkout at the
failed patch. Give the LLM the report, the affected patch and the failed test
or conflict. The [symbol editor request](symbol-editor-issue.md) records the
intended behavior of those features. The assistant regression is
`a_chat_request_sends_one_json_content_type`; it uses no real key.

After resolving a conflict, stage the fix and use `git am --continue` in the
candidate checkout. Replay the remaining patch files in manifest order, then
review the diff and run the checks in `windows/action.yml`. Regenerate each
changed patch from its reviewed commit (run this in Git Bash):

```shell
git format-patch -1 <overlay-commit> --stdout --full-index --binary --no-signature --zero-commit > <patch-file>
```

Update the patch files and `base` in `overlays.json` on the fork's `master`,
then dispatch the workflow for that upstream SHA. If upstream already provides
a feature, confirm its behavior before dropping its file from the manifest.
