# BlastoSpec enforcement

BlastoSpec files use the `.blastospec` extension by default. The checks also read older `.json` spec files.

`python3 scripts/blastospec_coverage.py` runs these checks:

1. `coverage_check`: scans API routes, CLI commands and screens in the code and reports any that the repo's BlastoSpec does not list. It skips folders such as `examples`, `tests` and `benchmarks`.
2. `require_spec`: reports a repo with no BlastoSpec file, or a CLAUDE.md or AGENTS.md that does not point at it.
3. `cross_repo`: reports an endpoint this repo's BlastoSpec consumes when the service that serves it does not list that endpoint. It needs sibling checkouts: pass `--repos DIR` or set `BLASTOSPEC_REPOS_DIR`.
4. `scheduled_review`: the same drift scan, used by the daily Core spec review (`scripts/blastospec_review.py`). When it is not off and drift is found, the review opens a pull request with `docs/blastospec-drift.md`. It never merges.
5. `pr_reminder`: reports a missing pull request template, or one that does not ask whether the BlastoSpec was updated.
6. `spec_ask_check`: when the code offers `blasto spec ask`, reports a BlastoSpec that does not describe that command, including that it answers a question and works offline.

Each check is `off`, `warn` or `required`. A check missing from the settings uses `warn`: findings are printed and the check passes. Set a check to `required` once the existing gaps are cleaned up, and it fails when it finds a gap. This repo requires `coverage_check` and `require_spec`. A broken settings file, a value that is not `off`, `warn` or `required`, or an invalid `BLASTOSPEC_*` override fails the check instead of falling back to `warn`.

## What counts in a Blasto file

The scan reads `.blasto` files and ignores comments and one-line `test(...)` calls. It looks for:

- Every `@GET("/path")` route, at any path.
- Paths under `/api/` or `/v1/` that the code compares, such as `path === "/api/seats"`, or uses as a match arm, such as `"/api/seats" => ...`.
- Prefixes such as `path.startsWith("/api/seats/")`. The BlastoSpec must list at least one path under the prefix.
- Lines of help text that start with two spaces and a `blasto` command.
- Screens: a file whose name ends in `page`, `screen` or `view`, or one that holds a whole HTML page. The BlastoSpec must name the file.

List a route in the BlastoSpec as `GET /total`, or as the `path` of an endpoint in `provides`.

## Settings

The repository setting is `blastospec.enforcement.json` in the repo root. It is committed, so it works the same on GitHub, Bitbucket and Origin.

```json
{
  "coverage_check": "required",
  "require_spec": "required",
  "cross_repo": "warn",
  "scheduled_review": "warn",
  "pr_reminder": "warn",
  "spec_ask_check": "warn"
}
```

A repository variable with the same name in capitals overrides the file:

- GitHub: Settings, Secrets and variables, Actions, Variables. The workflow passes each variable to the check.
- Bitbucket: Repository settings, Pipelines, Repository variables. Pipelines exposes them as environment variables.
- Origin: if the repository has no variables, change the committed file.

Variable names: `BLASTOSPEC_COVERAGE_CHECK`, `BLASTOSPEC_REQUIRE_SPEC`, `BLASTOSPEC_CROSS_REPO`, `BLASTOSPEC_SCHEDULED_REVIEW`, `BLASTOSPEC_PR_REMINDER`, `BLASTOSPEC_SPEC_ASK_CHECK`.
