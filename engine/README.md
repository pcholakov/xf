# The engine

The package `xf`: a state machine that takes log records and defines roots. It reaches files only
through the service `TableFiles`, which [`disk/`](../disk) provides. [How it
works](../docs/DESIGN.md#how-it-works) explains the ideas. This is where to find them, from the
outside in:

| part | files |
|---|---|
| The store that callers see | `store.blood`, `open.blood`, `record.blood`, `config.blood` |
| Reads, while records are applied | `snapshot.blood`, `scan.blood`, `lookup.blood`, `run_reader.blood`, `read_handle.blood`, `read_mostly.blood`, `read_state.blood`, `held_tables.blood`, `table_runs.blood`, `cache.blood`, `cache_shards.blood` |
| Compaction: what to do, doing it, and lending it to another thread | `plan.blood`, `job.blood`, `loan.blood` |
| Roots, and holding one for an export | `manifest.blood`, `store_roots.blood`, `root_hold.blood` |
| The memory that several stores share, and what each may take | `env.blood`, `env_config.blood`, `env_book.blood`, `env_slots.blood`, `metadata.blood`, `oversize.blood`, `write_handle.blood` |
| Writes in memory | `memtable.blood`, `memtable_read.blood`, `slabs.blood`, `entry.blood`, `entry_list.blood` |
| Tables, from the file down to the bytes | `table_files.blood`, `table.blood`, `block.blood`, `filter.blood`, `compress.blood`, `bytes.blood` |

A file's own tests are beside it, in `*_tests.blood`. `regressions_tests.blood` has bugs that were
found, each as the shortest case that shows it. [`tests/`](tests) has the models, the tests
that are about more than one file, and [`layout_tests.blood`](tests/layout_tests.blood), which pins
struct sizes and the relationships between constants.
