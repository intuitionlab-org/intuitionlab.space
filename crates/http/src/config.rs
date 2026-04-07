use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpServeConfig {
    pub port: u16,
    pub host: String,
}
