mod generator;
mod schema;

use anyhow::Result;
use clap::Parser;
use dotenv::dotenv;
use reqwest::header::HeaderMap;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Supabase Project URL
    #[arg(short, long, env = "SUPABASE_URL")]
    url: String,

    /// Supabase Anon/Service Key
    #[arg(short, long, env = "SUPABASE_KEY")]
    key: String,

    /// Output file path (default: stdout)
    #[arg(short, long)]
    output: Option<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();
    let args = Args::parse();

    let url = if args.url.ends_with("/") {
        format!("{}rest/v1/", args.url)
    } else {
        format!("{}/rest/v1/", args.url)
    };

    println!("Fetching schema from {}...", url);

    let client = reqwest::Client::new();
    let mut headers = HeaderMap::new();
    headers.insert("apikey", args.key.parse()?);

    let resp = client.get(&url).headers(headers).send().await?;

    if !resp.status().is_success() {
        anyhow::bail!("Failed to fetch schema: {}", resp.status());
    }

    let docs: schema::OpenApiDocs = resp.json().await?;

    // Generate Code
    let code = generator::generate_rust_code(&docs);

    if let Some(path) = args.output {
        std::fs::write(path, code)?;
        println!("Code generated successfully!");
    } else {
        println!("{}", code);
    }

    Ok(())
}
