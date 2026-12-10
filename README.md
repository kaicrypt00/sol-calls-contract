<h1 align="center">Sol Calls — Anchor Smart Contract</h1>

<p align="center">
  <strong>Non-custodial pari-mutuel prediction market protocol built natively on Solana.</strong><br/>
  Click. Land. Bots review. Admin decides.
</p>

<p align="center">
  <a href="https://sol-calls.vercel.app"><strong>Live App (sol-calls.vercel.app)</strong></a> ·
  <a href="https://github.com/kaicrypt00/Sol-Calls"><strong>Full-Stack App Repo</strong></a> ·
  <a href="./SECURITY.md"><strong>Security Policy</strong></a> ·
  <a href="https://explorer.solana.com/address/o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS?cluster=devnet"><strong>Devnet Explorer</strong></a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Anchor-1.2.1-9945FF?style=flat-square&logo=solana&logoColor=white" alt="Anchor 1.2.1" />
  <img src="https://img.shields.io/badge/Agave-4.1.2%20(sBPFv3)-14F195?style=flat-square" alt="Agave 4.1.2 sBPFv3" />
  <img src="https://img.shields.io/badge/SPL-USDC%20(6%20dec)-2775CA?style=flat-square" alt="SPL USDC 6 decimals" />
  <img src="https://img.shields.io/badge/OtterSec-Verifiable%20Build-0ea5e9?style=flat-square" alt="Verifiable Build" />
</p>

---

## Architecture

`sol_calls` is a unified Anchor `1.2.1` program compiled for `sBPFv3` (`--arch v3`) that manages pari-mutuel SPL USDC YES/NO prediction pools, pull-based winner payouts and refunds, on-chain trader profiles, and milestone badges.

- **Non-custodial USDC Vault:** User stakes flow into a program-owned `vault_usdc` ATA controlled by the `VaultAuthority` PDA (`["vault"]`). There is **no admin withdraw instruction**; funds only leave via `claim_winnings` or `claim_refund`.
- **Hybrid Lock + Accountable Settlement:** A dedicated lock-only `resolver` bot can call `lock_betting` when public data thresholds hit, freezing odds while human admins verify the proof and call `declare_winner` or `refund_prediction`. On-chain checks block `resolver` from matching either admin (`ResolverCannotBeAdmin`) and prevent settlement of unlocked markets before the deadline (`LockBettingFirst`).
- **One-Click Session Wallets:** Users sign one offline message in the frontend to fund a browser session wallet and execute `place_bet`, `claim_winnings`, and `claim_refund` directly on-chain without wallet popups.
- **Pull-Based Payouts & Fee Model:** Protocol fee is **`3%` (`300 bps`) on net winning profit only** (`max(0, gross - stake)`), transferred to `treasury_usdc` on `claim_winnings`. Cancelled or one-sided markets (`yes_pool == 0` or `no_pool == 0`) refund **`100%` of principal with `0%` fee**. `Bet.claimed` flips before outbound token transfers, while Bet PDAs stay open for transparent on-chain history.

---

## Program Accounts (7 PDAs)

| Account / PDA | Seeds | Purpose |
|---|---|---|
| `Config` | `["config"]` | Stores `admin_one`, `admin_two`, `treasury`, `resolver`, `usdc_mint`, monotonic `next_id`, `bump`, and `vault_bump`. |
| `VaultAuthority` | `["vault"]` | Signing PDA (zero data) owning the program's canonical `vault_usdc` SPL Associated Token Account. |
| `Prediction` | `["prediction", u64LE(id)]` | Stores market metadata (`title <= 120B`, `description <= 1000B`, `banner_url <= 200B`), `deadline`, `status` (`Open`, `Locked`, `YesWins`, `NoWins`, `Refunded`), `yes_pool`, `no_pool`, `total_bettors`, `created_at`, `bump`. |
| `Bet` | `["bet", prediction, bettor]` | Stores `prediction`, `bettor`, `side` (`1 = YES`, `2 = NO`), `amount`, `claimed`, `bump`. Prevents duplicate claims while retaining immutable audit state. |
| `UserStats` | `["stats", user]` | Tracks monotonically incremented `bet_count` and `badge_count` per wallet (`init_if_needed` on `place_bet`). |
| `Profile` | `["profile", authority]` | Stores on-chain trader profile (`name <= 32B`, `bio <= 160B`, `pfp_hash <= 64B`, `x_username <= 32B`, `minted_at`). |
| `Badge` | `["badge", user, u8(badge_id)]` | Non-transferable milestone badge (`0 = Starter @ 1`, `1 = Caller @ 10`, `2 = Oracle @ 100`, `3 = OG @ 500` bets). |

---

## Program Instructions (15 Total)

### Admin & Configuration (5)
| Instruction | Signer | Description |
|---|---|---|
| `initialize(treasury, resolver)` | Hardcoded admin (`ADMIN_ONE` / `ADMIN_TWO`) | One-time setup creating `Config`, `VaultAuthority`, and `vault_usdc` ATA (validates `USDC_DECIMALS == 6` and `ResolverCannotBeAdmin`). |
| `create_prediction(title, description, banner_url, deadline)` | Config admin | Initializes the next `Prediction` PDA (`config.next_id`), increments `next_id`, enforces future deadline and UTF-8 limits. |
| `set_treasury(new_treasury)` | Config admin | Updates fee recipient address (rejects default pubkey, `vault_authority`, and program ID). |
| `set_resolver(new_resolver)` | Config admin | Updates lock-only resolver address (rejects default pubkey, admins, `vault_authority`, and program ID). |
| `extend_deadline(new_deadline)` | Config admin | Moves `Prediction.deadline` forward while the market is not settled. |

