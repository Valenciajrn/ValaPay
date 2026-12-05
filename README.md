# Stellar Payments Demo

An interactive demo of money moving on the Stellar network: send, swap, and cash out.

## What it does

- Create and Friendbot-fund a real Stellar testnet wallet in the browser
- Send a real testnet payment via the Stellar SDK (with automatic Create Account for brand-new destinations)
- Path-payment swap demo with a slippage calculator
- Step-by-step anchor cash-out walkthrough with a fee calculator
- Live panel showing the latest ledger and recent transactions from Horizon testnet, with links to Stellar Expert for verification
- Stellar-vs-wire comparison and a how-a-payment-travels explainer

When Horizon, Friendbot, or the SDK CDN are unreachable, the demo falls back to a clearly-labeled simulation mode.

## Setup

### View the site

Open `index.html` in any modern browser — no build step, no install. The live features (testnet wallet, real payments, live ledger panel) need an internet connection.

### Host it with GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/stellar-payments-demo/`.

### Run it locally

```bash
git clone https://github.com/silver257-web/stellar-payments-demo.git
cd stellar-payments-demo
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Part of the Stellar Soroban Hub set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo (this repo)
