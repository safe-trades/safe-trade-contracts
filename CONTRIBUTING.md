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
forge build
forge test
```

## Code Style

- Solidity 0.8.24
- Follow Foundry conventions
- Run `forge fmt` before committing
- Use OpenZeppelin contracts where applicable

## Commit Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` — a new feature
- `fix:` — a bug fix
- `chore:` — maintenance, dependencies
- `docs:` — documentation changes
- `test:` — adding or updating tests
- `refactor:` — code restructuring

## Testing

- Unit tests: `forge test`
- Fuzz tests: `forge test` (include fuzz parameters)
- Invariant tests: `forge test` (include invariant handlers)
- Run the full suite before submitting a PR

## Pull Request Process

- Link any related issues
- Include tests for new functionality
- Ensure all tests pass and gas snapshots are updated
- Keep PRs focused on a single concern

## Security

Smart contract vulnerabilities must be reported privately. See [SECURITY.md](./SECURITY.md).

## Code of Conduct

Please read and adhere to our [Code of Conduct](./CODE_OF_CONDUCT.md).
