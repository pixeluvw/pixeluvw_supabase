# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- `SignUpResult` enum to handle both auto-confirm and confirmation-pending sign-up cases
- `ConnectionState` enum for realtime connection status tracking
- `RealtimeChannel::close()` method for graceful channel shutdown
- `RealtimeChannel::topic()` getter to retrieve the channel topic
- `SupabaseClientBuilder::service_role()` method to mark clients using service_role keys
- `is_service_role` flag on client for admin API validation
- GitHub Actions CI workflow for automated testing

### Changed
- **BREAKING**: `from_env()` and `from_env_with_config()` no longer automatically load `.env` files
  - Users must call `dotenv::dotenv().ok()` before calling these methods if needed
- **BREAKING**: `sign_up()` now returns `SignUpResult` instead of `Session`
- Improved lock handling: replaced all `.unwrap()` on `RwLock` with safe fallbacks
  - Prevents panics if a lock is poisoned
  - `get_session()` now returns `None` if the lock is poisoned
- Realtime channels now send `phx_leave` on close for clean disconnection

### Fixed
- Potential panics from `.unwrap()` calls on `RwLock` reads in `core.rs` and `auth.rs`
- Unused `topic` field warning in `RealtimeChannel`

## [0.1.0] - 2026-01-18

### Added
- Initial release
- `SupabaseClient` with `Arc<Inner>` architecture for cheap cloning
- Middleware system for request/response interceptors
- Retry with exponential backoff on transient failures (429, 502, 503, 504)
- Authentication service (password, OTP, OAuth, MFA, Admin API)
- Full CRUD operations via `QueryBuilder`
- Storage client for file operations
- Edge Functions client
- Realtime WebSocket subscriptions
- Session persistence with `FileSessionStore` and `MemorySessionStore`
- Code generation CLI (`pixeluvw-gen`)
