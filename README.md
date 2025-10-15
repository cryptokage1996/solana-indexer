# Solana Indexer

A high-performance Solana blockchain indexer built with Rust that fetches, processes, and stores Solana block and transaction data in a PostgreSQL database. The project includes a REST API powered by Rocket.rs and a GraphQL interface via Hasura.

## Overview

This indexer continuously fetches blocks from the Solana mainnet-beta network, extracts transaction data, and stores it in a PostgreSQL database for efficient querying and analysis. It features:

- **Parallel Block Fetching**: Multiple concurrent workers fetch blocks in parallel
- **Automatic Recovery**: Resumes from the last indexed block on restart
- **Graceful Shutdown**: Handles Ctrl+C and ensures clean shutdown of all tasks
- **REST API**: Health checks and status endpoints
- **GraphQL API**: Full database access via Hasura
- **Database Migrations**: Automated schema management with SQLx

## Architecture

```
┌─────────────────────┐
│   Solana Mainnet    │
│  (RPC Endpoint)     │
└──────────┬──────────┘
           │
           │ Fetch blocks
           ▼
┌─────────────────────┐
│  Block Fetchers     │
│  (3 parallel tasks) │
└──────────┬──────────┘
           │
           │ Process & Store
           ▼
┌─────────────────────┐
│   PostgreSQL DB     │
│  - blocks table     │
│  - transactions     │
└──────────┬──────────┘
           │
      ┌────┴────┐
      │         │
      ▼         ▼
┌──────────┐ ┌──────────┐
│ REST API │ │  Hasura  │
│ (Rocket) │ │ (GraphQL)│
└──────────┘ └──────────┘
```

## Features

- **Blockchain Indexing**
  - Parallel block fetching with configurable worker count
  - Automatic slot detection and resume capability
  - Transaction extraction with sender/receiver identification
  - Fee tracking and metadata storage

- **Database**
  - PostgreSQL with optimized indexes
  - Blocks and transactions tables with foreign key relationships
  - Automatic timestamp tracking with triggers
  - Conflict resolution (ON CONFLICT DO NOTHING)

- **API Layer**
  - REST endpoints for health checks
  - GraphQL interface via Hasura for flexible querying
  - Database connection pooling

- **Infrastructure**
  - Docker Compose setup for easy deployment
  - Environment-based configuration
  - Graceful shutdown handling

## Getting Started

### Prerequisites

