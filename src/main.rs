use adk_rust::Launcher;
use adk_model::ollama::{OllamaModel, OllamaConfig};
use adk_rust::graph::prelude::json;
use adk_rust::prelude::*;
use std::sync::Arc;
use reqwest::Client;

#[tokio::main]
async fn main() -> std::result::Result <(), Box<dyn std::error::Error>>{

    /*let weather_tool = FunctionTool::new(
        "get_weather",
        "Get the current weather for a city",
        |_ctx, args| async move {
            let city = args.get("city")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            Ok(json!({"city": city, "temperature": "30 degree c"}))
        },
    ); */

    let weather_tool = FunctionTool::new(
        "get_weather",
        "Get the current weather for a city",
        |_ctx, args|{
            let args = args.clone();
            async move{
                let city = args.get("city")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Budapest");
                
                let api_key = std::env::var("OPENWEATHER_API_KEY").map_err(|_| adk_rust::AdkError::Tool("Missing OPENWEATHER_API_KEY env var".into()))?;
                

                let url = format!(
                    "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
                    city, api_key
                );

                let client = Client::new();
                let resp: serde_json::Value = client
                    .get(url)
                    .send()
                    .await
                    .map_err(|e| adk_rust::AdkError::Tool(format!("HTTP error: {e}")))?
                    .json()
                    .await
                    .map_err(|e| adk_rust::AdkError::Tool(format!("JSON error: {e}")))?;
                
                let temp = resp["main"]["temp"]
                            .as_f64()
                            .ok_or_else(|| adk_rust::AdkError::Tool("Missing temp".into()))?;

                let desc = resp["weather"][0]["description"]
                            .as_str()
                            .unwrap_or("unknown");

                Ok(json!({
                "city": city,
                "temperature_celsius":temp,
                "description": desc     
                }))
            
            }
        }
    );

    let model = OllamaModel::new(OllamaConfig::new("qwen3-vl:2b"))?;
    let agent = LlmAgentBuilder::new("Agent")
        .description("This is my first agent")
        .instruction("You are a dumb agent")
        .model(Arc::new(model))
        .tool(Arc::new(weather_tool))
        .build()?;

    Launcher::new(Arc::new(agent)).run().await?;
    Ok(())
}