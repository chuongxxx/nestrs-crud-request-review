# nestrs crud-request

Rust port of the upstream `crud-request` package used by Nestrs.

The crate keeps the upstream TypeScript source layout traceable under `src/`:
builder, parser, validator, exceptions, interfaces, and types are mapped to
Rust modules with snake_case names.

Run checks from the workspace root with:

```powershell
cargo check -p nestrs-crud-request
```

## Compatibility and verification

Query values retain large or non-canonical numeric inputs as strings, so a
JavaScript client does not silently round identifiers outside the safe integer
range. Use a string route parameter for large identifiers. ISO dates normalize
to UTC millisecond precision; timezone-free dates and times are interpreted as
UTC rather than relying on the server's local timezone.

The Rust parser still rejects arrays for the search parameter, whose contract
is a condition object, and clears the previous query when reused. These two
behaviors are deliberately not inherited from the public NestJSX parser.

The reference suite pins the public @nestjsx/crud-request 5.0.0-alpha.3
implementation:

~~~sh
cargo test --locked --all-targets
cargo build --locked --example parity_probe
npm ci --ignore-scripts --prefix tests/nestjsx-parity
TZ=UTC node tests/nestjsx-parity/compare.cjs target/debug/examples/parity_probe
~~~

## Maintainer releases

The release workflow runs the same checks as pull requests. On the upstream
`main` branch it skips versions already present in the crates.io index, including
yanked versions. For a new version it also verifies `cargo publish --locked
--dry-run`. Configure crates.io Trusted Publishing for this repository,
`release.yml`, and the GitHub environment `crates-io`. No long-lived token is required.
