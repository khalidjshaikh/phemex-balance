// Fields use camelCase to match Phemex API response format
#![allow(non_snake_case)]

use serde::{Deserialize, Serialize};

// ── Generic API response wrapper ──

#[derive(Debug, Deserialize, Serialize)]
pub struct ApiResponse<T> {
    pub code: i64,
    pub msg: Option<String>,
    pub data: Option<T>,
}

// ── Spot wallet balance ──

#[derive(Debug, Deserialize, Serialize)]
pub struct SpotWallet {
    pub currency: String,
    #[serde(rename = "balanceEv")]
    pub balance_ev: i64,
    #[serde(rename = "lockedTradingBalanceEv")]
    pub locked_trading_balance_ev: i64,
    #[serde(rename = "lockedWithdrawEv")]
    pub locked_withdraw_ev: i64,
}

impl SpotWallet {
    pub fn available_balance(&self) -> f64 {
        let free_ev = self.balance_ev - self.locked_trading_balance_ev - self.locked_withdraw_ev;
        free_ev as f64 / value_scale(&self.currency)
    }
    pub fn total_balance(&self) -> f64 {
        self.balance_ev as f64 / value_scale(&self.currency)
    }
    pub fn locked_trading(&self) -> f64 {
        self.locked_trading_balance_ev as f64 / value_scale(&self.currency)
    }
    pub fn locked_withdraw(&self) -> f64 {
        self.locked_withdraw_ev as f64 / value_scale(&self.currency)
    }
}

// ── COIN-M Contract: response wraps account + positions ──

#[derive(Debug, Deserialize, Serialize)]
pub struct ContractResponse {
    pub account: ContractAccount,
    pub positions: Vec<ContractPosition>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ContractAccount {
    #[serde(rename = "userID")]
    pub user_id: i64,
    #[serde(rename = "accountId")]
    pub account_id: i64,
    pub currency: String,
    #[serde(rename = "accountBalanceEv")]
    pub account_balance_ev: i64,
    #[serde(rename = "totalUsedBalanceEv")]
    pub total_used_balance_ev: i64,
    #[serde(rename = "bonusBalanceEv")]
    pub bonus_balance_ev: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ContractPosition {
    pub symbol: String,
    pub currency: String,
    pub side: String,
    #[serde(rename = "positionStatus")]
    pub position_status: String,
    pub size: i64,
    #[serde(rename = "avgEntryPriceEp")]
    pub avg_entry_price_ep: i64,
    #[serde(rename = "avgEntryPrice")]
    pub avg_entry_price: f64,
    #[serde(rename = "leverageEr")]
    pub leverage_er: i64,
    pub leverage: f64,
    #[serde(rename = "posCostEv")]
    pub pos_cost_ev: Option<i64>,
    #[serde(rename = "positionMarginEv")]
    pub position_margin_ev: Option<i64>,
    #[serde(rename = "unrealisedPnlEv")]
    pub unrealised_pnl_ev: Option<i64>,
    pub unrealisedPnl: Option<f64>,
    #[serde(rename = "markPriceEp")]
    pub mark_price_ep: Option<i64>,
    pub markPrice: Option<f64>,
}

// ── USDⓈ-M Perpetual: response wraps account + positions ──
//    Uses Rv (real value) string fields instead of Ev (scaled int) fields.

#[derive(Debug, Deserialize, Serialize)]
pub struct UsdmResponse {
    pub account: UsdmAccount,
    pub positions: Vec<UsdmPosition>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UsdmAccount {
    #[serde(rename = "userID")]
    pub user_id: i64,
    #[serde(rename = "accountId")]
    pub account_id: i64,
    pub currency: String,
    #[serde(rename = "accountBalanceRv")]
    pub account_balance_rv: Option<String>,
    #[serde(rename = "totalUsedBalanceRv")]
    pub total_used_balance_rv: Option<String>,
    #[serde(rename = "bonusBalanceRv")]
    pub bonus_balance_rv: Option<String>,
    pub status: Option<i64>,
    #[serde(rename = "userMode")]
    pub user_mode: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UsdmPosition {
    pub symbol: String,
    pub currency: String,
    pub side: String,
    #[serde(rename = "positionStatus")]
    pub position_status: String,
    #[serde(rename = "posMode")]
    pub pos_mode: Option<String>,
    #[serde(rename = "posSide")]
    pub pos_side: Option<String>,
    #[serde(rename = "size")]
    pub size: String,
    #[serde(rename = "avgEntryPriceRp")]
    pub avg_entry_price_rp: Option<String>,
    pub avgEntryPrice: Option<String>,
    #[serde(rename = "leverageRr")]
    pub leverage_rr: Option<String>,
    #[serde(rename = "positionMarginRv")]
    pub position_margin_rv: Option<String>,
    #[serde(rename = "unrealisedPnlRv")]
    pub unrealised_pnl_rv: Option<String>,
    pub markPrice: Option<f64>,
    #[serde(rename = "markPriceRp")]
    pub mark_price_rp: Option<String>,
}

// ── Unified account asset ──
//    Response is a flat object (not wrapped in { "assets": [...] })

#[derive(Debug, Deserialize, Serialize)]
pub struct UnifiedAsset {
    pub currency: String,
    #[serde(rename = "balanceRv")]
    pub balance_rv: Option<String>,
    #[serde(rename = "totalBonusRv")]
    pub total_bonus_rv: Option<String>,
    #[serde(rename = "borrowedRv")]
    pub borrowed_rv: Option<String>,
    #[serde(rename = "interestRv")]
    pub interest_rv: Option<String>,
    #[serde(rename = "frozenBalanceAsCollateralRv")]
    pub frozen_balance_as_collateral_rv: Option<String>,
    // Fields from legacy model kept for compatibility
    pub equity: Option<f64>,
    #[serde(rename = "equityEv")]
    pub equity_ev: Option<i64>,
    pub walletBalance: Option<f64>,
    #[serde(rename = "walletBalanceEv")]
    pub wallet_balance_ev: Option<i64>,
    pub usedBalance: Option<f64>,
    #[serde(rename = "usedBalanceEv")]
    pub used_balance_ev: Option<i64>,
    pub availableBalance: Option<f64>,
    #[serde(rename = "availableBalanceEv")]
    pub available_balance_ev: Option<i64>,
    pub unrealisedPnl: Option<f64>,
    #[serde(rename = "unrealisedPnlEv")]
    pub unrealised_pnl_ev: Option<i64>,
}

impl UnifiedAsset {
    /// Parse balance_rv string to f64, or fall back to 0.
    pub fn balance(&self) -> f64 {
        self.balance_rv
            .as_ref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0)
    }
    pub fn frozen_collateral(&self) -> f64 {
        self.frozen_balance_as_collateral_rv
            .as_ref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0)
    }
    pub fn borrowed(&self) -> f64 {
        self.borrowed_rv
            .as_ref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0.0)
    }
}

// ── Helpers ──

pub fn value_scale(currency: &str) -> f64 {
    match currency {
        "BTC" => 100_000_000.0,
        "ETH" => 100_000_000.0,
        _ => 10_000.0,
    }
}

pub fn fmt_val(val: f64, _currency: &str) -> String {
    if val.abs() < 0.0001 {
        format!("{:.8}", val)
    } else if val.abs() < 1.0 {
        format!("{:.6}", val)
    } else if val.abs() < 1000.0 {
        format!("{:.4}", val)
    } else {
        format!("{:.2}", val)
    }
}
