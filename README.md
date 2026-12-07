# Stellar Payments Demo

Watch money move on Stellar — for real. Create a testnet wallet in your browser, send a genuine testnet payment, try a path-payment swap, and walk through cashing out at an anchor, step by step.

## About

The Stellar Payments Demo is a hands-on tour of payments on Stellar, using the real testnet all the way through. You create a wallet in the browser and Friendbot funds it; you send a real testnet payment through the Stellar SDK (with automatic Create Account for brand-new destinations); you try a path-payment swap with a slippage calculator; and you walk through an anchor cash-out with a fee calculator. A live panel shows the latest ledger and recent transactions from Horizon testnet, with links to Stellar Expert so every payment can be checked. If Horizon, Friendbot, or the SDK CDN can't be reached, the page says so plainly — nothing is faked or simulated. The escrow half of the story is the `payments-escrow` contract: a sender funds a payment for a recipient with a release time, the recipient claims it only at or after that time, and the sender can take it back only before it. The contract is in this repo as source code; it has not been deployed, so there is no contract address yet.

<img src="frontend/assets/logo.jpg" alt="Northlight logo" width="200">

Built by Northlight.

## What it does

- Create and Friendbot-fund a real Stellar testnet wallet in the browser
- Send a real testnet payment via the Stellar SDK (with automatic Create Account for brand-new destinations)
- Path-payment swap demo with a slippage calculator
- Step-by-step anchor cash-out walkthrough with a fee calculator
- Live panel showing the latest ledger and recent transactions from Horizon testnet, with links to Stellar Expert for verification
- Stellar-vs-wire comparison and a how-a-payment-travels explainer

When Horizon, Friendbot, or the SDK CDN are unreachable, the demo shows an error and stops — nothing is faked or simulated.

## Layout

- `frontend/` — the website: `index.html`, `css/style.css`, `js/main.js`, `assets/logo.jpg`, `assets/logo-header.jpg`
- `contracts/` — the Soroban EscrowedPayment contract (`payments-escrow`, soroban-sdk 30.0.0)
- `.env.example` — public config template; copy it to `.env` and never commit the real one
- `README.md` — this file

## Deploy

The site is a static site — no build step, no server — and the files a host needs are all in `frontend/`:

- **GitHub Pages:** the branch picker only offers the repo root or `/docs`, so use the Static HTML workflow instead — Pages → Build and deployment → GitHub Actions → Static HTML — and set the workflow's upload path to `frontend/`. The site then lives at `https://silver257-web.github.io/payments-demo/`.
- **Vercel:** import the repo at [vercel.com/new](https://vercel.com/new) and set the Root Directory to `frontend/`. No framework preset or build command needed.
- **Netlify:** set the Publish directory to `frontend/`, or drag the `frontend/` folder onto [app.netlify.com/drop](https://app.netlify.com/drop).

## Run it locally

```bash
git clone https://github.com/silver257-web/payments-demo.git
cd payments-demo/frontend
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser. The live features (testnet wallet, real payments, live ledger panel) need an internet connection.

## Contracts (Rust)

The `contracts/` directory holds the source for an EscrowedPayment Soroban contract (`payments-escrow`): a sender funds a payment in a Stellar token for a recipient with a release time. The recipient can claim it only at or after the release time (`release`); the sender can take it back only before that time (`refund`). Funds move with real token transfers, and every payment emits created / released / refunded events.

Run the tests with:

```bash
cd contracts && cargo test
stellar contract build    # WASM build (wasm32v1-none)
```

The contract is included as source only and is **not yet deployed** — there is no contract address for it anywhere in this repo.

## Environment

Copy `.env.example` to `.env` and fill in the values (network, Horizon and Soroban RPC URLs, and `CONTRACT_ID` once the contract is deployed). `.env` is gitignored and must never be committed.

## Part of the Stellar Soroban set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo (this repo)
- Heirloom
- Stub
- Stronghold
- Raincover
- Encore
- Mutual
