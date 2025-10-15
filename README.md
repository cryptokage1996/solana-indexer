# Solana Indexer

A Rocket.rs web application boilerplate.

## Features

- 🚀 Built with Rocket 0.5.1
- 📦 RESTful API endpoints
- 🔄 CRUD operations example
- 🎯 State management
- 🛡️ Error handling
- 📝 JSON serialization/deserialization
- ✅ Health check endpoint

## Getting Started

### Prerequisites

- Rust (latest stable version)
- Cargo
- Docker and Docker Compose

### Installation

```bash
# Clone the repository (if applicable)
# git clone <your-repo-url>
# cd solana-indexer

# Copy environment variables
cp .env.example .env
# Edit .env with your preferred values

# Start PostgreSQL and Hasura with Docker
docker-compose up -d

# Build the project
cargo build
```

### Running the Application

```bash
# Run in development mode
cargo run

# Run in release mode
cargo run --release
```

The server will start on `http://127.0.0.1:8000`

### Docker Services

After running `docker-compose up -d`, the following services will be available:

- **PostgreSQL**: `localhost:5432`
  - Database: `solana_indexer`
  - User: `postgres` (configurable in `.env`)
  - Password: `postgres` (configurable in `.env`)

- **Hasura Console**: `http://localhost:8080`
  - Admin Secret: `adminsecret` (configurable in `.env`)
  - GraphQL endpoint: `http://localhost:8080/v1/graphql`

#### Docker Commands

```bash
# Start services
docker-compose up -d

# Stop services
docker-compose down

# View logs
docker-compose logs -f

# Stop and remove volumes (WARNING: deletes all data)
docker-compose down -v
```

## API Endpoints

### General

- `GET /` - Welcome message
- `GET /health` - Health check endpoint

### Items CRUD

- `GET /items` - Get all items
- `GET /items/<id>` - Get a specific item by ID
- `POST /items` - Create a new item
- `PUT /items/<id>` - Update an existing item
- `DELETE /items/<id>` - Delete an item

### Example Requests

#### Get all items
```bash
curl http://localhost:8000/items
```

#### Get specific item
```bash
curl http://localhost:8000/items/1
```

#### Create new item
```bash
curl -X POST http://localhost:8000/items \
  -H "Content-Type: application/json" \
  -d '{
    "id": 3,
    "name": "New Item",
    "description": "A new item description"
  }'
```

#### Update item
```bash
curl -X PUT http://localhost:8000/items/1 \
  -H "Content-Type: application/json" \
  -d '{
    "id": 1,
    "name": "Updated Item",
    "description": "Updated description"
  }'
```

#### Delete item
```bash
curl -X DELETE http://localhost:8000/items/1
```

## Configuration

Edit `Rocket.toml` to customize server settings:
- Port and address
- Worker threads
- Log levels
- Request limits

## Project Structure

```
solana-indexer/
├── src/
│   └── main.rs          # Main application file with routes
├── Cargo.toml           # Rust dependencies
├── Rocket.toml          # Rocket configuration
└── README.md            # This file
```

## Development

### Adding New Routes

1. Define your route handler function
2. Add the `#[get("/path")]`, `#[post("/path")]`, etc. attribute
3. Register the route in the `rocket()` function using `routes![]`

### Adding State

Add fields to the `AppState` struct and initialize them in the `rocket()` function.

## License

MIT

