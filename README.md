# SafeTrade Contracts

Non-custodial escrow smart contracts on Stellar (Soroban) for buyer-protected social commerce.

## Tech Stack

- **Language:** Rust (edition 2021)
- **SDK:** [soroban-sdk](https://github.com/stellar/soroban-sdk) v27
- **Network:** Stellar (Soroban)

## Getting Started

```bash
cargo build
cargo test
cargo fmt
cargo clippy
```

## Project Structure

```
src/
├── lib.rs         # SafeTradeEscrow contract entrypoint
├── types.rs       # Escrow state machine, storage keys, errors, events
└── test.rs        # Unit tests
```

## Escrow Flow

```
Created → Funded → Shipped → Released
               ↘ Disputed → Released / Refunded
     Created/Funded → Refunded
```

- `create_escrow` — buyer & seller agree on token, amount, and order reference.
- `fund` — buyer deposits the token amount into the contract.
- `ship` — seller marks the order as shipped.
- `confirm` — buyer confirms receipt; the escrow releases funds to the seller minus the admin fee.
- `dispute` — buyer opens a dispute before confirming.
- `resolve_dispute` — admin resolves a dispute in favor of buyer (refund) or seller (release).
- `refund` — buyer cancels before shipping and reclaims funds.

Fees are calculated as `amount * fee_bps / 10_000` and paid to the contract admin.

## Security

These contracts are **unaudited demo software**. Do not use with real funds.

## License

MIT — see [LICENSE](./LICENSE).
