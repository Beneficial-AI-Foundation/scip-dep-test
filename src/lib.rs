use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// A library function that uses external dependencies
pub fn process_data(input: &str) -> Result<HashMap<String, serde_json::Value>, serde_json::Error> {
    // Parse input JSON
    let value: serde_json::Value = serde_json::from_str(input)?;
    
    // Create a HashMap
    let mut result = HashMap::new();
    result.insert("original".to_string(), value.clone());
    result.insert("type".to_string(), serde_json::Value::String("processed".to_string()));
    
    Ok(result)
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub settings: HashMap<String, String>,
}

impl Config {
    pub fn new(host: String, port: u16) -> Self {
        Self {
            host,
            port,
            settings: HashMap::new(),
        }
    }
    
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    pub fn test_local_calls(&self) -> Result<String, serde_json::Error> {
        self.to_json()?;
        Config::from_json(&self.to_json()?)
            .and_then(|cfg| cfg.to_json())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_data() {
        let input = r#"{"name": "test", "value": 42}"#;
        let result = process_data(input).unwrap();
        assert!(result.contains_key("original"));
        assert!(result.contains_key("type"));
    }
}