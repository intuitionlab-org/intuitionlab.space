use serde::{Deserialize, Serialize};

/// 应用控制网关配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcgConfig {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub host: String,
    pub upstream_id: String,
    pub certificate_ref: Option<String>,
    pub environment: AcgEnvironment,
    pub path_mode: AcgPathMode,
    pub status: AcgEntryStatus,
    pub created_at: String,
}

/// ACG 配置的组装读模型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcgConfigView {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub host: String,
    pub upstream_id: String,
    pub upstream_name: String,
    pub upstream_base_url: String,
    pub certificate_ref: Option<String>,
    pub environment: AcgEnvironment,
    pub path_mode: AcgPathMode,
    pub status: AcgEntryStatus,
    pub created_at: String,
}

/// 创建应用控制网关配置时的最小输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewAcgConfig {
    pub name: String,
    pub slug: String,
    pub host: String,
    pub upstream_id: String,
    pub certificate_ref: Option<String>,
    pub environment: AcgEnvironment,
    pub path_mode: AcgPathMode,
    pub status: Option<AcgEntryStatus>,
}

/// 更新应用控制网关配置时的最小输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateAcgConfig {
    pub name: String,
    pub host: String,
    pub upstream_id: String,
    pub certificate_ref: Option<String>,
    pub environment: AcgEnvironment,
    pub path_mode: AcgPathMode,
}

/// ACG 上游目标对象。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcgUpstreamTarget {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub base_url: String,
    pub zone: AcgUpstreamZone,
    pub created_at: String,
}

/// 创建 ACG 上游目标时的最小输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewAcgUpstreamTarget {
    pub name: String,
    pub slug: String,
    pub base_url: String,
    pub zone: AcgUpstreamZone,
}

/// 更新 ACG 上游目标时的最小输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateAcgUpstreamTarget {
    pub name: String,
    pub base_url: String,
    pub zone: AcgUpstreamZone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcgEnvironment {
    Production,
    Staging,
    Testing,
}

impl AcgEnvironment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Production => "production",
            Self::Staging => "staging",
            Self::Testing => "testing",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcgPathMode {
    KeepPrefix,
    StripPrefix,
}

impl AcgPathMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::KeepPrefix => "keep_prefix",
            Self::StripPrefix => "strip_prefix",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcgEntryStatus {
    Draft,
    Ready,
    Disabled,
}

impl AcgEntryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Ready => "ready",
            Self::Disabled => "disabled",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AcgUpstreamZone {
    Internal,
    Partner,
    PublicCloud,
}

impl AcgUpstreamZone {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Partner => "partner",
            Self::PublicCloud => "public_cloud",
        }
    }
}
