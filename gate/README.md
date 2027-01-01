# The gate

The package `xf.gate`: checks the rules for the source, the documents and the commits. `run.sh` runs
the tools and hands what they print to it. [TOOLCHAIN.md](../docs/TOOLCHAIN.md#enforcement) lists the
rules.

| part | files |
|---|---|
| What `run.sh` calls | `main.blood` |
| Rules for a file, and how it reads one | `rules.blood`, `source.blood` |
| Rules for how files use each other, and what the compiler reports | `layers.blood`, `reports.blood` |
| Dead code, internal-only `pub`, shared-`Env` lock calls, C API docs, and stale `allocating.tsv` entries | `ratchets.blood` |
| Links in the documents | `links.blood` |
| Copies of `Config.default` outside the engine | `presets.blood` |
| Rules for a commit | `commit.blood` |
| Planted bugs: `mutate.sh` | `mutants.blood` |
| The lists of bugs and of exceptions | `bugs.blood`, `exceptions.blood` |

The `.tsv` files are those lists. Each says at its top what its columns are. `api.tsv` names
external Blood library API that nothing in the workspace calls outside tests, and the gate checks
each entry is public, exists, and is still uncalled; `exceptions.tsv` names per-place exceptions
with reasons; `surface.tsv` and `allocating.tsv` hold the caps and the allocating functions.
`run.sh quick` also warns when a core file is within 2% of its line cap.

`run.sh` runs the full gate: the heavy Blood test files that do not use `@budget` run in parallel
`--release` shards, while the `@budget` tests and the rest of the suite stay in `--dev` shards.
`run.sh fast` runs `quick`, `allocs`, the `--dev` Blood shards and the fast Rust targets for the
inner loop. It does not replace `run.sh` or `pre-push`, which still run every Blood and Rust test.
