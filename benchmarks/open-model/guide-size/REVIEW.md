# Guide comparison review

The [report](README.md) reads local files and joins run summaries to the
exact guide bytes. This keeps a draft from inheriting a published guide's
token count by filename. We left [followup.json](../followup.json) out
because it has no guide hashes.

We checked 14 guide snapshots against 13 summary files. The tests matched
the model, guide hash, run and prompt total for all 40 runs with saved
per-request records. The older studies have separate checks against their
summary fields. The existing cards and labels tests passed too.

The scan covers the example layouts in the saved guides. Add a test for
any new layout or archive format before relying on its counts. No changes
to the guides, compiler, website or packages are needed.
