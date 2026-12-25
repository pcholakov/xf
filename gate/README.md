# The gate

The package `xf.gate`: checks the rules for the source, the documents and the commits. `run.sh` runs
the tools and hands what they print to it. [TOOLCHAIN.md](../docs/TOOLCHAIN.md#enforcement) lists the
rules.

| part | files |
|---|---|
| What `run.sh` calls | `main.blood` |
| Rules for a file, and how it reads one | `rules.blood`, `source.blood` |
| Rules for how files use each other, and what the compiler reports | `layers.blood`, `reports.blood` |
| Links in the documents | `links.blood` |
| Rules for a commit | `commit.blood` |
| Planted bugs: `mutate.sh` | `mutants.blood` |
| The lists of bugs and of exceptions | `bugs.blood`, `exceptions.blood` |

The `.tsv` files are those lists. Each says at its top what its columns are.