- **Rust** (latest stable version) - [Install Rust](https://rustup.rs/)
- **Docker & Docker Compose** - [Install Docker](https://docs.docker.com/get-docker/)
- **SQLx CLI** (optional, for migrations) - `cargo install sqlx-cli --no-default-features --features postgres`

### Installation

1. **Clone the repository**
```bash
git clone <your-repo-url>
cd solana-indexer
```

2. **Set up environment variables**
```bash
cp .env.example .env
```

Edit [.env](.env) if you want to customize database credentials or Hasura settings:
```env
POSTGRES_USER=postgres
POSTGRES_PASSWORD=postgres
POSTGRES_DB=solana_indexer
HASURA_GRAPHQL_ADMIN_SECRET=adminsecret
DATABASE_URL=postgres://postgres:postgres@localhost:5432/solana_indexer
```

3. **Start Docker services**
```bash
docker-compose up -d
```

This will start:
- PostgreSQL on port 5432
- Hasura Console on port 8080

4. **Run database migrations**
```bash
sqlx migrate run
```

Or the migrations will run automatically when the application starts.

5. **Build the project**
```bash
cargo build --release
```

### Running the Application

```bash
# Development mode (with debug logging)
cargo run

# Production mode (optimized)
cargo run --release
```

The application will:
1. Connect to the PostgreSQL database
2. Spawn 3 parallel block fetchers
3. Start the Rocket web server on `http://127.0.0.1:8000`
4. Begin indexing blocks from Solana mainnet

To stop gracefully, press `Ctrl+C`.

## Configuration

### Adjusting Block Fetchers

Edit [src/main.rs](src/main.rs#L110) to change the number of parallel fetchers:

```rust
let num_fetchers = 3; // Increase for faster indexing (be mindful of rate limits)
```

### Changing RPC Endpoint

Edit [src/rpc.rs](src/rpc.rs#L11) to use a different Solana RPC:

```rust
pub const RPC_URL: &str = "https://api.mainnet-beta.solana.com";
// Or use your own RPC endpoint for better performance
```

For production, consider using:
- [QuickNode](https://www.quicknode.com/)
- [Helius](https://www.helius.dev/)
- [Alchemy](https://www.alchemy.com/)
- Your own Solana validator node

### Rocket Configuration

Edit [Rocket.toml](Rocket.toml) to customize:
- Server address and port
- Worker thread count
- Log levels
- Request size limits
- Database connection pool settings

## Docker Services

### PostgreSQL Database

**Connection Details:**
- Host: `localhost`
- Port: `5432`
- Database: `solana_indexer`
- User: `postgres`
- Password: `postgres`

**Connect via psql:**
```bash
psql -h localhost -U postgres -d solana_indexer
```

### Hasura Console

**Access:** [http://localhost:8080](http://localhost:8080)

**Admin Secret:** `adminsecret`

**GraphQL Endpoint:** `http://localhost:8080/v1/graphql`

Hasura provides:
- Interactive GraphQL explorer
- Real-time subscriptions
- Permission management
- Auto-generated GraphQL schema from PostgreSQL tables

**Example GraphQL Query:**
```graphql
query GetRecentBlocks {
  blocks(order_by: {slot: desc}, limit: 10) {
    slot
    blockhash
    block_time
    block_height
    transactions_aggregate {
      aggregate {
        count
      }
    }
  }
}
```

### Docker Commands

```bash
# Start all services
docker-compose up -d

# View logs
docker-compose logs -f

# Stop services
docker-compose down

# Restart a specific service
docker-compose restart postgres

# Remove all data (WARNING: deletes database)
docker-compose down -v
```

## API Endpoints

### REST API (Rocket)

#### Health Check
```bash
curl http://localhost:8000/health
```

**Response:**
```json
{
  "status": "healthy",
  "version": "0.1.0"
}
```

#### Welcome
```bash
curl http://localhost:8000/
```

**Response:**
```
Welcome to the Solana Indexer API
```

### GraphQL API (Hasura)

Set your admin secret:
```bash
export HASURA_ADMIN_SECRET=adminsecret
```

**Query recent transactions:**
```bash
curl -X POST http://localhost:8080/v1/graphql \
  -H "Content-Type: application/json" \
  -H "x-hasura-admin-secret: $HASURA_ADMIN_SECRET" \
  -d '{
    "query": "{ transactions(limit: 5, order_by: {created_at: desc}) { signature slot fee sender receiver } }"
  }'
```

**Get blocks with transaction count:**
```bash
curl -X POST http://localhost:8080/v1/graphql \
  -H "Content-Type: application/json" \
  -H "x-hasura-admin-secret: $HASURA_ADMIN_SECRET" \
  -d '{
    "query": "{ blocks(limit: 10, order_by: {slot: desc}) { slot blockhash block_time transactions_aggregate { aggregate { count } } } }"
  }'
```

## Database Schema

### Blocks Table

| Column | Type | Description |
|--------|------|-------------|
| `slot` | BIGINT (PK) | Unique slot number |
| `blockhash` | VARCHAR(88) | Block hash (base58) |
| `parent_slot` | BIGINT | Parent block slot |
| `block_time` | BIGINT | Unix timestamp |
| `block_height` | BIGINT | Block height |
| `created_at` | TIMESTAMP | Record creation time |
| `updated_at` | TIMESTAMP | Last update time |

**Indexes:** `block_time`, `block_height`, `parent_slot`

### Transactions Table

| Column | Type | Description |
|--------|------|-------------|
| `id` | BIGSERIAL (PK) | Auto-increment ID |
| `signature` | VARCHAR(88) (UNIQUE) | Transaction signature |
| `slot` | BIGINT (FK) | Block slot reference |
| `fee` | BIGINT | Fee in lamports |
| `sender` | VARCHAR(44) | Sender public key |
| `receiver` | VARCHAR(44) | Receiver public key |
| `created_at` | TIMESTAMP | Record creation time |
| `updated_at` | TIMESTAMP | Last update time |

**Indexes:** `slot`, `signature`, `sender`, `receiver`, `created_at`

View the full schema in [migrations/20251015211717_init.sql](migrations/20251015211717_init.sql).

## Project Structure

```
solana-indexer/
├── src/
│   ├── main.rs              # Main application, API routes, block fetching logic
│   └── rpc.rs               # Solana RPC client wrapper
├── migrations/
│   └── 20251015211717_init.sql  # Database schema
├── Cargo.toml               # Rust dependencies
├── Cargo.lock               # Locked dependency versions
├── Rocket.toml              # Rocket web framework config
├── docker-compose.yml       # Docker services setup
├── .env.example             # Environment variables template
├── .env                     # Your local environment config
└── README.md                # This file
```

## How It Works

### Block Fetching Process

1. **Initialization**
   - Application starts and connects to PostgreSQL
   - Queries database for the latest indexed slot
   - Spawns N parallel block fetcher tasks (default: 3)

2. **Parallel Fetching**
   - Each fetcher processes every Nth slot to avoid conflicts
   - Fetcher 0: slots 1800, 1803, 1806, ...
   - Fetcher 1: slots 1801, 1804, 1807, ...
   - Fetcher 2: slots 1802, 1805, 1808, ...

3. **Block Processing** (see [src/main.rs:240-408](src/main.rs#L240-L408))
   - Fetch block data from Solana RPC
   - Extract block metadata (blockhash, parent slot, time, height)
   - Parse all transactions in the block
   - Extract transaction details (signature, fee, sender, receiver)
   - Insert block into database
   - Insert all transactions into database

4. **Error Handling**
   - Failed block fetches are logged and skipped
   - Database conflicts (duplicate slots/signatures) are ignored
   - Individual transaction errors don't block the entire block

### Graceful Shutdown

The application listens for:
- `Ctrl+C` signal
- Block fetcher task failures
- Rocket server shutdown

When triggered, it:
1. Sends cancellation signal to all fetcher tasks
2. Shuts down Rocket server
3. Waits up to 5 seconds for each task to complete
4. Exits cleanly

## Development

### Adding New API Endpoints

1. Define a route handler in [src/main.rs](src/main.rs):
```rust
#[get("/blocks/<slot>")]
async fn get_block(slot: i64, pool: &State<sqlx::PgPool>) -> Result<Json<Block>, Status> {
    // Implementation
}
```

2. Register the route:
```rust
.mount("/", routes![index, health, get_block])
```

### Running Migrations

```bash
# Create a new migration
sqlx migrate add <migration_name>

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

### Testing Database Connection

```bash
# Via psql
psql -h localhost -U postgres -d solana_indexer -c "SELECT COUNT(*) FROM blocks;"

# Via Rust
cargo run --example test_db_connection
```

## Monitoring

### Check Indexing Progress

```bash
# In psql
SELECT
    MAX(slot) as latest_slot,
    COUNT(*) as total_blocks,
    COUNT(DISTINCT slot) as unique_blocks
FROM blocks;

SELECT COUNT(*) as total_transactions FROM transactions;
```

### View Recent Activity

```bash
SELECT slot, blockhash, block_time,
       (SELECT COUNT(*) FROM transactions WHERE transactions.slot = blocks.slot) as tx_count
FROM blocks
ORDER BY slot DESC
LIMIT 10;
```

## Performance Considerations

- **RPC Rate Limits**: Public RPC endpoints have rate limits. Use a paid provider for production.
- **Database Size**: Solana processes ~2,000-3,000 transactions per second. Plan storage accordingly.
- **Fetcher Count**: More fetchers = faster indexing, but respect RPC rate limits.
- **Network**: Mainnet blocks can be large. Ensure stable internet connection.

## Troubleshooting

### Database Connection Errors

```bash
# Check if PostgreSQL is running
docker-compose ps

# View PostgreSQL logs
docker-compose logs postgres

# Restart database
docker-compose restart postgres
```

### RPC Errors

- **Rate Limited**: Reduce `num_fetchers` or use a paid RPC endpoint
- **Timeouts**: Check internet connection or try a different RPC endpoint
- **Block Not Available**: Some historical blocks may not be available on all RPCs

### Migration Errors

```bash
# Check migration status
sqlx migrate info

# Reset database (WARNING: deletes all data)
docker-compose down -v
docker-compose up -d
sqlx migrate run
```

## Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

MIT

## Resources

- [Solana Documentation](https://docs.solana.com/)
- [Rocket.rs Guide](https://rocket.rs/guide/)
- [SQLx Documentation](https://docs.rs/sqlx/)
- [Hasura Documentation](https://hasura.io/docs/)
- [PostgreSQL Documentation](https://www.postgresql.org/docs/)
