# Phemex Balance Checker — Requirements Document

## 1. Overview

A CLI application that retrieves account balances from the [Phemex](https://phemex.com) cryptocurrency exchange across all account types. It authenticates via HMAC-SHA256 signed requests using the user's API key and secret.

## 2. Functional Requirements

### 2.1 Supported Account Types

| # | Account Type | API Endpoint | Description |
|---|--------------|-------------|-------------|
| 1 | **Spot** | `GET /spot/wallets` | Spot wallet balances per currency |
| 2 | **COIN-M Perpetual** | `GET /accounts/accountPositions?currency={cur}` | BTC/ETH margined futures accounts + open positions |
| 3 | **USDⓈ-M Perpetual** | `GET /g-accounts/accountPositions?currency={cur}` | USDT margined futures accounts + open positions |
| 4 | **Unified Account** | `GET /uta-biz/assets?currency={cur}` | Multi-asset unified collateral account balances |

### 2.2 CLI Interface

| Flag | Env Variable | Default | Description |
|------|-------------|---------|-------------|
| `-a, --account` | — | `all` | Account type: `all`, `spot`, `contract`, `usdm`, `unified` |
| `-c, --currency` | — | — | Currency override (e.g. BTC, ETH, USDT) |
| `--json` | — | `false` | Output raw JSON instead of formatted table |
| `--testnet` | `PHEMEX_TESTNET` | `false` | Use testnet API (`https://testnet-api.phemex.com`) |
| `--api-key` | `PHEMEX_API_KEY` | — | Phemex API key (required) |
| `--api-secret` | `PHEMEX_API_SECRET` | — | Phemex API secret (required) |

Credentials are loaded from environment variables or a `.env` file (via `dotenvy`).

### 2.3 Output

- **Default (table)**: Human-readable formatted sections per account type, filtered to non-zero balances. Open positions listed with size, entry price, and unrealised PnL.
- **JSON** (`--json`): Raw `serde_json::to_string_pretty` output of the deserialised response data.

### 2.4 Behaviour

- Gracefully skips unsupported currencies per account type with a `[warn]` message.
- Shows "No balances found." when all balances are zero.
- Exits with a non-zero code and an error message on HTTP failure, API error, or auth failure.

## 3. Non-Functional Requirements

| # | Requirement | Target |
|---|-------------|--------|
| 1 | Language | Rust 2021 edition |
| 2 | HTTP timeout | 30 seconds per request |
| 3 | Request expiry | `now + 60 seconds` (Unix epoch seconds) |
| 4 | Auth algorithm | HMAC-SHA256, signature = `HMacSha256(path + queryString + expiry + body)` |
| 5 | API secret encoding | Base64 **standard** (no padding), decoded before HMAC signing |
| 6 | Rate-limit awareness | Client does not implement back-off; relies on user staying within 500 req/min (contract) / 100 req/min (others) |
| 7 | Binary size | Release build typical ~8 MB |

## 4. Architecture

### 4.1 Dependency Graph

```
main.rs  ───>  lib.rs  ───>  client.rs
                          └──>  models.rs
```

- **`main.rs`** — CLI arg parsing (`clap`), dispatch, display formatting.
- **`lib.rs`** — Crate root, re-exports `client` and `models`.
- **`client.rs`** — `PhemexClient` struct, HMAC signing, HTTP GET wrapper, typed endpoint methods.
- **`models.rs`** — Serde structs matching Phemex API JSON responses, helper functions (`value_scale`, `fmt_val`).

### 4.2 External Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `clap` | 4 | CLI argument parsing (derive API) |
| `reqwest` | 0.12 (blocking) | HTTP client |
| `hmac` / `sha2` | 0.12 / 0.10 | HMAC-SHA256 signing |
| `hex` | 0.4 | Hex-encode signature bytes |
| `base64` | 0.22 | Decode API secret (STANDARD_NO_PAD) |
| `serde` / `serde_json` | 1 | JSON deserialisation/serialisation |
| `dotenvy` | 0.15 | Load `.env` file |
| `anyhow` | 1 | Error handling |

## 5. API Authentication

Every request requires three HTTP headers:

```http
x-phemex-access-token: <API_KEY>
x-phemex-request-expiry: <unix_epoch_seconds + 60>
x-phemex-request-signature: <hex(HMAC-SHA256(signing_string))>
```

**Signing string** (no separators between components):
```
signing_string = path + queryString + expiry + body
```

**Secret pre-processing** (Phemex-specific):
```
apiSecret = Base64::standard::decode(API_SECRET)
signature = HmacSha256::new_from_slice(apiSecret).update(signing_string)
```

## 6. API Response Models

### 6.1 Generic Wrapper

```json
{ "code": 0, "msg": "", "data": { … } }
```

`code != 0` indicates an error; `msg` provides the description.

### 6.2 Spot Wallet (`/spot/wallets`)

- `data` is a JSON **array** of wallet objects.
- Balances use scaled `Ev` (integer) fields.
- `value_scale`: BTC/ETH → 100,000,000; others → 10,000.

### 6.3 COIN-M Contract (`/accounts/accountPositions`)

- `data` is an object: `{ "account": {…}, "positions": […] }`.
- `accountBalanceEv` / `totalUsedBalanceEv` are scaled integers.
- Position fields use `Ep` (price), `Er` (ratio), `Ev` (value) scaled suffixes.

### 6.4 USDⓈ-M Contract (`/g-accounts/accountPositions`)

- Same shape as COIN-M (`account` + `positions`).
- Fields use `Rv` (real-value string) and `Rr` (real-ratio string) instead of `Ev`/`Er`.
- `status` and `userMode` are integers.

### 6.5 Unified Account (`/uta-biz/assets`)

- `data` is a **flat object** (not wrapped in `{assets: […]}`).
- Fields use `Rv` (real-value string) suffixes.
- Fields: `balanceRv`, `totalBonusRv`, `borrowedRv`, `interestRv`, `frozenBalanceAsCollateralRv`.

## 7. Development & Build

```bash
# Build (debug)
cargo build

# Build (release)
cargo build --release

# Check (fast)
cargo check

# Run
cargo run -- --api-key <KEY> --api-secret <SECRET>
```

## 8. Future Enhancements (Out of Scope for v1)

- [ ] WebSocket streaming balance updates (AOP / RAS channels)
- [ ] Transfer history and deposit/withdraw queries
- [ ] Multi-account / sub-account support
- [ ] CSV export (`--csv`)
- [ ] Watch mode (`--watch`) with periodic refresh
- [ ] Colourised terminal output
