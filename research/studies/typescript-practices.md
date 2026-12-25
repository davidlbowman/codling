# What respected TypeScript codebases enforce, and we do not offer yet

From the settings of 34 codebases, on 2026-12-24. The number is how many enforce it, at least in part.

| Practice | How many | Can be moved automatically |
| --- | --- | --- |
| Imports of types say so | 17 | Yes |
| Shipped code does not print | 12 | No |
| Only errors are thrown | 11 | No |
| Code runs only where it claims to, such as no `window` on the server | 10 | No |
| No focused test is committed | 10 | Yes |
| Packages are used through their public entry | 8 | Partly |
| Node modules are imported as `node:` | 8 | Yes |
| Imported packages are declared | 7 | No |
| Layers import in one direction | 7 | No |
| No promise is forgotten | 6 | No, and it needs types |
| No barrel files | 6 | Partly. One company measured 75% fewer build minutes |
| Indexing may give nothing | 6 | No |

**They disagree** about enums, lodash imports, `interface` or `type`, `== null` and snapshots.