### Settlement & Lifecycle (4)
| Instruction | Signer | Description |
|---|---|---|
| `lock_betting()` | Config admin **or** `resolver` | Moves `Prediction` from `Open` to `Locked` (only permission granted to the automated resolver). |
| `unlock_betting()` | Config admin | Moves `Prediction` from `Locked` back to `Open`. |
| `declare_winner(winning_side)` | Config admin | Declares `YES (1)` or `NO (2)` winner; requires status `Locked` or `deadline` passed. |
| `refund_prediction()` | Config admin | Moves an unsettled market to `Refunded` so all bettors can claim `100%` principal with `0%` fee. |

### Betting & Claims (3)
| Instruction | Signer | Description |
|---|---|---|
| `place_bet(side, amount)` | `bettor` | Transfers SPL USDC (`>= 0.1 USDC` / `100_000` units) via `transfer_checked` into `vault_usdc`, initializes `Bet`, and increments pools/`UserStats`. |
| `claim_winnings()` | `bettor` | Pays winner payout (`stake + profit_share`), deducting `3%` (`300 bps`) solely from positive net profit to `treasury_usdc`. |
| `claim_refund()` | `bettor` | Returns `100%` of stake with `0%` fee when `status == Refunded` or when settled as a one-sided market (`winning_pool == 0` or `losing_pool == 0`). |

### Profiles & Badges (3)
| Instruction | Signer | Description |
|---|---|---|
| `mint_profile(name, bio, pfp_hash, x_username)` | `authority` | Creates on-chain `Profile` PDA for the signer. |
| `update_profile(name, bio, pfp_hash, x_username)` | `authority` | Updates existing `Profile` metadata (`has_one = authority`). |
| `mint_badge(badge_id)` | `user` | Mints milestone `Badge` PDA (`0..=3`) once `UserStats.bet_count` reaches threshold (`1`, `10`, `100`, `500`). |

---

## Devnet Deployment

| Component | Address |
|---|---|
| **Program ID (`sol_calls`)** | [`o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS`](https://explorer.solana.com/address/o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS?cluster=devnet) |
| **Config PDA** | [`5Y1Z4Xgh7MSovBTytFpQv4Zbnju8o1vy7MYSSCTqrryZ`](https://explorer.solana.com/address/5Y1Z4Xgh7MSovBTytFpQv4Zbnju8o1vy7MYSSCTqrryZ?cluster=devnet) |
| **Vault Authority PDA** | [`BuMCFMPg63dZkQ51ZzUXAXaWHaTmKQZb2DZQKHBBXfc4`](https://explorer.solana.com/address/BuMCFMPg63dZkQ51ZzUXAXaWHaTmKQZb2DZQKHBBXfc4?cluster=devnet) |
| **Devnet USDC Mint** | [`4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU`](https://explorer.solana.com/address/4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU?cluster=devnet) |
| **Admin One** (`ADMIN_ONE`) | `5Y3oURmW3GnW4sLGyeLjv2egxU6r4hG4Ah61YscmETaZ` |
| **Admin Two** (`ADMIN_TWO`) | `5ejJ5qRgE3Di4yw6ARKNW7hhJ1qKtvvJdjD69x5eYEqm` |
| **Default Treasury** | [`3zkSdoKJtADN3wiUD8CaeMEBAL3AooRVcXBf96FkV4Hf`](https://explorer.solana.com/address/3zkSdoKJtADN3wiUD8CaeMEBAL3AooRVcXBf96FkV4Hf?cluster=devnet) |
| **Default Lock-Only Resolver** | [`4VApmXs1ndfTPbxFBNyemzinXt9n9X6JLBHdm7rgLnf1`](https://explorer.solana.com/address/4VApmXs1ndfTPbxFBNyemzinXt9n9X6JLBHdm7rgLnf1?cluster=devnet) |

---

## Reproducible Build & OtterSec Verification

This workspace uses pinned dependencies (`Cargo.lock`), `[workspace.metadata.cli] solana = "4.1.2"`, and `sBPFv3` (`--arch v3`).

```bash
# 1. Install solana-verify
cargo install solana-verify --locked

# 2. Build deterministically in Docker (do NOT run `anchor build` afterwards)
solana-verify build --arch v3 --library-name sol_calls

# 3. Upgrade existing Devnet program in place (same Program ID)
solana program deploy -u devnet target/deploy/sol_calls.so \
  --program-id o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS \
  --upgrade-authority ~/.config/solana/id.json

# 4. Write verification PDA on-chain & submit OtterSec remote verification job
solana-verify verify-from-repo -u devnet \
  --program-id o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS \
  https://github.com/kaicrypt00/sol-calls-contract \
  --library-name sol_calls \
  --arch v3

solana-verify remote submit-job -u devnet \
  --program-id o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS \
  --uploader $(solana address)

# 5. Confirm on-chain hash matches local reproducible binary
solana-verify get-program-hash -u devnet o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS
solana-verify get-executable-hash target/deploy/sol_calls.so

# 6. Inspect embedded on-chain security.txt
query-security-txt -u devnet o287gUCYmFxrRtaroEqoj2iEg9ZLJHKqfbtU6WSuRWS
```

Automated GitHub Actions workflows in [`.github/workflows/`](./.github/workflows) also run deterministic `solana-verify` builds and Devnet upgrades/verification directly in CI.
