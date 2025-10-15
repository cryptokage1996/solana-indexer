use rocket::http::Status;
use rocket::serde::{json::Json, Deserialize, Serialize};
use rocket::{catch, catchers, get, routes};
use rocket_db_pools::sqlx;
mod rpc;

use crate::rpc::RpcHandler;

// Data structures
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
struct ApiResponse {
    success: bool,
    message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(crate = "rocket::serde")]
struct HealthResponse {
    status: String,
    version: String,
}

// Block data structure
#[derive(Debug, Clone)]
struct BlockData {
    slot: u64,
    blockhash: String,
    parent_slot: Option<u64>,
    block_time: Option<i64>,
    block_height: Option<u64>,
    transactions: Vec<TransactionData>,
}

// Transaction data structure
#[derive(Debug, Clone)]
struct TransactionData {
    signature: String,
    slot: u64,
    fee: u64,
    sender: String,
    receiver: String,
}

#[get("/health")]
async fn health(pool: &rocket::State<sqlx::PgPool>) -> Result<Json<HealthResponse>, Status> {
    // Test database connection
    sqlx::query("SELECT 1")
        .fetch_one(pool.inner())
        .await
        .map_err(|_| Status::ServiceUnavailable)?;

    Ok(Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

#[get("/")]
fn index() -> &'static str {
    "Welcome to the Solana Indexer API"
}

// 404 handler
#[catch(404)]
fn not_found() -> Json<ApiResponse> {
    Json(ApiResponse {
        success: false,
        message: "Resource not found".to_string(),
    })
}

// 500 handler
#[catch(500)]
fn internal_error() -> Json<ApiResponse> {
    Json(ApiResponse {
        success: false,
        message: "Internal server error".to_string(),
    })
}

pub fn get_rpc_handler() {
    let data = RpcHandler::new();

    println!("{:?}", data.get_block(344).unwrap());
}

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenv::dotenv().ok();

    // Create a shared database pool
    let database_url = std::env::var("DATABASE_URL").unwrap_or_else(|_| {
        "postgres://postgres:postgres@localhost:5432/solana_indexer".to_string()
    });

    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("Database connected successfully");

    // Create a cancellation token for graceful shutdown
    let shutdown_token = tokio_util::sync::CancellationToken::new();

    // Define how many parallel block fetchers you want to spawn
    let num_fetchers = 3; // Adjust this number as needed
    let mut block_tasks = Vec::new();

    // Spawn multiple block fetchers
    for fetcher_id in 0..num_fetchers {
        let block_pool = pool.clone();
        let block_shutdown = shutdown_token.clone();

        let task = tokio::spawn(async move {
            block_fetcher_cron(block_pool, block_shutdown, fetcher_id).await;
        });

        block_tasks.push(task);
    }

    // Build and ignite Rocket to get shutdown handle
    let rocket = rocket::build()
        .manage(pool) // Manage the shared pool in Rocket state
        .mount("/", routes![index, health,])
        .register("/", catchers![not_found, internal_error])
        .ignite()
        .await
        .expect("Failed to ignite Rocket");

    // Get the shutdown handle before launching
    let shutdown_handle = rocket.shutdown();

    // Spawn Rocket server
    let rocket_task = tokio::spawn(async move {
        let _ = rocket.launch().await;
    });

    // Setup Ctrl+C handler
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {
            println!("\nReceived Ctrl+C, shutting down gracefully...");
            shutdown_token.cancel();
            shutdown_handle.notify();
        }
        result = futures::future::select_all(block_tasks.iter_mut()) => {
            println!("Block fetcher task completed unexpectedly: {:?}", result);
            shutdown_token.cancel();
            shutdown_handle.notify();
        }
        _ = rocket_task => {
            println!("Rocket server stopped");
            shutdown_token.cancel();
        }
    }

    // Wait for all tasks to complete gracefully
    println!("Waiting for all tasks to complete...");
    for (idx, task) in block_tasks.into_iter().enumerate() {
        match tokio::time::timeout(tokio::time::Duration::from_secs(5), task).await {
            Ok(result) => println!("Block fetcher {} stopped: {:?}", idx, result),
            Err(_) => eprintln!("Block fetcher {} timed out during shutdown", idx),
        }
    }

    println!("Shutdown complete");
}

// Get the latest slot from the database
async fn get_latest_slot(pool: &sqlx::PgPool) -> Option<u64> {
    match sqlx::query_scalar::<_, i64>("SELECT MAX(slot) FROM blocks")
        .fetch_one(pool)
        .await
    {
        Ok(slot) => {
            if slot > 0 {
                println!("Found latest slot in database: {}", slot);
                Some(slot as u64)
            } else {
                println!("No blocks found in database");
                None
            }
        }
        Err(e) => {
            eprintln!("Error fetching latest slot: {}", e);
            None
        }
    }
}

// Continuous block fetcher that runs like a cron job
async fn block_fetcher_cron(
    pool: sqlx::PgPool,
    shutdown: tokio_util::sync::CancellationToken,
    fetcher_id: u32,
) {
    // Fetch the latest block slot from database, or start from a default
    let latest_slot = get_latest_slot(&pool).await.unwrap_or(1799);

    // Each fetcher starts from a different offset to process slots in parallel
    // Fetcher 0 processes: latest+1, latest+4, latest+7, ...
    // Fetcher 1 processes: latest+2, latest+5, latest+8, ...
    // Fetcher 2 processes: latest+3, latest+6, latest+9, ...
    let mut current_slot = latest_slot + 1 + fetcher_id as u64;
    let num_fetchers = 3; // Should match the num_fetchers in main()

    println!(
        "[Fetcher {}] Starting from slot: {}",
        fetcher_id, current_slot
    );

    loop {
        // Check if shutdown was requested
        if shutdown.is_cancelled() {
            println!("[Fetcher {}] Received shutdown signal", fetcher_id);
            break;
        }

        // Fetch block data and save to database
        fetch_block_data(current_slot, &pool, fetcher_id).await;

        // Wait before fetching next block (like cron interval)
        // or until shutdown is requested
        tokio::select! {
            _ = tokio::time::sleep(tokio::time::Duration::from_secs(5)) => {}
            _ = shutdown.cancelled() => {
                println!("[Fetcher {}] Shutting down...", fetcher_id);
                break;
            }
        }

        // Move to next slot for this fetcher (skip by num_fetchers)
        current_slot += num_fetchers;
    }
}

