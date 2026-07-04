use crate::models::*;
use anyhow::{Context, Result};
use base64::Engine;
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

/// Phemex API client for retrieving account balances.
pub struct PhemexClient {
    api_key: String,
    api_secret: Vec<u8>,
    base_url: String,
    client: reqwest::blocking::Client,
}

impl PhemexClient {
    pub fn new(api_key: &str, api_secret: &str, testnet: bool) -> Result<Self> {
        let decoded_secret = base64::engine::general_purpose::STANDARD_NO_PAD
            .decode(api_secret)
            .context("API secret is not valid Base64")?;

        let base_url = if testnet {
            "https://testnet-api.phemex.com".to_string()
        } else {
            "https://api.phemex.com".to_string()
        };

        Ok(Self {
            api_key: api_key.to_string(),
            api_secret: decoded_secret,
            base_url,
            client: reqwest::blocking::Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .build()?,
        })
    }

    fn sign(&self, path: &str, query: &str, expiry: u64, body: &str) -> String {
        let message = format!("{}{}{}{}", path, query, expiry, body);
        let mut mac = HmacSha256::new_from_slice(&self.api_secret)
            .expect("HMAC key length is valid");
        mac.update(message.as_bytes());
        let result = mac.finalize();
        hex::encode(result.into_bytes())
    }

    fn expiry() -> u64 {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time before epoch");
        now.as_secs() + 60
    }

    fn get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &str,
    ) -> Result<ApiResponse<T>> {
        let expiry = Self::expiry();
        let signature = self.sign(path, query, expiry, "");

        let url = if query.is_empty() {
            format!("{}{}", self.base_url, path)
        } else {
            format!("{}{}?{}", self.base_url, path, query)
        };

        let resp = self
            .client
            .get(&url)
            .header("x-phemex-access-token", &self.api_key)
            .header("x-phemex-request-expiry", expiry.to_string())
            .header("x-phemex-request-signature", &signature)
            .send()
            .context("HTTP request failed")?;

        let status = resp.status();
        let text = resp.text().context("Failed to read response body")?;

        if !status.is_success() {
            anyhow::bail!(
                "HTTP {} — {} — Response: {}",
                status.as_u16(),
                status.canonical_reason().unwrap_or("Unknown"),
                text
            );
        }

        let api_resp: ApiResponse<T> =
            serde_json::from_str(&text).context("Failed to parse JSON response")?;

        if api_resp.code != 0 {
            anyhow::bail!(
                "API error {}: {}",
                api_resp.code,
                api_resp.msg.as_deref().unwrap_or("unknown error")
            );
        }

        Ok(api_resp)
    }

    // ── Spot Wallets ──────────────────────────────────────────

    pub fn spot_wallets(&self) -> Result<Vec<SpotWallet>> {
        let resp: ApiResponse<Vec<SpotWallet>> = self.get("/spot/wallets", "")?;
        Ok(resp.data.unwrap_or_default())
    }

    // ── COIN-M Perpetual ──────────────────────────────────────

    pub fn contract_account(&self, currency: &str) -> Result<ContractResponse> {
        let query = format!("currency={}", currency);
        let resp: ApiResponse<ContractResponse> =
            self.get("/accounts/accountPositions", &query)?;
        resp.data.context("No data returned for contract account")
    }

    pub fn contract_accounts(&self) -> Result<Vec<ContractResponse>> {
        let currencies = ["BTC", "ETH"];
        let mut accounts = Vec::new();
        for cur in currencies {
            match self.contract_account(cur) {
                Ok(acc) => accounts.push(acc),
                Err(e) => {
                    eprintln!("[warn] {} contract: {}", cur, e);
                }
            }
        }
        Ok(accounts)
    }

    // ── USDⓈ-M Perpetual ─────────────────────────────────────

    pub fn usdm_account(&self, currency: &str) -> Result<UsdmResponse> {
        let query = format!("currency={}", currency);
        let resp: ApiResponse<UsdmResponse> =
            self.get("/g-accounts/accountPositions", &query)?;
        resp.data.context("No data returned for USDⓈ-M account")
    }

    pub fn usdm_accounts(&self) -> Result<Vec<UsdmResponse>> {
        let currencies = ["USDT", "USD"];
        let mut accounts = Vec::new();
        for cur in currencies {
            match self.usdm_account(cur) {
                Ok(acc) => accounts.push(acc),
                Err(e) => {
                    eprintln!("[warn] {} USDⓈ-M: {}", cur, e);
                }
            }
        }
        Ok(accounts)
    }

    // ── Unified Account ───────────────────────────────────────
    //    Response is a flat UnifiedAsset object, not wrapped in { assets: [...] }

    pub fn unified_asset(&self, currency: &str) -> Result<UnifiedAsset> {
        let query = format!("currency={}", currency);
        let resp: ApiResponse<UnifiedAsset> = self.get("/uta-biz/assets", &query)?;
        resp.data
            .context("No data returned for unified account asset")
    }

    pub fn unified_all_assets(&self) -> Result<Vec<UnifiedAsset>> {
        let currencies = ["BTC", "ETH", "USDT"];
        let mut all = Vec::new();
        for cur in currencies {
            match self.unified_asset(cur) {
                Ok(asset) => all.push(asset),
                Err(e) => {
                    eprintln!("[warn] Unified {}: {}", cur, e);
                }
            }
        }
        Ok(all)
    }
}
