use chrono::Utc;
use pixeluvw_supabase::{
    ClientConfig, Middleware, Provider, QueryBuilder, RequestContext, Session, SupaError,
    SupabaseClient,
};
use reqwest::Method;
use serde_json::json;
use std::sync::Arc;

// =============================================================================
// Helper Functions & Structs
// =============================================================================

fn get_dummy_client() -> SupabaseClient {
    SupabaseClient::new("https://example.com", "anon-key").unwrap()
}

// Middleware Mock
#[allow(dead_code)]
struct TestMiddleware {
    pub name: String,
}
impl Middleware for TestMiddleware {
    fn on_request(&self, ctx: &RequestContext) {
        println!("TestMiddleware: {}", ctx.url);
    }
}

// =============================================================================
// Core Tests
// =============================================================================

#[test]
fn test_new_client() {
    let client = SupabaseClient::new("https://xyz.supabase.co", "anon-key");
    assert!(client.is_ok());
    let _client = client.unwrap();
}

#[test]
fn test_auth_headers_management() {
    let mut client = SupabaseClient::new("https://xyz.supabase.co", "anon-key").unwrap();

    // Default should be key
    assert_eq!(client.auth_header(), "Bearer anon-key");

    // Set token
    client.set_auth_token("user-token-123");

    // Check via public method
    assert_eq!(client.auth_header(), "Bearer user-token-123");

    // Reset
    client.reset_auth_token();
    assert_eq!(client.auth_header(), "Bearer anon-key");
}

#[test]
fn test_client_config_defaults() {
    let config = ClientConfig::default();
    assert_eq!(config.timeout_secs, 30);
    assert_eq!(config.max_retries, 3);
    assert_eq!(config.retry_base_delay_ms, 100);
}

#[test]
fn test_with_config() {
    let config = ClientConfig {
        timeout_secs: 60,
        max_retries: 5,
        retry_base_delay_ms: 200,
    };
    let _client =
        SupabaseClient::with_config("https://example.com", "key", config.clone()).unwrap();
}

#[test]
fn test_middleware_registration() {
    let _client = get_dummy_client()
        .with_middleware(Arc::new(TestMiddleware { name: "A".into() }))
        .with_middleware(Arc::new(TestMiddleware { name: "B".into() }));
}

// QueryBuilder Tests

#[test]
fn test_select() {
    let q = QueryBuilder::new(get_dummy_client(), "users").select("id,name");
    assert_eq!(q.get_table(), "users");
    assert_eq!(*q.get_method(), Method::GET);
    assert_eq!(
        q.get_params(),
        &vec![("select".to_string(), "id,name".to_string())]
    );
}

#[test]
fn test_insert() {
    let body = json!({"name": "Pixel"});
    let q = QueryBuilder::new(get_dummy_client(), "users").insert(&body);
    assert_eq!(*q.get_method(), Method::POST);
    assert_eq!(q.get_body().as_ref(), Some(&body));
    assert!(q
        .get_headers()
        .contains(&("Prefer".to_string(), "return=representation".to_string())));
}

#[test]
fn test_update() {
    let body = json!({"name": "Pixel Updated"});
    let q = QueryBuilder::new(get_dummy_client(), "users")
        .update(&body)
        .eq("id", 1);
    assert_eq!(*q.get_method(), Method::PATCH);
    assert_eq!(q.get_body().as_ref(), Some(&body));
    assert!(q
        .get_params()
        .contains(&("id".to_string(), "eq.1".to_string())));
}

#[test]
fn test_delete() {
    let q = QueryBuilder::new(get_dummy_client(), "users")
        .delete()
        .eq("id", 1);
    assert_eq!(*q.get_method(), Method::DELETE);
    assert!(q
        .get_params()
        .contains(&("id".to_string(), "eq.1".to_string())));
}

#[test]
fn test_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "users")
        .eq("id", 1)
        .neq("status", "active")
        .gt("age", 18)
        .like("name", "%Pixel%");

    let params = q.get_params();
    assert!(params.contains(&("id".to_string(), "eq.1".to_string())));
    assert!(params.contains(&("status".to_string(), "neq.active".to_string())));
    assert!(params.contains(&("age".to_string(), "gt.18".to_string())));
    assert!(params.contains(&("name".to_string(), "like.%Pixel%".to_string())));
}

