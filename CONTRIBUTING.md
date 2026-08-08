# Contributing to SafeTrade Contracts

Thank you for your interest in contributing to SafeTrade!

## How to Contribute

1. Fork the repository
2. Create a feature branch (`git checkout -b feat/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feat/amazing-feature`)
5. Open a Pull Request

## Development Setup

```bash
cargo build
cargo test
```

## Code Style

- Rust (edition 2021), `#![no_std]`
- `soroban-sdk` v27
- Run `cargo fmt` before committing
- Follow `rustfmt` and Clippy conventions

## Commit Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` — a new feature
- `fix:` — a bug fix
- `chore:` — maintenance, dependencies
- `docs:` — documentation changes
- `test:` — adding or updating tests
- `refactor:` — code restructuring

## Testing

- Unit tests: `cargo test`
- Linting: `cargo clippy -- -D warnings`
- Run the full suite before submitting a PR

## Pull Request Process

- Link any related issues
- Include tests for new functionality
- Ensure all tests pass and formatting is clean
- Keep PRs focused on a single concern

## Security

Smart contract vulnerabilities must be reported privately. See [SECURITY.md](./SECURITY.md).

## Code of Conduct

Please read and adhere to our [Code of Conduct](./CODE_OF_CONDUCT.md).
