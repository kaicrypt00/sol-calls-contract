# Sol Calls v1.0 — Solana Devnet Deployment Guide

This repository contains the `sol_calls` Anchor smart contract (`anchor-lang = 1.2.1`) targeting **Solana Devnet** with `--arch v3` (`sBPFv3`).

---

## 1. Create the Treasury Devnet USDC Pocket (ATA)

1. Open `https://faucet.circle.com`.
2. Select **USDC** and **Solana Devnet**.
3. Paste the Treasury address:
   `3zkSdoKJtADN3wiUD8CaeMEBAL3AooRVcXBf96FkV4Hf`
4. Request Devnet USDC. Receiving USDC creates the Treasury's Devnet USDC ATA.

---

## 2. Deploy to Devnet via GitHub Actions (100% Browser)

1. Open your GitHub repository **Settings → Secrets and variables → Actions → New repository secret** and add two secrets:
   - `SOLANA_RPC_URL`: your Devnet RPC URL (e.g. Helius Devnet endpoint)
   - `SOLANA_DEPLOYER_KEYPAIR`: the JSON array of your funded Devnet deployer keypair (`[...]` with ~4+ Devnet SOL)
2. Go to the **Actions** tab → select **Deploy Sol Calls to Devnet** → click **Run workflow**.
3. When it finishes:
   - Copy the **Program ID** printed in the job summary.
   - Download the `sol-calls-devnet-deploy` artifact (`sol_calls.json` IDL).
   - *(Recommended)* Once deployed, run:
     `solana program set-upgrade-authority <PROGRAM_ID> --new-upgrade-authority 5Y3oURmW3GnW4sLGyeLjv2egxU6r4hG4Ah61YscmETaZ`

---

## 3. One-Time `initialize` Call

Call `initialize(treasury, resolver)` once from **`ADMIN_ONE`** (`5Y3oURmW3GnW4sLGyeLjv2egxU6r4hG4Ah61YscmETaZ`) or **`ADMIN_TWO`** (`5ejJ5qRgE3Di4yw6ARKNW7hhJ1qKtvvJdjD69x5eYEqm`):

- **Arguments:**
  - `treasury`: `3zkSdoKJtADN3wiUD8CaeMEBAL3AooRVcXBf96FkV4Hf`
  - `resolver`: `4VApmXs1ndfTPbxFBNyemzinXt9n9X6JLBHdm7rgLnf1`
- **Accounts:**
  - `admin`: connected `ADMIN_ONE` or `ADMIN_TWO` wallet
  - `usdcMint`: `4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU` (Devnet USDC)
  - `config` PDA: `["config"]`
  - `vaultAuthority` PDA: `["vault"]`
  - `vaultUsdc`: ATA of (`vaultAuthority`, `usdcMint`)
  - `tokenProgram`: `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`
  - `associatedTokenProgram`: `ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL`
  - `systemProgram`: `11111111111111111111111111111111`

---

## 4. Alternative: Browser GitHub Codespaces

Open **Code → Codespaces → Create codespace on main** in GitHub, install Solana CLI (`v4.1.2`) + Anchor (`1.2.1`), run `anchor keys sync && anchor build --arch v3`, and run `solana program deploy target/deploy/sol_calls.so --program-id target/deploy/sol_calls-keypair.json --url <DEVNET_RPC_URL>`.
