use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: u64,
    name: String,
    email: String,
}

#[derive(Serialize)]
struct Response {
    users: Vec<User>,
    total: usize,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Test serde functionality
    let user = User {
        id: 1,
        name: "John Doe".to_string(),
        email: "john@example.com".to_string(),
    };
    
    // Serialize to JSON string - tests serde_json
    let json_string = serde_json::to_string(&user)?;
    println!("Serialized: {}", json_string);
    
    // Deserialize back - tests serde_json
    let deserialized: User = serde_json::from_str(&json_string)?;
    println!("Deserialized: {:?}", deserialized);
    
    // Test tokio functionality
    let handle = tokio::spawn(async {
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        println!("Async task completed");
    });
    
    handle.await?;
    
    // Test reqwest (HTTP client)
    let client = reqwest::Client::new();
    let response = client
        .get("https://httpbin.org/json")
        .send()
        .await?;
        
    println!("HTTP Status: {}", response.status());
    
    // Test more complex serde usage
    let mut users = Vec::new();
    users.push(user);
    users.push(User {
        id: 2,
        name: "Jane Smith".to_string(),
        email: "jane@example.com".to_string(),
    });
    
    let response_obj = Response {
        total: users.len(),
        users,
    };
    
    let final_json = serde_json::to_string_pretty(&response_obj)?;
    println!("Final JSON:\n{}", final_json);
    
    Ok(())
}