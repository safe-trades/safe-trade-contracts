# SafeTrade Contracts

Non-custodial escrow contracts on Base (Ethereum L2) for buyer-protected social commerce.

## Tech Stack

- **Language:** Solidity 0.8.24
- **Framework:** Foundry
- **Libraries:** OpenZeppelin, Forge Std
- **Network:** Base (L2) / Polygon PoS (fallback)

## Getting Started

```bash
forge build
forge test
```

## Scripts

| Command            | Description          |
| ------------------ | -------------------- |
| `forge build`      | Compile contracts    |
| `forge test`       | Run tests            |
| `forge fmt`        | Format Solidity      |
| `forge snapshot`   | Gas snapshots        |
| `anvil`            | Local node           |

## Project Structure

```
src/
├── Escrow.sol        # Escrow state machine
├── FeeModule.sol     # Fee calculation & tiering
├── DisputeModule.sol # Dispute & arbitration
├── Reputation.sol    # Event-sourced reputation
└── interfaces/       # Shared interfaces
```

## Security

These contracts are **unaudited demo software**. Do not use with real funds.

## License

MIT — see [LICENSE](./LICENSE).
