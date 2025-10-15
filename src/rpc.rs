use once_cell::sync::OnceCell;
use solana_client::rpc_client::RpcClient;
// use solana_sdk::commitment_config::CommitmentConfig;
use solana_client::client_error::ClientError;
use solana_transaction_status::EncodedConfirmedBlock;

pub struct RpcHandler {
    client: &'static OnceCell<RpcClient>,
}

pub const RPC_URL: &str = "https://api.mainnet-beta.solana.com";

impl RpcHandler {
    pub fn new() -> Self {
        static CLIENT: OnceCell<RpcClient> = OnceCell::new();

        Self { client: &CLIENT }
    }

    pub fn get_client(&self) -> &RpcClient {
        self.client
            .get_or_init(|| RpcClient::new(RPC_URL.to_string()))
    }

    /// Get block data by slot number
    pub fn get_block(&self, slot: u64) -> Result<EncodedConfirmedBlock, ClientError> {
        self.get_client().get_block(slot)
    }

    // Get the latest block (finalized)
    // pub fn get_latest_block(&self) -> Result<EncodedConfirmedBlock, ClientError> {
    //     let slot = self.get_client().get_slot()?;
    //     self.get_block(slot)
    // }

    // /// Get current slot
    // pub fn get_slot(&self) -> Result<u64, ClientError> {
    //     self.get_client().get_slot()
    // }

    // /// Get block height
    // pub fn get_block_height(&self) -> Result<u64, ClientError> {
    //     self.get_client().get_block_height()
    // }

    // /// Get block time (Unix timestamp)
    // pub fn get_block_time(&self, slot: u64) -> Result<i64, ClientError> {
    //     self.get_client()
    //         .get_block_time(slot)?
    //         .ok_or_else(|| ClientError::from(std::io::Error::new(
    //             std::io::ErrorKind::NotFound,
    //             "Block time not available"
    //         )))
    // }

    // /// Get multiple blocks in a range
    // pub fn get_blocks(&self, start_slot: u64, end_slot: Option<u64>) -> Result<Vec<u64>, ClientError> {
    //     self.get_client().get_blocks(start_slot, end_slot)
    // }

    // /// Get blocks with limit
    // pub fn get_blocks_with_limit(&self, start_slot: u64, limit: usize) -> Result<Vec<u64>, ClientError> {
    //     self.get_client().get_blocks_with_limit(start_slot, limit)
    // }

    // /// Get signatures for a specific address in a block range
    // pub fn get_signatures_for_address(
    //     &self,
    //     address: &str,
    //     before: Option<String>,
    //     until: Option<String>,
    //     limit: usize,
    // ) -> Result<Vec<RpcConfirmedTransactionStatusWithSignature>, ClientError> {

    //     let pubkey = solana_sdk::pubkey::Pubkey::from_str(address)
    //         .map_err(|e| ClientError::from(std::io::Error::new(
    //             std::io::ErrorKind::InvalidInput,
    //             format!("Invalid address: {}", e)
    //         )))?;

    //     let mut config = solana_client::rpc_config::RpcSignaturesForAddressConfig {
    //         before: None,
    //         until: None,
    //         limit: Some(limit),
    //         commitment: Some(CommitmentConfig::confirmed()),
    //         min_context_slot: None,
    //     };

    //     if let Some(before_sig) = before {
    //         config.before = Some(Signature::from_str(&before_sig).map_err(|e| {
    //             ClientError::from(std::io::Error::new(
    //                 std::io::ErrorKind::InvalidInput,
    //                 format!("Invalid before signature: {}", e)
    //             ))
    //         })?);
    //     }

    //     if let Some(until_sig) = until {
    //         config.until = Some(Signature::from_str(&until_sig).map_err(|e| {
    //             ClientError::from(std::io::Error::new(
    //                 std::io::ErrorKind::InvalidInput,
    //                 format!("Invalid until signature: {}", e)
    //             ))
    //         })?);
    //     }

    //     self.get_client().get_signatures_for_address_with_config(&pubkey, config)
    // }
}
