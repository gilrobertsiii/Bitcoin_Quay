use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use cdk::Amount;
use cdk::amount::SplitTarget;
use cdk::nuts::{CurrencyUnit, MintQuoteState, PaymentMethod};
use cdk::wallet::{BaseHttpClient, HttpTransport, Wallet, WalletBuilder};
use cdk_common::AuthToken;
use cdk_common::mint_url::MintUrl;
use cdk_common::nut00::KnownMethod;
use cdk_http_client::{HttpClient, HttpError, RawResponse};
use mint_core::OperationId;
use quay_mintd::OPERATION_HEADER;
use serde::Serialize;
use serde::de::DeserializeOwned;
use url::Url;

/// A transport that adds the desk's service token to every request, and the
/// core operation id to the quote request it is set for.
#[derive(Debug, Clone)]
pub struct DeskTransport {
    inner: HttpClient,
    token: String,
    operation: Arc<Mutex<Option<String>>>,
}

impl DeskTransport {
    pub fn new(token: impl Into<String>) -> Result<Self, HttpError> {
        Ok(Self {
            inner: HttpClient::builder().no_redirects().build()?,
            token: token.into(),
            operation: Arc::new(Mutex::new(None)),
        })
    }

    fn set_operation(&self, operation: Option<&OperationId>) {
        *self
            .operation
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = operation.map(ToString::to_string);
    }

    fn operation(&self) -> Option<String> {
        self.operation
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }
}

#[async_trait]
impl HttpTransport for DeskTransport {
    fn with_proxy(
        &mut self,
        _proxy: Url,
        _host_matcher: Option<&str>,
        _accept_invalid_certs: bool,
    ) -> Result<(), HttpError> {
        Err(HttpError::Other(
            "desk wallets reach the enclosure directly, without proxies".to_string(),
        ))
    }

    async fn http_get<R>(&self, url: Url, auth: Option<AuthToken>) -> Result<R, HttpError>
    where
        R: DeserializeOwned,
    {
        self.http_get_raw(url, auth).await?.json_or_status_error()
    }

    async fn http_get_raw(
        &self,
        url: Url,
        _auth: Option<AuthToken>,
    ) -> Result<RawResponse, HttpError> {
        let mut request = self
            .inner
            .get(url.as_str())
            .header("Authorization", format!("Bearer {}", self.token));
        if let Some(operation) = self.operation() {
            request = request.header(OPERATION_HEADER, operation);
        }
        request.send().await
    }

    async fn http_post<P, R>(
        &self,
        url: Url,
        _auth: Option<AuthToken>,
        payload: &P,
    ) -> Result<R, HttpError>
    where
        P: Serialize + Send + Sync,
        R: DeserializeOwned,
    {
        let mut request = self
            .inner
            .post(url.as_str())
            .json(payload)
            .header("Authorization", format!("Bearer {}", self.token));
        if let Some(operation) = self.operation() {
            request = request.header(OPERATION_HEADER, operation);
        }
        request.send_json::<R>().await
    }

    async fn http_post_form_raw<P>(
        &self,
        url: Url,
        _auth: Option<AuthToken>,
        payload: &P,
    ) -> Result<RawResponse, HttpError>
    where
        P: Serialize + Send + Sync,
    {
        self.inner
            .post(url.as_str())
            .form(payload)
            .header("Authorization", format!("Bearer {}", self.token))
            .send()
            .await
    }
}

/// One institutional desk's wallet: the treasury, Lightning ops, or
/// settlement. It holds the credit union's notes, never a member's.
pub struct Desk {
    pub name: String,
    wallet: Wallet,
    transport: DeskTransport,
    busy: tokio::sync::Mutex<()>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeltResult {
    pub quote_id: String,
    pub paid: bool,
    pub amount: u64,
}

pub type DeskResult<T> = Result<T, String>;

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

impl Desk {
    pub async fn connect(
        mint_url: &str,
        name: &str,
        token: &str,
        seed: [u8; 64],
    ) -> DeskResult<Self> {
        let mint_url = MintUrl::from_str(mint_url).map_err(err)?;
        let transport = DeskTransport::new(token).map_err(err)?;
        let client = BaseHttpClient::with_transport(mint_url.clone(), transport.clone(), None);
        let localstore = Arc::new(cdk_sqlite::wallet::memory::empty().await.map_err(err)?);
        let wallet = WalletBuilder::new()
            .mint_url(mint_url)
            .unit(CurrencyUnit::Sat)
            .localstore(localstore)
            .seed(seed)
            .client(client)
            .build()
            .map_err(err)?;
        Ok(Self {
            name: name.to_string(),
            wallet,
            transport,
            busy: tokio::sync::Mutex::new(()),
        })
    }

    pub async fn balance(&self) -> DeskResult<u64> {
        Ok(self.wallet.total_balance().await.map_err(err)?.to_u64())
    }

