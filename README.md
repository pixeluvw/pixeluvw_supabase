# pixeluvw_supabase

A high-performance Rust SDK for [Supabase](https://supabase.com) with unique features not found in other Rust Supabase clients.

[![CI](https://github.com/pixeluvw/pixeluvw_supabase/actions/workflows/ci.yml/badge.svg)](https://github.com/pixeluvw/pixeluvw_supabase/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/pixeluvw_supabase.svg)](https://crates.io/crates/pixeluvw_supabase)
[![Documentation](https://docs.rs/pixeluvw_supabase/badge.svg)](https://docs.rs/pixeluvw_supabase)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

> **Status**: Beta - API may change. Feedback welcome!

## 🚀 Features

| Feature | Description |
|---------|-------------|
| **Arc\<Inner\> Architecture** | Cheap cloning with shared connection pool |
| **Middleware System** | Request/response interceptors for logging, metrics, auth |
| **Retry with Backoff** | Automatic retry on transient failures (429, 502, 503, 504) |
| **Configurable Timeouts** | Per-client timeout configuration |
| **Complete Auth** | Password, OTP, OAuth, session management |
| **Full CRUD** | Select, Insert, Update, Upsert, Delete |
| **Count Queries** | Get row counts without transferring data |
| **Storage** | Upload, download, list, delete files |
| **Edge Functions** | Invoke Supabase Edge Functions |
| **Realtime** | WebSocket subscriptions for live data |

## 📦 Installation

```toml
[dependencies]
pixeluvw_supabase = "0.1"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
dotenv = "0.15"  # For loading .env files
```

## 🔐 Security: Always Use Environment Variables

**⚠️ Never hardcode credentials!** Always use environment variables.

### Step 1: Create a `.env` file

```bash
# .env (add to .gitignore!)
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_KEY=your-anon-key
```

### Step 2: Add `.env` to `.gitignore`

```bash
echo ".env" >> .gitignore
```

### Step 3: Use `from_env()` (Recommended)

```rust
use pixeluvw_supabase::SupabaseClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env file (required before calling from_env)
    dotenv::dotenv().ok();

    // Create client from environment variables
    let client = SupabaseClient::from_env()?;

    // Make queries
    let users: Vec<serde_json::Value> = client
        .from("users")
        .select("*")
        .limit(10)
        .execute()
        .await?;

    println!("Found {} users", users.len());
    Ok(())
}
```

## 🚀 Quick Start Examples

### Select with Filters

```rust
let active_users: Vec<User> = client
    .from("users")
    .select("id, name, email")
    .eq("status", "active")
    .order("created_at", false)
    .limit(10)
    .execute()
    .await?;
```

### Insert

```rust
let new_user: Vec<User> = client
    .from("users")
    .insert(serde_json::json!({"name": "Alice", "email": "alice@example.com"}))
    .execute()
    .await?;
```

### Upsert (Insert or Update)

```rust
let upserted: Vec<User> = client
    .from("users")
    .upsert(serde_json::json!({"id": 1, "name": "Updated Name"}), "id")
    .execute()
    .await?;
```

### Count Rows

```rust
let count = client
    .from("users")
    .count("exact")
    .eq("status", "active")
    .execute_count()
    .await?;

println!("Active users: {}", count);
```

### Update

```rust
let updated: Vec<User> = client
    .from("users")
    .update(serde_json::json!({"name": "New Name"}))
    .eq("id", 1)
    .execute()
    .await?;
```

### Delete

```rust
let deleted: Vec<User> = client
    .from("users")
    .delete()
    .eq("id", 1)
    .execute()
    .await?;
```

## 🔧 Configuration

```rust
use pixeluvw_supabase::{SupabaseClient, ClientConfig};

// dotenv::dotenv().ok(); // Automatically loaded


let config = ClientConfig {
    timeout_secs: 60,        // Request timeout (default: 30)
    max_retries: 5,          // Retry attempts (default: 3)
    retry_base_delay_ms: 200, // Base delay for backoff (default: 100)
};

// Use from_env_with_config for production
let client = SupabaseClient::from_env_with_config(config)?;
```

## 🔌 Middleware System

Add custom interceptors for logging, metrics, or request modification:

```rust
use pixeluvw_supabase::{SupabaseClient, Middleware, RequestContext};
use std::sync::Arc;

struct LoggingMiddleware;

impl Middleware for LoggingMiddleware {
    fn on_request(&self, ctx: &RequestContext) {
        println!("→ {} {}", ctx.method, ctx.url);
    }
    
    fn on_response(&self, ctx: &RequestContext, status: u16, duration_ms: u64) {
        println!("← {} {} ({}ms)", ctx.method, status, duration_ms);
    }
    
    fn on_error(&self, ctx: &RequestContext, error: &str) {
        eprintln!("✗ {} {}: {}", ctx.method, ctx.url, error);
    }
}

// dotenv::dotenv().ok();


let client = SupabaseClient::from_env()?
    .with_middleware(Arc::new(LoggingMiddleware));
```

## 🔐 Authentication

```rust
// dotenv::dotenv().ok();

let mut client = SupabaseClient::from_env()?;

// Sign in with email/password
let session = client.auth()
    .sign_in_with_password("user@example.com", "password")
    .await?;

// Set the auth token for subsequent requests
client.set_auth_token(&session.access_token);

// Get current user
let user = client.auth().get_user().await?;
```

## 📁 Storage

```rust
// dotenv::dotenv().ok();

let client = SupabaseClient::from_env()?;
let storage = client.storage();

// List buckets
let buckets = storage.list_buckets().await?;

// Upload a file
let bucket = storage.bucket("avatars");
bucket.upload("user-123.png", file_bytes, "image/png").await?;

// Get public URL
let url = bucket.get_public_url("user-123.png")?;
```

## ⚡ Edge Functions

```rust
// dotenv::dotenv().ok();

let client = SupabaseClient::from_env()?;

let result: serde_json::Value = client
    .functions()
    .invoke("process-payment", serde_json::json!({"amount": 100}))
    .await?;
```

## 🔄 Realtime

```rust
use futures_util::StreamExt;

// dotenv::dotenv().ok();

let client = SupabaseClient::from_env()?;

let mut stream = client.realtime()
    .subscribe("users")
    .await?;

while let Some(msg) = stream.next().await {
    match msg {
        Ok(event) => println!("Event: {:?}", event),
        Err(e) => eprintln!("Error: {:?}", e),
    }
}
```

## 🏗️ Architecture

This SDK uses a smart pointer pattern (`Arc<Inner>`) that provides:

1. **Cheap Cloning**: Cloning the client is a pointer copy, not a deep clone
2. **Shared Connection Pool**: All clones share the same HTTP connection pool
3. **Thread Safety**: Safe to use across async tasks and threads
4. **Isolated Auth State**: Each clone can have its own auth token

```rust
// dotenv::dotenv().ok();

let client1 = SupabaseClient::from_env()?;
let client2 = client1.clone(); // Cheap! Same connection pool

// client1 and client2 share the HTTP connection pool
// but can have different auth tokens
```


## 🧪 Testing

```bash
# Create .env file first
cp .env.example .env
# Edit .env with your credentials

# Unit tests
cargo test --lib

# Integration tests (requires valid .env)
cargo test --test live_integration

# Run examples
cargo run --example usage_demo
cargo run --example middleware
```

## 📂 Project Structure

```
pixeluvw_supabase/
├── src/
│   ├── lib.rs          # Crate root with documentation
│   ├── core.rs         # SupabaseClient, QueryBuilder, Middleware
│   ├── auth.rs         # Authentication service
│   ├── storage.rs      # File storage operations
│   ├── functions.rs    # Edge Functions client
│   ├── realtime.rs     # WebSocket realtime subscriptions
│   └── error.rs        # Error types
├── examples/
│   ├── usage_demo.rs   # Comprehensive usage examples
│   └── middleware.rs   # Middleware examples
├── tests/
│   └── live_integration.rs  # Integration tests
├── .env.example        # Example environment file
└── README.md
```

## 📄 License

MIT License - feel free to use in your projects!

## 🤝 Contributing

Contributions are welcome! Please open an issue or PR.
