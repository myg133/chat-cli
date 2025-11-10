// src/llm.rs
use crate::model_config::ModelConfig;
use crate::openai::{ChatCompletionRequest, Message, ChatCompletionResponse};
use anyhow::Result;

pub async fn call_openai_compatible(config: &ModelConfig, prompt: &str) -> Result<String> {
    let client = reqwest::Client::new();

    let request = ChatCompletionRequest {
        model: config.model.clone(),
        messages: vec![Message {
            role: "user".to_string(),
            content: prompt.to_string(),
        }],
        temperature: Some(config.temperature),
        max_tokens: Some(config.max_tokens),
        stream: Some(false),
    };

    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let mut builder = client.post(url).json(&request);

    if !config.api_key.is_empty() {
        builder = builder.header("Authorization", format!("Bearer {}", config.api_key));
    }

    let response = builder
        .send()
        .await?
        .json::<ChatCompletionResponse>()
        .await?;

    if let Some(choice) = response.choices.first() {
        Ok(choice.message.content.trim().to_string())
    } else {
        Err(anyhow::anyhow!("No response from LLM"))
    }
}