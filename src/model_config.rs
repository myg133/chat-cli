// src/model_config.rs
use serde::Deserialize; // 👈 只需要 Deserialize，因为我们是从 YAML 读取
// 不需要 Serialize，除非你要写回配置

#[derive(Debug, Deserialize)]
pub struct ModelConfig {
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
    pub model: String,
    #[serde(default = "default_temperature")]
    pub temperature: f32,
    #[serde(default = "default_max_tokens")]
    pub max_tokens: u32,
}

fn default_temperature() -> f32 {
    0.7
}

fn default_max_tokens() -> u32 {
    100
}