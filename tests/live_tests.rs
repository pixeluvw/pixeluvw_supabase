use dotenv::dotenv;
use pixeluvw_supabase::SupabaseClient;
use serde_json::json;
use std::env;

/// Helper to get a live client from environment variables.
/// Returns None if credentials are missing, allowing tests to be skipped or fail gracefully.
fn get_live_client() -> Option<SupabaseClient> {
    dotenv().ok();
    let url = env::var("SUPABASE_URL").ok();
    let key = env::var("SUPABASE_KEY").ok();

    match (url, key) {
        (Some(url), Some(key)) => Some(SupabaseClient::new(&url, &key).unwrap()),
        _ => {
            println!("Skipping live test: SUPABASE_URL or SUPABASE_KEY not set.");
            None
        }
    }
}

#[tokio::test]
async fn test_live_crud_lifecycle() {
    let client = match get_live_client() {
        Some(c) => c,
        None => return,
    };

    println!("Starting Live CRUD Lifecycle Test...");

    // 0. CLEANUP (Ensure previous runs didn't leave data)
    let _ = client
        .from("countries")
        .delete()
        .eq("iso2", "TL")
        .execute::<serde_json::Value>()
        .await;

    // 1. INSERT
    let new_country = json!({
        "name": "Testlandia",
        "iso2": "TL",
        "continent": "Virtual"
    });

    let insert_result = client
        .from("countries")
        .insert(&new_country)
        .execute::<serde_json::Value>()
        .await;

    match insert_result {
        Ok(_) => println!("1. Insert Success"),
        Err(e) => panic!("Insert Failed: {}", e),
    }

    // 2. SELECT
    let select_result = client
        .from("countries")
        .select("*")
        .eq("iso2", "TL")
        .execute::<serde_json::Value>()
        .await;

    match select_result {
        Ok(rows) => {
            let arr = rows.as_array().unwrap();
            assert_eq!(arr.len(), 1, "Should find exactly 1 row");
            println!("2. Select Success: Found row");
        }
        Err(e) => panic!("Select Failed: {}", e),
    }

    // 3. UPDATE
    let update_data = json!({
        "continent": "Digital"
    });

    let update_result = client
        .from("countries")
        .update(&update_data)
        .eq("iso2", "TL")
        .execute::<serde_json::Value>()
        .await;

    match update_result {
        Ok(_) => println!("3. Update Success"),
        Err(e) => panic!("Update Failed: {}", e),
    }

    // 4. FILTER (Verify Update)
    let filter_result = client
        .from("countries")
        .select("continent")
        .eq("iso2", "TL")
        .single()
        .execute::<serde_json::Value>()
        .await;

    match filter_result {
        Ok(row) => {
            let continent = row["continent"].as_str().unwrap();
            assert_eq!(continent, "Digital", "Continent should be updated");
            println!("4. Filter/Verify Success: Continent is now Digital");
        }
        Err(e) => panic!("Filter Verification Failed: {}", e),
    }

    // 5. DELETE
    let delete_result = client
        .from("countries")
        .delete()
        .eq("iso2", "TL")
        .execute::<serde_json::Value>()
        .await;

    match delete_result {
        Ok(_) => println!("5. Delete Success"),
        Err(e) => panic!("Delete Failed: {}", e),
    }
}

#[tokio::test]
async fn test_live_auth_health_check() {
    let client = match get_live_client() {
        Some(c) => c,
        None => return,
    };
    assert!(client.auth_header().contains("Bearer"));
}

#[tokio::test]
async fn test_live_schema_fetching() {
    let client = match get_live_client() {
        Some(c) => c,
        None => return,
    };

    // 1. Initial state: no schema
    assert!(client.get_schema().is_none());

    // 2. Initialize
    let init_res = client.initialize().await;
    assert!(init_res.is_ok(), "Initialize failed: {:?}", init_res.err());

    // 3. Check schema
    let schema = client.get_schema();
    assert!(schema.is_some());
    let schema = schema.unwrap();

    println!("Found {} tables", schema.tables.len());

    // 4. Verify specific known table (countries or users from other tests)
    // We expect at least one table if the project is set up for other tests
    if let Some(table) = schema.tables.get("countries") {
        println!(
            "Found countries table with {} columns",
            table.properties.len()
        );
        assert!(table.properties.contains_key("id"));
        assert!(table.properties.contains_key("name"));
    } else {
        println!("'countries' table not found, but schema fetch worked.");
    }
}