    async fn mint_quote(
        &self,
        operation: &OperationId,
        method: PaymentMethod,
        amount: Option<u64>,
    ) -> DeskResult<cdk::wallet::MintQuote> {
        let _busy = self.busy.lock().await;
        self.transport.set_operation(Some(operation));
        let quote = self
            .wallet
            .mint_quote(method, amount.map(Amount::from), None, None)
            .await;
        self.transport.set_operation(None);
        quote.map_err(err)
    }

    /// Opens a Lightning mint quote for a core receive. Returns the quote id
    /// and the invoice the payer pays.
    pub async fn receive_lightning(
        &self,
        operation: &OperationId,
        amount: u64,
    ) -> DeskResult<(String, String)> {
        let quote = self
            .mint_quote(operation, PaymentMethod::BOLT11, Some(amount))
            .await?;
        Ok((quote.id.clone(), quote.request.clone()))
    }

    /// Opens an on-chain mint quote for an approved vault rebalance. Returns
    /// the quote id and the till address the vault must pay.
    pub async fn receive_onchain(&self, intent_id: &OperationId) -> DeskResult<(String, String)> {
        let quote = self
            .mint_quote(intent_id, PaymentMethod::Known(KnownMethod::Onchain), None)
            .await?;
        Ok((quote.id.clone(), quote.request.clone()))
    }

    /// Polls until the quote is paid.
    pub async fn wait_paid(&self, quote_id: &str, timeout: Duration) -> DeskResult<()> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let quote = self
                .wallet
                .check_mint_quote_status(quote_id)
                .await
                .map_err(err)?;
            if matches!(quote.state, MintQuoteState::Paid | MintQuoteState::Issued) {
                return Ok(());
            }
            if tokio::time::Instant::now() > deadline {
                return Err(format!("quote {quote_id} was not paid in time"));
            }
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    /// Asks the mint to issue notes for a paid quote.
    pub async fn issue(&self, quote_id: &str) -> DeskResult<u64> {
        let _busy = self.busy.lock().await;
        let proofs = self
            .wallet
            .mint(quote_id, SplitTarget::default(), None)
            .await
            .map_err(err)?;
        Ok(proofs.iter().map(|proof| proof.amount.to_u64()).sum())
    }

    /// Pays a Lightning invoice for a core payment.
    pub async fn pay_lightning(
        &self,
        operation: &OperationId,
        invoice: &str,
    ) -> DeskResult<MeltResult> {
        let _busy = self.busy.lock().await;
        self.transport.set_operation(Some(operation));
        let quote = self
            .wallet
            .melt_quote(PaymentMethod::BOLT11, invoice, None, None)
            .await;
        self.transport.set_operation(None);
        let quote = quote.map_err(err)?;
        let finalized = self
            .wallet
            .prepare_melt(&quote.id, HashMap::new())
            .await
            .map_err(err)?
            .confirm()
            .await
            .map_err(err)?;
        Ok(MeltResult {
            quote_id: quote.id.clone(),
            paid: finalized.state() == cdk::nuts::MeltQuoteState::Paid,
            amount: finalized.amount().to_u64(),
        })
    }

    /// Sends a till sweep to a vault address under an approved intent.
    pub async fn send_onchain(
        &self,
        intent_id: &OperationId,
        address: &str,
        amount: u64,
    ) -> DeskResult<MeltResult> {
        let _busy = self.busy.lock().await;
        self.transport.set_operation(Some(intent_id));
        let options = self
            .wallet
            .quote_onchain_melt_options(address, Amount::from(amount), None)
            .await;
        self.transport.set_operation(None);
        let mut options = options.map_err(err)?;
        let first = options
            .drain(..)
            .next()
            .ok_or_else(|| "the mint offered no on-chain fee option".to_string())?;
        let quote = self
            .wallet
            .select_onchain_melt_quote(first)
            .await
            .map_err(err)?;
        let finalized = self
            .wallet
            .prepare_melt(&quote.id, HashMap::new())
            .await
            .map_err(err)?
            .confirm()
            .await
            .map_err(err)?;
        Ok(MeltResult {
            quote_id: quote.id.clone(),
            paid: finalized.state() == cdk::nuts::MeltQuoteState::Paid,
            amount: finalized.amount().to_u64(),
        })
    }

    /// Swaps every note, which moves notes from an inactive keyset to the
    /// active one after a rotation.
    pub async fn refresh(&self) -> DeskResult<u64> {
        let _busy = self.busy.lock().await;
        let balance = self.wallet.total_balance().await.map_err(err)?;
        if balance == Amount::ZERO {
            return Ok(0);
        }
        let proofs = self.wallet.get_unspent_proofs().await.map_err(err)?;
        self.wallet
            .swap(None, SplitTarget::default(), proofs, None, false, false)
            .await
            .map_err(err)?;
        Ok(self.wallet.total_balance().await.map_err(err)?.to_u64())
    }

    /// The keyset ids of the notes this desk holds.
    pub async fn keysets_held(&self) -> DeskResult<Vec<String>> {
        let mut ids: Vec<String> = self
            .wallet
            .get_unspent_proofs()
            .await
            .map_err(err)?
            .iter()
            .map(|proof| proof.keyset_id.to_string())
            .collect();
        ids.sort();
        ids.dedup();
        Ok(ids)
    }
}
