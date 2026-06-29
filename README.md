# Solana Jupiter Arbitrage Bot

![Rust](https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white)
![Solana](https://img.shields.io/badge/Solana-9945FF?style=flat&logo=solana&logoColor=white)

A high-performance Solana arbitrage bot written in Rust. It scans multi-leg routes across Jupiter-aggregated DEX liquidity, simulates each opportunity off-chain before risking capital, and executes profitable trades atomically through Jito bundles — built around low-latency data from Yellowstone gRPC.

## Overview

The bot continuously monitors on-chain liquidity and looks for price discrepancies that can be captured across a closed loop of swaps (e.g. a 3-leg route that starts and ends in the same token). Before sending anything on-chain, every candidate route is simulated and cost-adjusted, so only opportunities that clear a configurable net-profit floor are executed. Execution is bundled and tip-escalated to survive a competitive MEV environment.

## How it works

The pipeline runs in four stages:

1. **Ingest** — Streams real-time account and pool updates over Yellowstone gRPC (Geyser) for minimal latency versus polling RPC.
2. **Scan & score** — Builds candidate multi-leg routes across Jupiter-aggregated pools and scores each for potential profit.
3. **Simulate** — Replays each swap leg off-chain, applies a slippage model, and deducts fee and tip costs. Routes that don't clear the configured net-profit floor are discarded.
4. **Execute** — Packages the forward swap, backward swap, and Jito tip into a single atomic bundle, with a priority fee and Compute Unit budget tuned per route.

## Features

- **Multi-venue route scanning** — 3-leg route discovery across Jupiter-aggregated DEX pools.
- **Off-chain profit estimation** — Each leg is simulated and cost-adjusted (fees + tip) before execution; only bundles above a net-profit floor are submitted.
- **Priority-fee oracle** — Reads recent on-chain fee percentiles (p75) and auto-adjusts bids based on congestion and margin thresholds.
- **Dynamic Compute Unit budgeting** — Profiles per-route CU requirements and sets exact `ComputeBudget` limits to reduce fee overpay while maximizing inclusion. Address Lookup Table (ALT) creations are batched to stay within per-transaction CU caps.
- **Atomic execution via Jito** — Forward swap, backward swap, and tip submitted as one bundle, eliminating sandwich exposure on profitable routes.
- **MEV defense** — Monitors competing bundles and applies a tip-escalation strategy to outbid adversaries while staying above profitability thresholds.

## Tech stack

```
language     Rust
chain        Solana
routing      Jupiter API v6
execution    Jito (block-engine bundles)
data         Yellowstone gRPC (Geyser)
```

## Getting started

> ⚠️ Verify the steps below against your actual code before publishing — env var names, commands, and config keys should match what the repo really uses.

### Prerequisites

- Rust toolchain (stable) — install via [rustup](https://rustup.rs/)
- A Solana RPC endpoint with Yellowstone gRPC access
- A Jito block-engine endpoint
- A funded Solana wallet keypair

### Installation

```bash
git clone https://github.com/jenish-25/solana-Jupiter-Arb-bot.git
cd solana-Jupiter-Arb-bot
cargo build --release
```

### Configuration

Create a `.env` file (or adjust to however your code loads config):

```bash
RPC_URL=                 # your Solana RPC endpoint
GRPC_ENDPOINT=           # Yellowstone gRPC endpoint
JITO_BLOCK_ENGINE_URL=   # Jito block-engine URL
WALLET_KEYPAIR_PATH=     # path to your wallet keypair
MIN_NET_PROFIT=          # net-profit floor below which routes are skipped
```

### Running

```bash
cargo run --release
```

## Configuration notes

A few tuning parameters worth surfacing (defaults based on testing — adjust to your conditions):

- **CU budget** — simulated usage plus a safety buffer, to avoid both overpay and inclusion failures.
- **Priority fee** — set around the p75 recent-fee percentile to balance landing rate against cost.
- **Net-profit floor** — minimum expected profit (after fees and tip) required to submit a bundle.

## Disclaimer

This software interacts with live markets and can lose funds. It is provided for research and educational purposes. Run it at your own risk, test on devnet first, and never deploy with capital you can't afford to lose.
