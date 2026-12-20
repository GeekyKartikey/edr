//! Query a local Ethereum L1 provider without a fork or signing keys.

use std::num::NonZeroU64;

use edr_chain_l1::L1ChainSpec;
use edr_defaults::DEV_CHAIN_ID;
use edr_provider::{
    config::{ConfigOption, LocalConfig, ProviderConfig},
    time::CurrentTime,
    NoopLogger, Provider,
};
use serde_json::{json, Value};

/// Requirement: `eth_accounts.empty-local-provider`
fn main() -> anyhow::Result<()> {
    // Keep the runtime alive until the provider is dropped.
    let runtime = tokio::runtime::Runtime::new()?;
    let config = ProviderConfig {
        allow_blocks_with_same_timestamp: false,
        allow_unlimited_contract_size: false,
        bail_on_call_failure: false,
        bail_on_transaction_failure: false,
        base_fee_params: None,
        chain_id: DEV_CHAIN_ID,
        coinbase: Default::default(),
        default_transaction_gas_limit: None,
        gas_estimation_mode: Default::default(),
        genesis_state: Default::default(),
        hardfork: Default::default(),
        initial_base_fee_per_gas: None,
        initial_parent_beacon_block_root: None,
        min_gas_price: 0,
        mining: Default::default(),
        network: LocalConfig {
            genesis_blob_gas: None,
            genesis_block_gas_limit: NonZeroU64::new(30_000_000).expect("nonzero gas limit"),
            genesis_block_time: None,
        }
        .into(),
        network_id: DEV_CHAIN_ID,
        observability: Default::default(),
        owned_accounts: Vec::new(),
        precompile_overrides: Default::default(),
        transaction_gas_cap: ConfigOption::Default,
    };

    let provider = Provider::<L1ChainSpec, CurrentTime>::new(
        runtime.handle().clone(),
        Box::<NoopLogger<_, _>>::default(),
        Box::new(|_| ()), // Ignore subscription notifications.
        config,
        Default::default(), // Empty contract decoder.
        CurrentTime,
    )?;

    // The provider runs on its own thread. This call blocks the caller until it replies.
    let request = serde_json::from_value(json!({
        "jsonrpc": "2.0", "id": 1, "method": "eth_accounts", "params": []
    }))?;
    let response = provider.handle_request(request)?;
    assert_eq!(response.deserialize_result::<Value>()?, json!([]));
    Ok(())
}
