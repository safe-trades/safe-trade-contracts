# Security Policy

## Reporting a Vulnerability

SafeTrade takes security extremely seriously, especially for smart contracts
that manage real funds.

**Do not** open a public issue. Send a description of the vulnerability to
the maintainers via email or a private channel.

We will acknowledge receipt within 48 hours and provide a timeline for a fix.
Once the vulnerability is resolved, we will publish a security advisory and,
if applicable, a post-mortem.

## Scope

- Escrow contract logic flaws
- Reentrancy, access control, or oracle manipulation
- Fee calculation edge cases
- Autorelease timing attacks
- Any invariant violation (funds only reach buyer, vendor, or fee sink)

## Bug Bounty

This is demo software — unaudited contracts. No bug bounty program is currently
active. Do not use with real funds.
