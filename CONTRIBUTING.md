# Contributing to GHOSTHAND

## Prerequisites
* Rust: `1.75.0+`
* Soroban CLI: `21.0.0+`
* Node.js: `v20.10.0+`
* Cargo: `1.75.0+`

## Local Setup
1. Clone the repository.
2. Install dependencies: `pnpm install` in the root.
3. Build contracts: `cargo build --target wasm32-unknown-unknown --release`.
4. Run tests: `cargo test`.

## Branch Naming Rules
* Features: `feat/gh-<issue-number>-<description>`
* Bugfixes: `fix/gh-<issue-number>-<description>`
* Documentation: `docs/gh-<description>`

## Conventional Commits
Examples for GHOSTHAND:
* `feat(policy-guard): implement asset whitelist check`
* `fix(spend-limiter): correct sliding window calculation`
* `docs(manifest-vault): update storage key documentation`

## PR Process
1. Fork and create a branch.
2. Ensure all tests pass (`cargo test` and `pnpm test`).
3. Submit PR with a description of the changes.
4. Maintainers will review within 48 hours.

## Wave Program
To claim an issue:
1. Browse issues with the `wave-program` label.
2. Comment `/claim` on the issue.
3. Once assigned, you have 7 days to submit a PR.
