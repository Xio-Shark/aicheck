use aidoc_core::Pack;
use anyhow::{anyhow, Result};
use async_trait::async_trait;

#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn summarize(&self, pack: &Pack) -> Result<String>;
    fn name(&self) -> &str;
}

pub struct OllamaProvider;
pub struct OpenAICompatProvider;
pub struct AnthropicProvider;

#[async_trait]
impl LlmProvider for OllamaProvider {
    async fn summarize(&self, _pack: &Pack) -> Result<String> {
        Err(anyhow!("llm provider is not enabled in M1"))
    }

    fn name(&self) -> &str {
        "ollama"
    }
}

#[async_trait]
impl LlmProvider for OpenAICompatProvider {
    async fn summarize(&self, _pack: &Pack) -> Result<String> {
        Err(anyhow!("llm provider is not enabled in M1"))
    }

    fn name(&self) -> &str {
        "openai_compat"
    }
}

#[async_trait]
impl LlmProvider for AnthropicProvider {
    async fn summarize(&self, _pack: &Pack) -> Result<String> {
        Err(anyhow!("llm provider is not enabled in M1"))
    }

    fn name(&self) -> &str {
        "anthropic"
    }
}