async fn fetch_block_data(slot: u64, pool: &sqlx::PgPool, fetcher_id: u32) {
    let rpc_handler = RpcHandler::new();
    match rpc_handler.get_block(slot) {
        Ok(block) => {
            println!(
                "[Fetcher {}] Block data for slot {}: fetched successfully",
                fetcher_id, slot
            );

            // Create block data structure
            let mut block_data = BlockData {
                slot,
                blockhash: block.blockhash.clone(),
                parent_slot: Some(block.parent_slot),
                block_time: block.block_time,
                block_height: block.block_height,
                transactions: Vec::new(),
            };

            println!(
                "Processing {} transactions for block {}",
                block.transactions.len(),
                slot
            );

            // Process transactions
            for encoded_tx_with_meta in block.transactions.iter() {
                // Extract transaction data
                let data = match &encoded_tx_with_meta.transaction {
                    solana_transaction_status::EncodedTransaction::Json(ui_transaction) => {
                        Some(ui_transaction)
                    }
                    _ => None,
                };

                if let Some(ui_transaction) = data {
                    // Extract signature - first signature in the array
                    let signature = ui_transaction
                        .signatures
                        .first()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "unknown".to_string());

                    // Extract fee from metadata
                    let fee = encoded_tx_with_meta
                        .meta
                        .as_ref()
                        .map(|m| m.fee)
                        .unwrap_or_default();

                    // Extract sender (first account key, usually the fee payer/signer)
                    let sender = match &ui_transaction.message {
                        solana_transaction_status::UiMessage::Parsed(ui_parsed_message) => {
                            ui_parsed_message
                                .account_keys
                                .get(0)
                                .map(|d| d.pubkey.to_string())
                        }
                        solana_transaction_status::UiMessage::Raw(ui_raw_message) => {
                            ui_raw_message.account_keys.get(0).cloned()
                        }
                    }
                    .unwrap_or("unknown".to_string());

                    // Extract receiver (second account key, often the recipient in transfers)
                    // Note: This is a simplification - actual receiver depends on instruction type
                    let receiver = match &ui_transaction.message {
                        solana_transaction_status::UiMessage::Parsed(ui_parsed_message) => {
                            ui_parsed_message
                                .account_keys
                                .get(1)
                                .map(|d| d.pubkey.to_string())
                        }
                        solana_transaction_status::UiMessage::Raw(ui_raw_message) => {
                            ui_raw_message.account_keys.get(1).cloned()
                        }
                    }
                    .unwrap_or("unknown".to_string());

                    // Create transaction data
                    let tx_data = TransactionData {
                        signature: signature.clone(),
                        slot,
                        fee,
                        sender: sender.clone(),
                        receiver: receiver.clone(),
                    };

                    // Add to block's transactions vector
                    block_data.transactions.push(tx_data);
                }
            }

            // Save block to database
            match sqlx::query(
                r#"
                INSERT INTO blocks (slot, blockhash, parent_slot, block_time, block_height)
                VALUES ($1, $2, $3, $4, $5)
                ON CONFLICT (slot) DO NOTHING
                "#,
            )
            .bind(block_data.slot as i64)
            .bind(&block_data.blockhash)
            .bind(block_data.parent_slot.map(|s| s as i64))
            .bind(block_data.block_time)
            .bind(block_data.block_height.map(|h| h as i64))
            .execute(pool)
            .await
            {
                Ok(_) => println!(
                    "[Fetcher {}] ✓ Block {} saved to database",
                    fetcher_id, slot
                ),
                Err(e) => eprintln!(
                    "[Fetcher {}] ✗ Error saving block {} to database: {}",
                    fetcher_id, slot, e
                ),
            }

            // Save transactions to database
            let mut saved_count = 0;
            let mut error_count = 0;

            for tx in &block_data.transactions {
                match sqlx::query(
                    r#"
                    INSERT INTO transactions (signature, slot, fee, sender, receiver)
                    VALUES ($1, $2, $3, $4, $5)
                    ON CONFLICT (signature) DO NOTHING
                    "#,
                )
                .bind(&tx.signature)
                .bind(tx.slot as i64)
                .bind(tx.fee as i64)
                .bind(&tx.sender)
                .bind(&tx.receiver)
                .execute(pool)
                .await
                {
                    Ok(_) => saved_count += 1,
                    Err(e) => {
                        error_count += 1;
                        eprintln!(
                            "[Fetcher {}] ✗ Error saving transaction {}: {}",
                            fetcher_id, tx.signature, e
                        );
                    }
                }
            }

            println!(
                "[Fetcher {}] ✓ Saved {}/{} transactions to database",
                fetcher_id,
                saved_count,
                block_data.transactions.len()
            );
            if error_count > 0 {
                eprintln!(
                    "[Fetcher {}] ✗ Failed to save {} transactions",
                    fetcher_id, error_count
                );
            }
        }
        Err(e) => eprintln!(
            "[Fetcher {}] Error fetching block data for slot {}: {}",
            fetcher_id, slot, e
        ),
    }
}
