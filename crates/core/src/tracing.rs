//! 可观测性：tracing 初始化由 core 约定，server 调用。

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// 按 log_level 初始化 tracing；若未设置 RUST_LOG 则使用 log_level。
/// 返回 Ok(()) 表示已初始化或已忽略（重复 init 会忽略）。
pub fn init_tracing(log_level: &str) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(log_level));
    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .try_init()?;
    Ok(())
}