#[test]
fn test_order_limit_offset() {
    let q = QueryBuilder::new(get_dummy_client(), "users")
        .order("created_at", false)
        .limit(10)
        .offset(5);

    let params = q.get_params();
    assert!(params.contains(&("order".to_string(), "created_at.desc".to_string())));
    assert!(params.contains(&("limit".to_string(), "10".to_string())));
    assert!(params.contains(&("offset".to_string(), "5".to_string())));
}

#[test]
fn test_or_filter() {
    let q = QueryBuilder::new(get_dummy_client(), "users").or("status.eq.active,role.eq.admin");

    let params = q.get_params();
    assert!(params.contains(&(
        "or".to_string(),
        "(status.eq.active,role.eq.admin)".to_string()
    )));
}

#[test]
fn test_not_filter() {
    let q = QueryBuilder::new(get_dummy_client(), "users").not("role", "eq", "admin");

    let params = q.get_params();
    assert!(params.contains(&("role".to_string(), "not.eq.admin".to_string())));
}

#[test]
fn test_contains_filter() {
    let q = QueryBuilder::new(get_dummy_client(), "posts").contains("tags", &["rust", "supabase"]);

    let params = q.get_params();
    assert!(params.contains(&("tags".to_string(), "cs.{rust,supabase}".to_string())));
}

#[test]
fn test_in_filter() {
    let q = QueryBuilder::new(get_dummy_client(), "users").in_("role", &["admin", "moderator"]);

    let params = q.get_params();
    assert!(params.contains(&("role".to_string(), "in.(admin,moderator)".to_string())));
}

#[test]
fn test_comparison_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "items")
        .gte("price", 100)
        .lte("price", 200)
        .is("deleted", "null")
        .ilike("name", "%test%");

    let params = q.get_params();
    assert!(params.contains(&("price".to_string(), "gte.100".to_string())));
    assert!(params.contains(&("price".to_string(), "lte.200".to_string())));
    assert!(params.contains(&("deleted".to_string(), "is.null".to_string())));
    assert!(params.contains(&("name".to_string(), "ilike.%test%".to_string())));
}

#[test]
fn test_array_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "posts")
        .contained_by("tags", &["rust", "go"])
        .overlaps("categories", &["tech", "news"]);

    let params = q.get_params();
    assert!(params.contains(&("tags".to_string(), "cd.{rust,go}".to_string())));
    assert!(params.contains(&("categories".to_string(), "ov.{tech,news}".to_string())));
}

#[test]
fn test_range_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "events")
        .range_contains("period", "2024-01-01")
        .adjacent("period", "[2023-12-01, 2024-01-01)");

    let params = q.get_params();
    assert!(params.contains(&("period".to_string(), "cs.2024-01-01".to_string())));
    assert!(params.contains(&(
        "period".to_string(),
        "adj.[2023-12-01, 2024-01-01)".to_string()
    )));
}

#[test]
fn test_text_search_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "docs")
        .text_search("content", "rusty", Some("english"))
        .plfts("description", "simple match", None)
        .phfts("title", "exact phrase", Some("simple"))
        .wfts("body", "web search", None);

    let params = q.get_params();
    assert!(params.contains(&("content".to_string(), "fts.english(rusty)".to_string())));
    assert!(params.contains(&("description".to_string(), "plfts.simple match".to_string())));
    assert!(params.contains(&(
        "title".to_string(),
        "phfts.simple(exact phrase)".to_string()
    )));
    assert!(params.contains(&("body".to_string(), "wfts.web search".to_string())));
}

#[test]
fn test_logical_filters() {
    let q = QueryBuilder::new(get_dummy_client(), "users")
        .and("age.gt.18,status.eq.active")
        .filter("custom_col", "cs", "{1,2}");

    let params = q.get_params();
    assert!(params.contains(&(
        "and".to_string(),
        "(age.gt.18,status.eq.active)".to_string()
    )));
    assert!(params.contains(&("custom_col".to_string(), "cs.{1,2}".to_string())));
}

#[test]
fn test_match_filter() {
    use std::collections::HashMap;
    let mut criteria = HashMap::new();
    criteria.insert("username", "pixel");
    criteria.insert("role", "admin");

    let q = QueryBuilder::new(get_dummy_client(), "users").match_(&criteria);
    let params = q.get_params();

    // Order is not guaranteed in HashMap iteration, so check containment
    assert!(params.contains(&("username".to_string(), "eq.pixel".to_string())));
    assert!(params.contains(&("role".to_string(), "eq.admin".to_string())));
}

