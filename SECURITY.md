# Security Policy — Sol Calls

**Sol Calls** ([https://sol-calls.vercel.app](https://sol-calls.vercel.app)) is a non-custodial prediction market protocol built natively on Solana. We welcome responsible vulnerability reports from security researchers and community members.

## Deployed Program & Repositories

| Component | Identifier / Location |
|---|---|
| **Solana Devnet Program ID** | `o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS` |
| **Config PDA** (`["config"]`) | `5Y1Z4Xgh7MSovBTytFpQv4Zbnju8o1vy7MYSSCTqrryZ` |
| **Vault Authority PDA** (`["vault"]`) | `BuMCFMPg63dZkQ51ZzUXAXaWHaTmKQZb2DZQKHBBXfc4` |
| **Smart Contract Repository** | https://github.com/kaicrypt00/sol-calls-contract |
| **Full-Stack App Repository** | https://github.com/kaicrypt00/Sol-Calls |

## Reporting a Vulnerability

**Do NOT open public GitHub issues, pull requests, or public social posts disclosing security vulnerabilities.**

Please report security findings privately by email:

- **Email:** [solcalls02@gmail.com](mailto:solcalls02@gmail.com)
- **GitHub Contact:** https://github.com/kaicrypt00/sol-calls-contract
- **Preferred Language:** English (`en`)

### What to Include

To help us reproduce and remediate issues quickly, please include:

1. A clear description of the vulnerability and potential impact.
2. Affected instruction(s), PDA account(s), or lines of code in `programs/sol_calls/src/`.
3. Step-by-step reproduction instructions, proof-of-concept transaction/test, or Devnet transaction signature.
4. Any suggested remediation, if known.

We aim to acknowledge reports within **48 hours** and coordinate remediation before any public disclosure.

## In-Scope Smart Contract Components

- **Pari-Mutuel SPL USDC Vault Custody (`VaultAuthority` & `vault_usdc`):** Vault ATA authority checks, `TransferChecked` accounting, absence of admin withdrawal paths, and invariant checks ensuring payouts never exceed pool balances.
- **Market Settlement & Lifecycle:** `create_prediction`, `lock_betting`, `unlock_betting`, `extend_deadline`, `declare_winner`, and `refund_prediction` state transitions and deadline enforcement.
- **Claims, Refunds & Fee Math:** `place_bet`, `claim_winnings` (`300 bps` / `3%` protocol fee strictly on positive net profit), `claim_refund` (`100%` principal / `0%` fee on refunded or one-sided markets), `claimed` flag double-claim protection, and checked arithmetic.
- **Access Controls & Role Separation:** Hardcoded admin enforcement (`ADMIN_ONE`, `ADMIN_TWO`), lock-only `resolver` isolation (`ResolverCannotBeAdmin`), and `set_treasury` / `set_resolver` validation (`vault_authority`, program ID, and default pubkey exclusions).
- **Profiles & Achievement Badges:** `mint_profile`, `update_profile`, `UserStats`, and milestone `mint_badge` threshold and signer constraints.

## Out of Scope

- Third-party off-chain APIs, rate limits, or public data provider downtime (Solscan, DeFiLlama, CoinGecko, X).
- Solana Devnet RPC outages or faucet limits.
- Purely cosmetic UI issues or vulnerabilities requiring compromise of a user's own wallet private key.
