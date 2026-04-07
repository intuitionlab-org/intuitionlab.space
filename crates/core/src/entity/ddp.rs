use serde::{Deserialize, Serialize};

/// 欺骗防御平台中的资源配置。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DdpResource {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub entry_slug: String,
    pub response_profile: String,
    pub deployment_zone: DdpDeploymentZone,
    pub status: DdpAssetStatus,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DdpEvent {
    pub id: String,
    pub asset_entry_slug: String,
    pub title: String,
    pub source_ip: String,
    pub attack_phase: DdpAttackPhase,
    pub risk_level: DdpRiskLevel,
    pub status: DdpEventStatus,
    pub summary: String,
    pub observed_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DdpIncident {
    pub id: String,
    pub event_id: String,
    pub asset_entry_slug: String,
    pub title: String,
    pub status: DdpIncidentStatus,
    pub verdict: DdpIncidentVerdict,
    pub summary: String,
    pub created_at: String,
}

/// 创建欺骗资源时的最小输入。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewDdpResource {
    pub name: String,
    pub protocol: String,
    pub entry_slug: String,
    pub response_profile: String,
    pub deployment_zone: DdpDeploymentZone,
    pub status: Option<DdpAssetStatus>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewDdpEvent {
    pub asset_entry_slug: String,
    pub title: String,
    pub source_ip: String,
    pub attack_phase: DdpAttackPhase,
    pub risk_level: DdpRiskLevel,
    pub status: DdpEventStatus,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewDdpIncident {
    pub event_id: String,
    pub title: String,
    pub status: DdpIncidentStatus,
    pub verdict: DdpIncidentVerdict,
    pub summary: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpDeploymentZone {
    InternetEdge,
    Intranet,
    Datacenter,
    Industrial,
}

impl DdpDeploymentZone {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InternetEdge => "internet_edge",
            Self::Intranet => "intranet",
            Self::Datacenter => "datacenter",
            Self::Industrial => "industrial",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpAssetStatus {
    Draft,
    Active,
    Retired,
}

impl DdpAssetStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Retired => "retired",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpAttackPhase {
    Reconnaissance,
    CredentialAccess,
    LateralMovement,
    Execution,
}

impl DdpAttackPhase {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Reconnaissance => "reconnaissance",
            Self::CredentialAccess => "credential_access",
            Self::LateralMovement => "lateral_movement",
            Self::Execution => "execution",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpRiskLevel {
    Low,
    Medium,
    High,
}

impl DdpRiskLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpEventStatus {
    Open,
    Investigating,
    Closed,
}

impl DdpEventStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Investigating => "investigating",
            Self::Closed => "closed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpIncidentStatus {
    New,
    Triaging,
    Resolved,
}

impl DdpIncidentStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::New => "new",
            Self::Triaging => "triaging",
            Self::Resolved => "resolved",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DdpIncidentVerdict {
    Unknown,
    Malicious,
    Benign,
}

impl DdpIncidentVerdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Malicious => "malicious",
            Self::Benign => "benign",
        }
    }
}