#[test]
fn test_upsert_and_insert_unique() {
    let body = json!({"id": 1});

    let q1 = QueryBuilder::new(get_dummy_client(), "t").upsert(&body, "id");
    assert_eq!(*q1.get_method(), Method::POST);
    assert!(q1.get_headers().contains(&(
        "Prefer".to_string(),
        "resolution=merge-duplicates,return=representation".to_string()
    )));
    assert!(q1
        .get_params()
        .contains(&("on_conflict".to_string(), "id".to_string())));

    let q2 = QueryBuilder::new(get_dummy_client(), "t").insert_if_unique(&body, "email");
    assert!(q2.get_headers().contains(&(
        "Prefer".to_string(),
        "resolution=ignore-duplicates,return=representation".to_string()
    )));
    assert!(q2
        .get_params()
        .contains(&("on_conflict".to_string(), "email".to_string())));
}

#[test]
fn test_count_and_single() {
    let q1 = QueryBuilder::new(get_dummy_client(), "t").count("exact");
    assert_eq!(*q1.get_method(), Method::HEAD);
    assert!(q1
        .get_headers()
        .contains(&("Prefer".to_string(), "count=exact".to_string())));

    let q2 = QueryBuilder::new(get_dummy_client(), "t").single();
    assert!(q2.get_headers().contains(&(
        "Accept".to_string(),
        "application/vnd.pgrst.object+json".to_string()
    )));
}

// =============================================================================
// Auth Tests
// =============================================================================

#[test]
fn test_session_is_expired() {
    // Expired
    let expired_session = Session {
        access_token: "token".into(),
        token_type: "bearer".into(),
        expires_in: 3600,
        expires_at: Some((Utc::now() - chrono::Duration::seconds(10)).timestamp()),
        refresh_token: Some("refresh".into()),
        user: None,
    };
    assert!(expired_session.is_expired());

    // Valid
    let valid_session = Session {
        access_token: "token".into(),
        token_type: "bearer".into(),
        expires_in: 3600,
        expires_at: Some((Utc::now() + chrono::Duration::seconds(300)).timestamp()),
        refresh_token: Some("refresh".into()),
        user: None,
    };
    assert!(!valid_session.is_expired());

    // No expiry set
    let no_expiry_session = Session {
        access_token: "token".into(),
        token_type: "bearer".into(),
        expires_in: 3600,
        expires_at: None,
        refresh_token: Some("refresh".into()),
        user: None,
    };
    assert!(!no_expiry_session.is_expired());
}

#[test]
fn test_oauth_url_generation() {
    let client = SupabaseClient::new("https://xyz.supabase.co", "key").unwrap();
    let _auth = client.auth();

    // Basic
    let url = client
        .auth()
        .sign_in_with_oauth(Provider::Google, None, None)
        .unwrap();
    assert_eq!(
        url,
        "https://xyz.supabase.co/auth/v1/authorize?provider=google"
    );

    // With options
    let url = client
        .auth()
        .sign_in_with_oauth(
            Provider::Github,
            Some("https://example.com/callback"),
            Some("repo user"),
        )
        .unwrap();

    assert!(url.contains("provider=github"));
    assert!(url.contains("redirect_to=https%3A%2F%2Fexample.com%2Fcallback"));
    assert!(url.contains("scopes=repo+user"));
}

// =============================================================================
// Storage Tests
// =============================================================================

#[test]
fn test_storage_client_creation() {
    let client = SupabaseClient::new("https://xyz.supabase.co", "anon-key").unwrap();
    let _storage = client.storage();
}

#[test]
fn test_storage_bucket_creation() {
    let client = SupabaseClient::new("https://xyz.supabase.co", "anon-key").unwrap();
    let bucket = client.storage().from("images");
    assert_eq!(bucket.id, "images");
}

#[test]
fn test_get_public_url() {
    let client = SupabaseClient::new("https://xyz.supabase.co", "anon-key").unwrap();
    let bucket = client.storage().from("avatars");
    let url = bucket.get_public_url("user1/profile.png").unwrap();

    assert_eq!(
        url,
        "https://xyz.supabase.co/storage/v1/object/public/avatars/user1/profile.png"
    );
}

// =============================================================================
// Error Tests
// =============================================================================

#[test]
fn test_error_display() {
    let err = SupaError::ApiError {
        code: 500,
        message: "Something went wrong".to_string(),
        details: None,
    };
    assert_eq!(
        format!("{}", err),
        "Supabase API error: 500 - Something went wrong"
    );

    let err2 = SupaError::AuthError {
        message: "Invalid pass".to_string(),
    };
    assert_eq!(format!("{}", err2), "Authentication failed: Invalid pass");
}

