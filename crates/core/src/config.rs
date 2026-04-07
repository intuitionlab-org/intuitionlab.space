use serde::{Deserialize, Serialize};

/// Backend boot 所需参数，无隐式环境依赖。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendConfig {
    pub data_dir: std::path::PathBuf,
    pub log_level: String,
}
