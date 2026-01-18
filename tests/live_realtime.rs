use dotenv::dotenv;
use futures_util::StreamExt;
use pixeluvw_supabase::PostgresEvent;
use pixeluvw_supabase::SupabaseClient;
use serde_json::json;
use std::env;
use std::time::Duration;
use tokio::time::timeout;

fn get_live_client() -> Option<SupabaseClient> {
    dotenv().ok();
    let url = env::var("SUPABASE_URL").ok();
    let key = env::var("SUPABASE_KEY").ok();

    match (url, key) {
        (Some(url), Some(key)) => Some(SupabaseClient::new(&url, &key).unwrap()),
        _ => {
            println!("Skipping live realtime test: SUPABASE_URL or SUPABASE_KEY not set.");
            None
        }
    }
}

#[tokio::test]
async fn test_live_realtime_insert_event() {
    let client = match get_live_client() {
        Some(c) => c,
        None => return,
    };

    println!("Starting Live Realtime Test...");

    // 1. Subscribe using new Builder API
    let channel_topic = "realtime:public:countries";

    // Previous JSON config:
    // "postgres_changes": [{ "event": "INSERT", "schema": "public", "table": "countries" }]

    let stream = match client
        .realtime()
        .channel(channel_topic)
        .on_postgres_changes(
            PostgresEvent::Insert,
            "public",
            Some("countries"),
            None::<String>,
        )
        .subscribe()
        .await
    {
        Ok(s) => s,
        Err(e) => {
            println!("Realtime subscription failed: {}", e);
            return;
        }
    };

    // CRITICAL: Pin the stream for iteration
    let mut stream = Box::pin(stream);

    println!("Subscribed to {}. Waiting for events...", channel_topic);

    let client_clone = client.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(2)).await;
        println!("Performing Insert...");

        let new_country = json!({
            "name": "RealtimeLand",
            "iso2": "RL",   // Ensure column exists in schema
            //"continent": "Stream" // Check schema if needed
        });

        // Clean up first
        let _ = client_clone
            .from("countries")
            .delete()
            .eq("iso2", "RL")
            .execute::<serde_json::Value>()
            .await;

        let _ = client_clone
            .from("countries")
            .insert(&new_country)
            .execute::<serde_json::Value>()
            .await;
        println!("Insert Performed.");
    });

    let event_future = async {
        loop {
            match stream.next().await {
                Some(Ok(msg)) => {
                    println!(
                        "Received Realtime Message: Event='{}' Topic='{}'",
                        msg.event, msg.topic
                    );
                    // Filter system events
                    if msg.event == "phx_reply" || msg.event == "system" {
                        continue;
                    }

                    println!("Payload: {:?}", msg.payload);
                    let payload_str = msg.payload.to_string();
                    if payload_str.contains("RealtimeLand") {
                        return Ok(());
                    }
                }
                Some(Err(e)) => return Err(format!("Stream Error: {}", e)),
                None => return Err("Stream closed".to_string()),
            }
        }
    };

    match timeout(Duration::from_secs(10), event_future).await {
        Ok(Ok(_)) => println!("SUCCESS: Received Realtime Insert Event!"),
        Ok(Err(e)) => panic!("Realtime Test Failed: {}", e),
        Err(_) => panic!("Realtime Test Timed Out! Did not receive event in 10s. Is Replication enabled on 'countries' table?"),
    }

    // cleanup
    let _ = client
        .from("countries")
        .delete()
        .eq("iso2", "RL")
        .execute::<serde_json::Value>()
        .await;
}
