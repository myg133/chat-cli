// src/main.rs
use anyhow::Result;
use std::io::{self, Read};
use tokio;

mod args;
mod model_config;
mod prompt;
mod llm;
mod openai;

use clap::Parser;
use args::Args;
use model_config::ModelConfig;
use prompt::render_prompt;
use llm::call_openai_compatible;

// 👇 新增
use tracing::{info, debug, error, warn};
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // 初始化日志（输出到 stderr，不影响 stdout 用于管道）
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_writer(std::io::stderr)
        .init();

    let args = Args::parse();

    info!("Reading input from stdin...");
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    
    if buffer.trim().is_empty() {
        warn!("Stdin is empty! Git diff may be empty.");
    } else {
        debug!("Stdin content length: {} bytes", buffer.len());
        debug!("First 200 chars of input: {:.200}", buffer);
    }

    info!("Loading model config from: {}", args.model);
    let config_str = std::fs::read_to_string(&args.model)?;
    let config: ModelConfig = serde_yaml::from_str(&config_str)?;
    debug!("Loaded config: {:?}", config);

    info!("Rendering prompt template: {}", args.prompt);
    let full_prompt = render_prompt(&args.prompt, &buffer)?;
    debug!("Rendered prompt (first 200 chars): {:.200}", full_prompt);

    info!("Calling LLM...");
    let response = call_openai_compatible(&config, &full_prompt).await?;
    debug!("Raw LLM response: {:?}", response);

    if response.is_empty() {
        warn!("LLM returned empty response!");
    }

    // 👇 关键：输出到 stdout（不能用 tracing!）
    println!("{}", response);

    info!("Done.");
    Ok(())
}