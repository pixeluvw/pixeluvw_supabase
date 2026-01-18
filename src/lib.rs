//! # pixeluvw_supabase
//!
//! A **production-ready**, high-performance Rust SDK for [Supabase](https://supabase.com).
//!
//! ## Features
//!
//! - **Arc\<Inner\> Architecture** - Cheap cloning with shared connection pool
//! - **Middleware System** - Request/response interceptors for logging, metrics, auth
//! - **Retry with Backoff** - Automatic retry on transient failures (429, 502, 503, 504)
//! - **Complete Auth** - Password, OTP, OAuth, session management
//! - **Full CRUD** - Select, Insert, Update, Upsert, Delete, Count
//! - **Storage** - Upload, download, list, delete files
//! - **Edge Functions** - Invoke Supabase Edge Functions
//! - **Realtime** - WebSocket subscriptions for live data
//!
//! ## Quick Start
//!
//! ### Using Environment Variables (Recommended)
//!
//! Create a `.env` file in your project root:
//!
//! ```text
//! SUPABASE_URL=https://your-project.supabase.co
//! SUPABASE_KEY=your-anon-key
//! ```
//!
//! Then load credentials automatically:
//!
//! ```rust,no_run
//! use pixeluvw_supabase::SupabaseClient;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Load from .env automatically
//!     let client = SupabaseClient::from_env()?;
//!
//!     // Make queries
//!     let users: Vec<serde_json::Value> = client
//!         .from("users")
//!         .select("*")
//!         .limit(10)
//!         .execute()
//!         .await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ### Manual Configuration
//!
//! ```rust,no_run
//! use pixeluvw_supabase::{SupabaseClient, ClientConfig};
//!
//! let config = ClientConfig {
//!     timeout_secs: 60,
//!     max_retries: 5,
//!     retry_base_delay_ms: 200,
//! };
//!
//! let client = SupabaseClient::with_config(
//!     "https://your-project.supabase.co",
//!     "your-anon-key",
//!     config
//! )?;
//! # Ok::<(), pixeluvw_supabase::SupaError>(())
//! ```
//!
//! ## Middleware System
//!
//! Add custom interceptors for logging, metrics, or request modification:
//!
//! ```rust,no_run
//! use pixeluvw_supabase::{SupabaseClient, Middleware, RequestContext};
//! use std::sync::Arc;
//!
//! struct LoggingMiddleware;
//!
//! impl Middleware for LoggingMiddleware {
//!     fn on_request(&self, ctx: &RequestContext) {
//!         println!("→ {} {}", ctx.method, ctx.url);
//!     }
//!     
//!     fn on_response(&self, ctx: &RequestContext, status: u16, duration_ms: u64) {
//!         println!("← {} {} ({}ms)", ctx.method, status, duration_ms);
//!     }
//! }
//!
//! let client = SupabaseClient::from_env()?
//!     .with_middleware(Arc::new(LoggingMiddleware));
//! # Ok::<(), pixeluvw_supabase::SupaError>(())
//! ```
//!
//! ## Security
//!
//! **Never hardcode credentials!** Always use environment variables:
//!
//! - Use `SupabaseClient::from_env()` (loads from `SUPABASE_URL` and `SUPABASE_KEY`)
//! - Or load from `.env` files using the `dotenv` crate
//! - Add `.env` to your `.gitignore`
//!
//! ## Modules
//!
//! - [`auth`] - Authentication (sign in, sign up, OAuth, sessions)
//! - [`core`] - Core client and query builder
//! - [`error`] - Error types
//! - [`functions`] - Edge Functions client
//! - [`realtime`] - WebSocket realtime subscriptions
//! - [`storage`] - File storage operations
//!

#[cfg(feature = "auth")]
mod auth;
#[cfg(feature = "auth")]
pub mod auth_store;
pub mod builder;
pub mod client_builder;
pub mod config;
mod core;
mod error;
#[cfg(feature = "functions")]
mod functions;
#[cfg(feature = "realtime")]
mod realtime;
#[cfg(feature = "storage")]
mod storage;

