use serde::{Deserialize, Serialize};

fn default_page() -> u32 {
    1
}

fn default_per_page() -> u32 {
    20
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthStatusDto {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConceptGraphNodeDto {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub point_name: Option<String>,
    #[serde(default)]
    pub native_faces: Vec<String>,
    #[serde(default)]
    pub derived_faces: Vec<String>,
    #[serde(default)]
    pub boundaries: Vec<String>,
    #[serde(default)]
    pub examples: Vec<String>,
    #[serde(default)]
    pub details: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    pub sort: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConceptGraphEdgeDto {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub from: String,
    pub to: String,
    pub sort: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConceptGraphDto {
    pub title: String,
    pub nodes: Vec<ConceptGraphNodeDto>,
    pub edges: Vec<ConceptGraphEdgeDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectionQueryDto {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_per_page")]
    pub per_page: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<String>,
}

impl Default for CollectionQueryDto {
    fn default() -> Self {
        Self {
            page: default_page(),
            per_page: default_per_page(),
            sort_by: None,
            sort_dir: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectionPageDto {
    pub page: u32,
    pub per_page: u32,
    pub total_items: usize,
    pub total_pages: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectionSummaryDto {
    pub total: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectionResponseDto<T, Q, S = CollectionSummaryDto> {
    pub items: Vec<T>,
    pub page: CollectionPageDto,
    pub query: Q,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<S>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InsightPreviewDto {
    pub id: String,
    pub title: String,
    pub date: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformSummaryDto {
    pub api_status: String,
    pub insights: Vec<InsightPreviewDto>,
    pub acg_configs: Vec<AcgConfigDto>,
    pub acg_upstreams: Vec<AcgUpstreamTargetDto>,
    pub ddp_resources: Vec<DdpResourceDto>,
    pub ddp_events: Vec<DdpEventDto>,
    pub ddp_incidents: Vec<DdpIncidentDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InsightDetailDto {
    pub id: String,
    pub title: String,
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub body: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct InsightsListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
}

impl From<intuitionlab_core::InsightPreview> for InsightPreviewDto {
    fn from(value: intuitionlab_core::InsightPreview) -> Self {
        Self {
            id: value.id,
            title: value.title,
            date: value.date,
        }
    }
}

impl From<intuitionlab_core::InsightDetail> for InsightDetailDto {
    fn from(value: intuitionlab_core::InsightDetail) -> Self {
        Self {
            id: value.id,
            title: value.title,
            date: value.date,
            subtitle: value.subtitle,
            body: value.body,
        }
    }
}

impl From<intuitionlab_core::ConceptGraphNode> for ConceptGraphNodeDto {
    fn from(value: intuitionlab_core::ConceptGraphNode) -> Self {
        Self {
            id: value.id,
            kind: value.kind,
            title: value.title,
            summary: value.summary,
            point_name: value.point_name,
            native_faces: value.native_faces,
            derived_faces: value.derived_faces,
            boundaries: value.boundaries,
            examples: value.examples,
            details: value.details,
            status: value.status,
            sort: value.sort,
        }
    }
}

impl From<intuitionlab_core::ConceptGraphEdge> for ConceptGraphEdgeDto {
    fn from(value: intuitionlab_core::ConceptGraphEdge) -> Self {
        Self {
            id: value.id,
            kind: value.kind,
            label: value.label,
            from: value.from,
            to: value.to,
            sort: value.sort,
        }
    }
}

impl From<intuitionlab_core::ConceptGraph> for ConceptGraphDto {
    fn from(value: intuitionlab_core::ConceptGraph) -> Self {
        Self {
            title: value.title,
            nodes: value.nodes.into_iter().map(Into::into).collect(),
            edges: value.edges.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcgConfigDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub host: String,
    pub upstream_id: String,
    pub upstream_name: String,
    pub upstream_base_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    pub environment: String,
    pub path_mode: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateAcgConfigRequestDto {
    pub name: String,
    pub slug: String,
    pub host: String,
    pub upstream_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    pub environment: String,
    pub path_mode: String,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateAcgConfigRequestDto {
    pub name: String,
    pub host: String,
    pub upstream_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub certificate_ref: Option<String>,
    pub environment: String,
    pub path_mode: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcgConfigListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcgUpstreamTargetDto {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub base_url: String,
    pub zone: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateAcgUpstreamTargetRequestDto {
    pub name: String,
    pub slug: String,
    pub base_url: String,
    pub zone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateAcgUpstreamTargetRequestDto {
    pub name: String,
    pub base_url: String,
    pub zone: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AcgUpstreamListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TransitionAcgConfigStatusRequestDto {
    pub target_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpResourceDto {
    pub id: String,
    pub name: String,
    pub protocol: String,
    pub entry_slug: String,
    pub response_profile: String,
    pub deployment_zone: String,
    pub status: String,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpResourceListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deployment_zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpEventDto {
    pub id: String,
    pub asset_entry_slug: String,
    pub title: String,
    pub source_ip: String,
    pub attack_phase: String,
    pub risk_level: String,
    pub status: String,
    pub summary: String,
    pub observed_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpEventListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_phase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_entry_slug: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpIncidentDto {
    pub id: String,
    pub event_id: String,
    pub asset_entry_slug: String,
    pub title: String,
    pub status: String,
    pub verdict: String,
    pub summary: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DdpIncidentListQueryDto {
    #[serde(flatten, default)]
    pub collection: CollectionQueryDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateDdpResourceRequestDto {
    pub name: String,
    pub protocol: String,
    pub entry_slug: String,
    pub response_profile: String,
    pub deployment_zone: String,
    pub status: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateDdpEventRequestDto {
    pub asset_entry_slug: String,
    pub title: String,
    pub source_ip: String,
    pub attack_phase: String,
    pub risk_level: String,
    pub status: String,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateDdpIncidentRequestDto {
    pub event_id: String,
    pub title: String,
    pub status: String,
    pub verdict: String,
    pub summary: String,
}

impl From<intuitionlab_core::AcgUpstreamTarget> for AcgUpstreamTargetDto {
    fn from(value: intuitionlab_core::AcgUpstreamTarget) -> Self {
        Self {
            id: value.id,
            name: value.name,
            slug: value.slug,
            base_url: value.base_url,
            zone: value.zone.as_str().to_string(),
            created_at: value.created_at,
        }
    }
}

impl From<intuitionlab_core::AcgConfigView> for AcgConfigDto {
    fn from(value: intuitionlab_core::AcgConfigView) -> Self {
        Self {
            id: value.id,
            name: value.name,
            slug: value.slug,
            host: value.host,
            upstream_id: value.upstream_id,
            upstream_name: value.upstream_name,
            upstream_base_url: value.upstream_base_url,
            certificate_ref: value.certificate_ref,
            environment: value.environment.as_str().to_string(),
            path_mode: value.path_mode.as_str().to_string(),
            status: value.status.as_str().to_string(),
            created_at: value.created_at,
        }
    }
}

impl From<intuitionlab_core::DdpResource> for DdpResourceDto {
    fn from(value: intuitionlab_core::DdpResource) -> Self {
        Self {
            id: value.id,
            name: value.name,
            protocol: value.protocol,
            entry_slug: value.entry_slug,
            response_profile: value.response_profile,
            deployment_zone: value.deployment_zone.as_str().to_string(),
            status: value.status.as_str().to_string(),
            tags: value.tags,
            created_at: value.created_at,
        }
    }
}

impl From<intuitionlab_core::DdpEvent> for DdpEventDto {
    fn from(value: intuitionlab_core::DdpEvent) -> Self {
        Self {
            id: value.id,
            asset_entry_slug: value.asset_entry_slug,
            title: value.title,
            source_ip: value.source_ip,
            attack_phase: value.attack_phase.as_str().to_string(),
            risk_level: value.risk_level.as_str().to_string(),
            status: value.status.as_str().to_string(),
            summary: value.summary,
            observed_at: value.observed_at,
        }
    }
}

impl From<intuitionlab_core::DdpIncident> for DdpIncidentDto {
    fn from(value: intuitionlab_core::DdpIncident) -> Self {
        Self {
            id: value.id,
            event_id: value.event_id,
            asset_entry_slug: value.asset_entry_slug,
            title: value.title,
            status: value.status.as_str().to_string(),
            verdict: value.verdict.as_str().to_string(),
            summary: value.summary,
            created_at: value.created_at,
        }
    }
}

pub type InsightCollectionDto = CollectionResponseDto<InsightPreviewDto, InsightsListQueryDto>;
pub type AcgConfigCollectionDto = CollectionResponseDto<AcgConfigDto, AcgConfigListQueryDto>;
pub type AcgUpstreamCollectionDto =
    CollectionResponseDto<AcgUpstreamTargetDto, AcgUpstreamListQueryDto>;
pub type DdpResourceCollectionDto = CollectionResponseDto<DdpResourceDto, DdpResourceListQueryDto>;
pub type DdpEventCollectionDto = CollectionResponseDto<DdpEventDto, DdpEventListQueryDto>;
pub type DdpIncidentCollectionDto = CollectionResponseDto<DdpIncidentDto, DdpIncidentListQueryDto>;
