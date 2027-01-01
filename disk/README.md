# On a disk

The package `xf.disk`: keeps the [engine](../engine) on a file system. [FAULTS.md](../docs/FAULTS.md)
says what it promises about files. This is where to find things, from the outside in:

| part | files |
|---|---|
| A store in a directory, and creating or opening one | `store.blood`, `open.blood` |
| Reads with the files of their tables | `read_views.blood` |
| Its work on another thread, and copies of a root | `loan.blood`, `export.blood` |
| The steps that change files, directory locks, and taking turns | `directory.blood`, `turn.blood` |
| Table files that stay open, their names, and the layers that read them | `open_files.blood`, `table_names.blood` |
| The files a directory holds, and the file under `new` while a table is built | `table_file.blood` |
| Syncs that are never repeated | `sync_once.blood` |
| Asking the disk to start on blocks before a scan reads them | `read_ahead.blood`, `read_ahead.c` |
| Several stores sharing one environment | `tests/env_simulation_tests.blood`, `tests/env_relief_tests.blood` |

A file's own tests are beside it, in `*_tests.blood`. [`tests/`](tests) has the models, the faulty
disk and the simulation. `golden/` has the stores that pin the format.
