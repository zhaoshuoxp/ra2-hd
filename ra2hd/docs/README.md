# RA2 HD records

The phase plans and work records, as written during the work. They name
paths of the owner's work tree, which map to this repository as follows:

| In the records | Here |
|---|---|
| `phase<N>/tools/<tool>` | `ra2hd/tools/phase<N>/<tool>` |
| `phase0/<tool>` | `ra2hd/tools/phase0/<tool>` |
| `phase1/bench/<tool>` | `ra2hd/tools/phase1/bench/<tool>` |
| `docs/<plan>.md` | `ra2hd/docs/<plan>.md` |
| `phase0/PHASE0-REPORT.md` | `ra2hd/docs/phase0/PHASE0-REPORT.md` |
| `phase2/work/inventory/tables.md` | `ra2hd/docs/phase2/inventory-tables.md` |
| `phase3/work/*.md`, `w2`-`w5` notes, `w4/routes` | `ra2hd/docs/phase3/` |
| `phase<N>/work/...` (captures, caches, dumps) | the `work` tree (`ra2hd/config.toml`), not committed |
| `phase1/mod/RA2HD` | the built mod (`packaging/build_mod.py`), not committed |
| `~/RA2HD-Phase2-Bench` | `packaging/bench` (scripts and README) |

Images of retail screens (`phase2-ui-retail/*.png`) and capture sets stay
in the owner's work tree.
