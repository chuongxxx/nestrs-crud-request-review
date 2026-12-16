# nestrs crud-request

Rust port of the upstream `crud-request` package used by Nestrs.

The crate keeps the upstream TypeScript source layout traceable under `src/`:
builder, parser, validator, exceptions, interfaces, and types are mapped to
Rust modules with snake_case names.

Run checks from the workspace root with:

```powershell
cargo check -p nestrs-crud-request
```
