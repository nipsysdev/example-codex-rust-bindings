//! Example demonstrating how to use the Codex Rust bindings
//!
//! This example shows how to:
//! - Create a Codex node
//! - Start the node
//! - Upload data from a reader
//! - Download data to a file
//! - Stop and destroy the node

use codex_bindings::{
    download_stream, upload_reader, CodexConfig, CodexNode, DownloadStreamOptions, LogLevel,
    UploadOptions,
};
use std::io::Cursor;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    env_logger::init();

    println!("Codex Rust Bindings Example");
    println!("===========================");

    // Create a Codex configuration
    println!("Creating Codex configuration...");
    let config = CodexConfig::new()
        .log_level(LogLevel::Info)
        .block_retries(5);

    // Create a new Codex node
    println!("Creating Codex node...");
    let mut node = CodexNode::new(config)?;

    // Get and display the version
    let version = node.version()?;
    println!("Codex version: {}", version);

    // Start the node
    println!("Starting Codex node...");
    node.start()?;
    println!("Codex node started");

    // Create some data to upload (similar to the Go example's bytes.NewBuffer)
    let data = b"Hello World!";
    let data_len = data.len();
    let reader = Cursor::new(data.to_vec());

    // Upload the data from the reader
    println!("Uploading data...");
    let upload_options = UploadOptions::new()
        .filepath("hello.txt")
        .on_progress(|progress| {
            println!(
                "  Upload progress: {} bytes ({}%)",
                progress.bytes_uploaded,
                (progress.percentage * 100.0) as u32
            );
        });

    let upload_result = upload_reader(&node, upload_options, reader).await?;
    println!(
        "Uploaded data with CID: {} (size: {} bytes)",
        upload_result.cid, data_len
    );

    // Download the data to a file
    println!("Downloading data...");
    let download_options = DownloadStreamOptions::new(&upload_result.cid)
        .filepath("hello.txt")
        .on_progress(|progress| {
            println!(
                "  Download progress: {} bytes ({}%)",
                progress.bytes_downloaded,
                (progress.percentage * 100.0) as u32
            );
        });

    let download_result = download_stream(&node, &upload_result.cid, download_options).await?;
    println!("Downloaded data to hello.txt");
    println!("  Size: {} bytes", download_result.size);
    println!("  Duration: {} ms", download_result.duration_ms);

    // Verify the downloaded content
    println!("Verifying downloaded content...");
    let downloaded_content = std::fs::read_to_string("hello.txt")?;
    let original_content = String::from_utf8_lossy(data);

    if downloaded_content == original_content {
        println!("✓ Content verification successful!");
    } else {
        return Err("Content verification failed!".into());
    }

    // Stop and destroy the node
    println!("Stopping Codex node...");
    node.stop()?;
    println!("Codex node stopped");

    println!("Destroying Codex node...");
    node.destroy()?;
    println!("Codex node destroyed");

    println!("Example completed successfully!");
    Ok(())
}