// Core types
pub use builder::QueryBuilder;
pub use client_builder::SupabaseClientBuilder;
pub use config::ClientConfig;
pub use core::{Middleware, RequestContext, SupabaseClient};

// Auth types
#[cfg(feature = "auth")]
pub use auth::{AuthService, OtpType, Provider, SignUpResult};
#[cfg(feature = "auth")]
pub use auth_store::{FileSessionStore, MemorySessionStore, SessionStore};
#[cfg(feature = "auth")]
pub use core::{Session, User};

// Storage types
#[cfg(feature = "storage")]
pub use storage::{Bucket, StorageBucket, StorageClient, UploadedFile};

// Functions types
#[cfg(feature = "functions")]
pub use functions::FunctionsClient;

// Realtime types
#[cfg(feature = "realtime")]
pub use realtime::{
    ConnectionState, PostgresEvent, RealtimeChannel, RealtimeChannelBuilder, RealtimeClient,
    RealtimeMessage,
};

// Errors
pub use error::{Result, SupaError};

// Re-export specific modules if users need deep access (optional, kept private by default for cleaner API)
// If users need to import traits or specific internals, we can expose them here.
pub mod prelude {
    pub use super::{
        ClientConfig, Middleware, QueryBuilder, RequestContext, SupaError, SupabaseClient,
    };

    #[cfg(feature = "auth")]
    pub use super::{AuthService, OtpType, Provider, Session, User};

    #[cfg(feature = "storage")]
    pub use super::{Bucket, StorageBucket, StorageClient, UploadedFile};

    #[cfg(feature = "functions")]
    pub use super::FunctionsClient;

    #[cfg(feature = "realtime")]
    pub use super::{PostgresEvent, RealtimeChannelBuilder, RealtimeClient, RealtimeMessage};
}
/// Initialize a SupabaseClient with less boilerplate.
///
/// # Examples
///
/// ```rust,no_run
/// use pixeluvw_supabase::supabase;
///
/// // 1. Load from SUPABASE_URL and SUPABASE_KEY env vars
/// let client = supabase!();
///
/// // 2. Load from custom env vars
/// let client = supabase!("MY_URL_ENV", "MY_KEY_ENV");
///
/// // 3. Use direct values
/// let client = supabase!(url: "https://xyz.supabase.co", key: "public-anon-key");
/// ```
#[macro_export]
macro_rules! supabase {
    // Default: use standard environment variable names
    () => {{
        use $crate::SupabaseClient;

        let url = std::env::var("SUPABASE_URL")
            .map_err(|_| "SUPABASE_URL environment variable not set".to_string());
        let key = std::env::var("SUPABASE_KEY")
            .map_err(|_| "SUPABASE_KEY environment variable not set".to_string());

        match (url, key) {
            (Ok(u), Ok(k)) => SupabaseClient::new(u, k),
            (Err(e), _) => Err($crate::SupaError::ClientError { message: e }),
            (_, Err(e)) => Err($crate::SupaError::ClientError { message: e }),
        }
    }};

    // Custom environment variable names
    ($url_env:expr, $key_env:expr) => {{
        use $crate::SupabaseClient;

        let url = std::env::var($url_env)
            .map_err(|e| format!("{} environment variable not set: {}", $url_env, e));
        let key = std::env::var($key_env)
            .map_err(|e| format!("{} environment variable not set: {}", $key_env, e));

        match (url, key) {
            (Ok(u), Ok(k)) => SupabaseClient::new(u, k),
            (Err(e), _) => Err($crate::SupaError::ClientError { message: e }),
            (_, Err(e)) => Err($crate::SupaError::ClientError { message: e }),
        }
    }};

    // Direct URL and key values
    (url: $url:expr, key: $key:expr) => {{
        use $crate::SupabaseClient;
        SupabaseClient::new($url.to_string(), $key.to_string())
    }};
}
