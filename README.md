# Stellar Payments Demo

An interactive demo of money moving on the Stellar network: send, swap, and cash out.

## About

This repo is the Stellar Payments Demo website — an interactive demo of money moving on Stellar: create a testnet wallet in the browser, send a real testnet payment, try a path-payment swap, and walk through an anchor cash-out step by step.

<img src="assets/logo.jpg" alt="Northlight logo" width="200">

Built by Northlight.

## What it does

- Create and Friendbot-fund a real Stellar testnet wallet in the browser
- Send a real testnet payment via the Stellar SDK (with automatic Create Account for brand-new destinations)
- Path-payment swap demo with a slippage calculator
- Step-by-step anchor cash-out walkthrough with a fee calculator
- Live panel showing the latest ledger and recent transactions from Horizon testnet, with links to Stellar Expert for verification
- Stellar-vs-wire comparison and a how-a-payment-travels explainer

When Horizon, Friendbot, or the SDK CDN are unreachable, the demo falls back to a clearly-labeled simulation mode.

## Deploy

This site is a single static file, so any static host works — no build step, no server.

### GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/payments-demo/`.

### Vercel (free)

Import this repo at [vercel.com/new](https://vercel.com/new) — no framework preset or build command needed. Vercel gives it a live URL automatically.

### Netlify (free)

Drag the repo folder onto [app.netlify.com/drop](https://app.netlify.com/drop), or import the repo — no build command needed.

## Run it locally

Open `index.html` in any modern browser, or serve it with:

```bash
git clone https://github.com/silver257-web/payments-demo.git
cd payments-demo
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser. The live features (testnet wallet, real payments, live ledger panel) need an internet connection.

## Contracts (Rust)

The `contracts/` directory holds the source for an EscrowedPayment Soroban
contract (`payments-escrow`): a sender funds a payment in a Stellar token
for a recipient with a release time. The recipient can claim it only at or
after the release time (`release`); the sender can take it back only before
that time (`refund`). Funds move with real token transfers, and every
payment emits created / released / refunded events.

Run the tests with:

```bash
cd contracts && cargo test
```

The contract is included as source only and is **not yet deployed** — there
is no contract address for it anywhere in this repo.

## Environment

Copy `.env.example` to `.env` and fill in the values (network, Horizon and
Soroban RPC URLs, and `CONTRACT_ID` once the contract is deployed). `.env`
is gitignored and must never be committed.

## Part of the Stellar Soroban Hub set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo (this repo)
