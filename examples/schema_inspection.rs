//! Example of dynamic schema inspection.
//!
//! Run with: cargo run --example schema_inspection
//!
//! Requires a `.env` file with SUPABASE_URL and SUPABASE_KEY.

use dotenv::dotenv;
use pixeluvw_supabase::SupabaseClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    println!("🔍 Schema Inspection Demo\n");

    let client = SupabaseClient::from_env()?;

    println!("1️⃣  Initializing client (fetching schema)...");
    if let Err(e) = client.initialize().await {
        eprintln!("❌ Failed to fetch schema: {}", e);
        return Ok(());
    }
    println!("   ✅ Schema fetched and cached.");

    println!("\n2️⃣  Inspecting cached schema...");
    let schema = client
        .get_schema()
        .expect("Schema should be present after initialize()");

    println!("   Found {} tables:", schema.tables.len());

    for (name, table) in &schema.tables {
        println!("   - Table: {}", name);
        if let Some(desc) = &table.description {
            println!("     Description: {}", desc);
        }
        println!("     Columns: {}", table.properties.len());

        // Print first 3 columns as sample
        for (col_name, col) in table.properties.iter().take(3) {
            println!(
                "       * {} ({:?})",
                col_name,
                col.type_.as_deref().unwrap_or("unknown")
            );
        }
    }

    println!("\n3️⃣  Generating Rust structs...");
    let code = schema.generate_structs();
    println!("   ✅ Generated code for {} tables.", schema.tables.len());

    // Print a preview of the code
    println!("\nPreview (first 500 chars):\n");
    println!("{}", &code.chars().take(500).collect::<String>());

    // Optional: Write to file
    // std::fs::write("src/models.rs", code)?;
    // println!("\n   (Full code can be written to a file)");

    Ok(())
}