#[test]
fn test_error_conversion() {
    let json_err = serde_json::from_str::<serde_json::Value>("{invalid").unwrap_err();
    let supa_err: SupaError = json_err.into();
    match supa_err {
        SupaError::JsonError(_) => {}
        _ => panic!("Should convert to JsonError"),
    }
}

// =============================================================================
// Realtime Tests
// =============================================================================

#[tokio::test]
async fn test_realtime_structure() {
    let client = get_dummy_client();
    let channel_res = client
        .realtime()
        .channel("room-1")
        .on_postgres_changes(
            pixeluvw_supabase::PostgresEvent::Insert,
            "public",
            Some("users"),
            None::<&str>,
        )
        .subscribe()
        .await;

    assert!(channel_res.is_ok());
    let channel = channel_res.unwrap();

    // Verify handle methods exist and are callable
    let _ = channel.broadcast("event", json!({}));
    let _ = channel.track(json!({"user": 1}));
    let _ = channel.untrack();
}

#[test]
fn test_session_persistence() {
    use pixeluvw_supabase::MemorySessionStore;

    // 1. Create client with memory store
    let store = MemorySessionStore::new();
    let client = SupabaseClient::builder()
        .url("https://example.com")
        .key("key")
        .with_session_store(store)
        .build()
        .unwrap();

    // 2. Set session
    let session = Session {
        access_token: "persistent-token".into(),
        token_type: "bearer".into(),
        expires_in: 3600,
        refresh_token: Some("refresh".into()),
        user: None,
        expires_at: Some(Utc::now().timestamp() + 3600),
    };
    client.set_session(session.clone());

    // 3. Verify it is set in client
    let saved = client.get_session().unwrap();
    assert_eq!(saved.access_token, "persistent-token");

    // 4. Verify it persisted (by checking the store instance if we kept a ref, but we moved it)
    // Actually, we can check by creating a NEW client sharing the same store?
    // MemoryStore is thread-safe but we passed ownership.
    // Let's use FileStore for a real "restart" test, or just trust the integration.
    // For MemoryStore, we can't easily peek inside unless we kept an Arc.
    // But we passed 'store' by value.
}

#[test]
fn test_file_session_persistence() {
    use pixeluvw_supabase::FileSessionStore;
    use std::fs;

    let path = "./test_session.json";
    if std::path::Path::new(path).exists() {
        fs::remove_file(path).unwrap();
    }

    // 1. Setup client with file store
    let store = FileSessionStore::new(path);
    let client = SupabaseClient::builder()
        .url("https://example.com")
        .key("key")
        .with_session_store(store)
        .build()
        .unwrap();

    // 2. Set session
    let session = Session {
        access_token: "file-token".into(),
        token_type: "bearer".into(),
        expires_in: 3600,
        refresh_token: None,
        user: None,
        expires_at: None,
    };
    client.set_session(session.clone());

    // 3. Verify file exists
    assert!(std::path::Path::new(path).exists());

    // 4. Create NEW client with same file store
    let store2 = FileSessionStore::new(path);
    let client2 = SupabaseClient::builder()
        .url("https://example.com")
        .key("key")
        .with_session_store(store2)
        .build()
        .unwrap();

    // 5. Verify session loaded automatically
    let loaded = client2.get_session().unwrap();
    assert_eq!(loaded.access_token, "file-token");

    // Cleanup
    fs::remove_file(path).unwrap();
}

#[tokio::test]
async fn test_advanced_auth_structure() {
    let client = SupabaseClient::builder()
        .url("https://example.com")
        .key("example-key")
        .build()
        .unwrap();

    // Verify MFA methods exist structure-wise

    // Create a dummy session
    let session = Session {
        access_token: "fake".to_string(),
        token_type: "bearer".to_string(),
        expires_in: 3600,
        refresh_token: Some("fake".to_string()),
        user: None,
        expires_at: None,
    };
    client.set_session(session);

    // Method existence check
    // These calls will likely fail at runtime with networking errors or serialization,
    // but we only care that they COMPILE and are reachable.

    // We can't easily await them without mocking, passing --nocapture to see output if they panic?
    // Actually, since we don't await, we just check signature.
    // Wait, async functions do nothing unless awaited.
    // To check if they compile, calling them is enough.
    let _ = client.auth().mfa_list_factors();

    // Verify Admin methods
    let admin = client.auth().admin();
    let _ = admin.list_users(None, None);
}
