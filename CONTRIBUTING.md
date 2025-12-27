# Contributing to bgraph

Thanks for taking the time to contribute! This project aims to be small, fast, and easy to use.

## Development setup

1. Install Rust (MSRV: 1.74.0 or later).
2. Clone the repo and build:
   ```bash
   cargo build
   ```

## Running tests

```bash
cargo test --tests
```

## Code style & conventions

- Keep changes minimal and focused.
- Preserve existing file headers and OFPF metadata comments where present.
- Avoid introducing new dependencies unless required.
- Prefer clear APIs and maintain backward compatibility when possible.

## Submitting changes

1. Fork and create a feature branch.
2. Ensure tests pass.
3. Open a PR with a concise description and any relevant screenshots for UI changes.

## Reporting issues

Use GitHub Issues and include:
- Reproduction steps
- Expected vs actual behavior
- OS + terminal + Rust version

