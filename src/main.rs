use anyhow::Result;
use clap::Parser;

use phemex_balance::models;

#[derive(Parser, Debug)]
#[command(name = "phemex-balance", version, about = "Retrieve account balances from Phemex exchange", long_about = "Supports Spot, COIN-M Perpetual, USDⓈ-M Perpetual, and Unified trading accounts.\nAPI credentials: PHEMEX_API_KEY + PHEMEX_API_SECRET env vars, or .env file.")]
struct Cli {
    /// Account type to query
    #[arg(short, long, default_value = "all", value_parser = clap::builder::PossibleValuesParser::new(&["all", "spot", "contract", "usdm", "unified"]))]
    account: String,

    /// Currency override (e.g. BTC, ETH, USDT)
    #[arg(short, long)]
    currency: Option<String>,

    /// Show raw JSON output
    #[arg(long)]
    json: bool,

    /// Use testnet API
    #[arg(long, env = "PHEMEX_TESTNET")]
    testnet: bool,

    /// Phemex API key
    #[arg(long, env = "PHEMEX_API_KEY")]
    api_key: String,

    /// Phemex API secret
    #[arg(long, env = "PHEMEX_API_SECRET")]
    api_secret: String,
}

fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    let cli = Cli::parse();

    let client = phemex_balance::client::PhemexClient::new(
        &cli.api_key,
        &cli.api_secret,
        cli.testnet,
    )?;

    let at = cli.account.to_lowercase();
    let mut printed = false;

    // ── Spot ──
    if at == "spot" || at == "all" {
        printed = true;
        let wallets = client.spot_wallets()?;
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&wallets)?);
        } else {
            print_spot(&wallets);
        }
    }

    // ── COIN-M ──
    if at == "contract" || at == "all" {
        if printed { println!(); }
        printed = true;
        let results = if let Some(c) = &cli.currency {
            vec![client.contract_account(c)?]
        } else {
            client.contract_accounts()?
        };
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&results)?);
        } else {
            print_contract(&results);
        }
    }

    // ── USDⓈ-M ──
    if at == "usdm" || at == "all" {
        if printed { println!(); }
        printed = true;
        let results = if let Some(c) = &cli.currency {
            vec![client.usdm_account(c)?]
        } else {
            client.usdm_accounts()?
        };
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&results)?);
        } else {
            print_usdm(&results);
        }
    }

    // ── Unified ──
    if at == "unified" || at == "all" {
        if printed { println!(); }
        let results = if let Some(c) = &cli.currency {
            vec![client.unified_asset(c)?]
        } else {
            client.unified_all_assets()?
        };
        if cli.json {
            println!("{}", serde_json::to_string_pretty(&results)?);
        } else {
            print_unified(&results);
        }
    }

    Ok(())
}

// ── Print helpers ────────────────────────────────────────────

fn print_spot(wallets: &[models::SpotWallet]) {
    println!("── Spot Wallets ──");
    let nz: Vec<_> = wallets.iter().filter(|w| w.balance_ev != 0).collect();
    if nz.is_empty() {
        println!("  No balances found.");
        return;
    }
    for w in &nz {
        println!(
            "  {:<6}  Total: {:<14}  Available: {:<14}  Locked: {}",
            w.currency,
            models::fmt_val(w.total_balance(), &w.currency),
            models::fmt_val(w.available_balance(), &w.currency),
            models::fmt_val(
                (w.locked_trading_balance_ev + w.locked_withdraw_ev) as f64
                    / models::value_scale(&w.currency),
                &w.currency,
            ),
        );
    }
}

fn print_contract(results: &[models::ContractResponse]) {
    println!("── COIN-M Contract Accounts ──");
    if results.is_empty() {
        println!("  No accounts found.");
        return;
    }
    for r in results {
        let a = &r.account;
        let bal = a.account_balance_ev as f64 / models::value_scale(&a.currency);
        let used = a.total_used_balance_ev as f64 / models::value_scale(&a.currency);
        println!(
            "  {:<6}  Balance: {:<14}  Used: {:<14}",
            a.currency,
            models::fmt_val(bal, &a.currency),
            models::fmt_val(used, &a.currency),
        );
        let open: Vec<_> = r.positions.iter().filter(|p| p.size != 0).collect();
        if open.is_empty() {
            println!("    No open positions.");
        } else {
            for p in &open {
                println!(
                    "    ├─ {:<12}  Size: {:<6}  Entry: {:<14}  PnL: {}",
                    p.symbol,
                    p.size,
                    models::fmt_val(p.avg_entry_price, ""),
                    models::fmt_val(p.unrealisedPnl.unwrap_or(0.0), &a.currency),
                );
            }
        }
    }
}

fn print_usdm(results: &[models::UsdmResponse]) {
    println!("── USDⓈ-M Perpetual Accounts ──");
    if results.is_empty() {
        println!("  No accounts found.");
        return;
    }
    for r in results {
        let a = &r.account;
        let bal = parse_rv(&a.account_balance_rv);
        let used = parse_rv(&a.total_used_balance_rv);
        println!(
            "  {:<6}  Balance: {:<14}  Used: {:<14}",
            a.currency,
            models::fmt_val(bal, &a.currency),
            models::fmt_val(used, &a.currency),
        );
        let open: Vec<_> = r.positions.iter().filter(|p| p.size != "0").collect();
        if open.is_empty() {
            println!("    No open positions.");
        } else {
            for p in &open {
                let entry = parse_rv(&p.avgEntryPrice);
                let pnl = parse_rv(&p.unrealised_pnl_rv);
                println!(
                    "    ├─ {:<12}  Size: {:<6}  Entry: {:<14}  PnL: {}",
                    p.symbol,
                    p.size,
                    models::fmt_val(entry, ""),
                    models::fmt_val(pnl, &a.currency),
                );
            }
        }
    }
}

fn print_unified(assets: &[models::UnifiedAsset]) {
    println!("── Unified Account Assets ──");
    let nz: Vec<_> = assets.iter().filter(|a| a.balance() > 0.0 || a.borrowed() > 0.0).collect();
    if nz.is_empty() {
        println!("  No assets found.");
        return;
    }
    for a in &nz {
        println!(
            "  {:<6}  Balance: {:<14}  Frozen Collateral: {:<14}  Borrowed: {}",
            a.currency,
            models::fmt_val(a.balance(), &a.currency),
            models::fmt_val(a.frozen_collateral(), &a.currency),
            models::fmt_val(a.borrowed(), &a.currency),
        );
    }
}

fn parse_rv(s: &Option<String>) -> f64 {
    s.as_ref().and_then(|v| v.parse().ok()).unwrap_or(0.0)
}
