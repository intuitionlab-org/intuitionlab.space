use crate::{
    AcgConfigListQueryDto, AcgUpstreamListQueryDto, ApiError, ApiResult, CollectionQueryDto,
    DdpEventListQueryDto, DdpIncidentListQueryDto, DdpResourceListQueryDto, InsightsListQueryDto,
};

const MAX_PER_PAGE: u32 = 100;

pub fn parse_acg_environment(value: &str) -> ApiResult<intuitionlab_core::AcgEnvironment> {
    match value.trim().to_ascii_lowercase().as_str() {
        "production" | "prod" => Ok(intuitionlab_core::AcgEnvironment::Production),
        "staging" | "stage" => Ok(intuitionlab_core::AcgEnvironment::Staging),
        "testing" | "test" => Ok(intuitionlab_core::AcgEnvironment::Testing),
        _ => Err(ApiError::Validation(format!(
            "unsupported acg environment `{value}`"
        ))),
    }
}

pub fn parse_acg_path_mode(value: &str) -> ApiResult<intuitionlab_core::AcgPathMode> {
    match value.trim().to_ascii_lowercase().as_str() {
        "keep_prefix" | "keep-prefix" | "keep" => Ok(intuitionlab_core::AcgPathMode::KeepPrefix),
        "strip_prefix" | "strip-prefix" | "strip" => {
            Ok(intuitionlab_core::AcgPathMode::StripPrefix)
        }
        _ => Err(ApiError::Validation(format!(
            "unsupported acg path mode `{value}`"
        ))),
    }
}

pub fn parse_acg_status(value: &str) -> ApiResult<intuitionlab_core::AcgEntryStatus> {
    match value.trim().to_ascii_lowercase().as_str() {
        "draft" => Ok(intuitionlab_core::AcgEntryStatus::Draft),
        "ready" => Ok(intuitionlab_core::AcgEntryStatus::Ready),
        "disabled" => Ok(intuitionlab_core::AcgEntryStatus::Disabled),
        _ => Err(ApiError::Validation(format!(
            "unsupported acg status `{value}`"
        ))),
    }
}

pub fn parse_acg_upstream_zone(value: &str) -> ApiResult<intuitionlab_core::AcgUpstreamZone> {
    match value.trim().to_ascii_lowercase().as_str() {
        "internal" => Ok(intuitionlab_core::AcgUpstreamZone::Internal),
        "partner" => Ok(intuitionlab_core::AcgUpstreamZone::Partner),
        "public_cloud" | "public-cloud" | "cloud" => {
            Ok(intuitionlab_core::AcgUpstreamZone::PublicCloud)
        }
        _ => Err(ApiError::Validation(format!(
            "unsupported acg upstream zone `{value}`"
        ))),
    }
}

pub fn parse_ddp_deployment_zone(value: &str) -> ApiResult<intuitionlab_core::DdpDeploymentZone> {
    match value.trim().to_ascii_lowercase().as_str() {
        "internet_edge" | "internet-edge" | "edge" => {
            Ok(intuitionlab_core::DdpDeploymentZone::InternetEdge)
        }
        "intranet" => Ok(intuitionlab_core::DdpDeploymentZone::Intranet),
        "datacenter" | "data-center" => Ok(intuitionlab_core::DdpDeploymentZone::Datacenter),
        "industrial" | "ot" => Ok(intuitionlab_core::DdpDeploymentZone::Industrial),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp deployment zone `{value}`"
        ))),
    }
}

pub fn parse_ddp_status(value: &str) -> ApiResult<intuitionlab_core::DdpAssetStatus> {
    match value.trim().to_ascii_lowercase().as_str() {
        "draft" => Ok(intuitionlab_core::DdpAssetStatus::Draft),
        "active" => Ok(intuitionlab_core::DdpAssetStatus::Active),
        "retired" => Ok(intuitionlab_core::DdpAssetStatus::Retired),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp status `{value}`"
        ))),
    }
}

pub fn parse_ddp_attack_phase(value: &str) -> ApiResult<intuitionlab_core::DdpAttackPhase> {
    match value.trim().to_ascii_lowercase().as_str() {
        "reconnaissance" | "recon" => Ok(intuitionlab_core::DdpAttackPhase::Reconnaissance),
        "credential_access" | "credential-access" | "credential" => {
            Ok(intuitionlab_core::DdpAttackPhase::CredentialAccess)
        }
        "lateral_movement" | "lateral-movement" | "lateral" => {
            Ok(intuitionlab_core::DdpAttackPhase::LateralMovement)
        }
        "execution" => Ok(intuitionlab_core::DdpAttackPhase::Execution),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp attack phase `{value}`"
        ))),
    }
}

pub fn parse_ddp_risk_level(value: &str) -> ApiResult<intuitionlab_core::DdpRiskLevel> {
    match value.trim().to_ascii_lowercase().as_str() {
        "low" => Ok(intuitionlab_core::DdpRiskLevel::Low),
        "medium" => Ok(intuitionlab_core::DdpRiskLevel::Medium),
        "high" => Ok(intuitionlab_core::DdpRiskLevel::High),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp risk level `{value}`"
        ))),
    }
}

pub fn parse_ddp_event_status(value: &str) -> ApiResult<intuitionlab_core::DdpEventStatus> {
    match value.trim().to_ascii_lowercase().as_str() {
        "open" => Ok(intuitionlab_core::DdpEventStatus::Open),
        "investigating" => Ok(intuitionlab_core::DdpEventStatus::Investigating),
        "closed" => Ok(intuitionlab_core::DdpEventStatus::Closed),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp event status `{value}`"
        ))),
    }
}

pub fn parse_ddp_incident_status(value: &str) -> ApiResult<intuitionlab_core::DdpIncidentStatus> {
    match value.trim().to_ascii_lowercase().as_str() {
        "new" => Ok(intuitionlab_core::DdpIncidentStatus::New),
        "triaging" => Ok(intuitionlab_core::DdpIncidentStatus::Triaging),
        "resolved" => Ok(intuitionlab_core::DdpIncidentStatus::Resolved),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp incident status `{value}`"
        ))),
    }
}

pub fn parse_ddp_incident_verdict(value: &str) -> ApiResult<intuitionlab_core::DdpIncidentVerdict> {
    match value.trim().to_ascii_lowercase().as_str() {
        "unknown" => Ok(intuitionlab_core::DdpIncidentVerdict::Unknown),
        "malicious" => Ok(intuitionlab_core::DdpIncidentVerdict::Malicious),
        "benign" => Ok(intuitionlab_core::DdpIncidentVerdict::Benign),
        _ => Err(ApiError::Validation(format!(
            "unsupported ddp incident verdict `{value}`"
        ))),
    }
}

fn normalize_optional_text(value: Option<String>, field_name: &str) -> ApiResult<Option<String>> {
    value
        .map(|raw| {
            let normalized = raw.trim().to_ascii_lowercase().replace('-', "_");
            if normalized.is_empty() {
                Err(ApiError::Validation(format!(
                    "`{field_name}` must not be empty"
                )))
            } else {
                Ok::<String, ApiError>(normalized)
            }
        })
        .transpose()
}

fn normalize_sort_field(value: &str, allowed: &[&str], label: &str) -> ApiResult<String> {
    let normalized = value.trim().to_ascii_lowercase().replace('-', "_");
    if allowed.iter().any(|candidate| *candidate == normalized) {
        Ok(normalized)
    } else {
        Err(ApiError::Validation(format!(
            "unsupported {label} sort field `{value}`"
        )))
    }
}

pub fn normalize_collection_query(mut query: CollectionQueryDto) -> ApiResult<CollectionQueryDto> {
    if query.page == 0 {
        return Err(ApiError::Validation("`page` must be >= 1".to_string()));
    }
    if query.per_page == 0 {
        return Err(ApiError::Validation("`per_page` must be >= 1".to_string()));
    }
    if query.per_page > MAX_PER_PAGE {
        return Err(ApiError::Validation(format!(
            "`per_page` must be <= {MAX_PER_PAGE}"
        )));
    }
    if query.sort_dir.is_some() && query.sort_by.is_none() {
        return Err(ApiError::Validation(
            "`sort_dir` requires `sort_by`".to_string(),
        ));
    }
    query.sort_dir = query
        .sort_dir
        .as_deref()
        .map(|value| match value.trim().to_ascii_lowercase().as_str() {
            "asc" => Ok::<String, ApiError>("asc".to_string()),
            "desc" => Ok::<String, ApiError>("desc".to_string()),
            _ => Err(ApiError::Validation(format!(
                "unsupported sort direction `{value}`"
            ))),
        })
        .transpose()?;
    Ok(query)
}

pub fn normalize_insights_list_query(
    mut query: InsightsListQueryDto,
) -> ApiResult<InsightsListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| normalize_sort_field(value, &["date", "title"], "insights"))
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    Ok(query)
}

pub fn normalize_acg_config_list_query(
    mut query: AcgConfigListQueryDto,
) -> ApiResult<AcgConfigListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| {
            normalize_sort_field(
                value,
                &["created_at", "name", "status", "environment", "host"],
                "acg config",
            )
        })
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    query.status = query
        .status
        .map(|value| {
            parse_acg_status(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.environment = query
        .environment
        .map(|value| {
            parse_acg_environment(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    Ok(query)
}

pub fn normalize_acg_upstream_list_query(
    mut query: AcgUpstreamListQueryDto,
) -> ApiResult<AcgUpstreamListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| normalize_sort_field(value, &["created_at", "name", "zone"], "acg upstream"))
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    query.zone = query
        .zone
        .map(|value| {
            parse_acg_upstream_zone(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase().replace('-', "_"))
        })
        .transpose()?;
    Ok(query)
}

pub fn normalize_ddp_resource_list_query(
    mut query: DdpResourceListQueryDto,
) -> ApiResult<DdpResourceListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| {
            normalize_sort_field(
                value,
                &[
                    "created_at",
                    "name",
                    "protocol",
                    "deployment_zone",
                    "status",
                ],
                "ddp resource",
            )
        })
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    query.protocol = normalize_optional_text(query.protocol, "protocol")?;
    query.deployment_zone = query
        .deployment_zone
        .map(|value| {
            parse_ddp_deployment_zone(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase().replace('-', "_"))
        })
        .transpose()?;
    query.status = query
        .status
        .map(|value| {
            parse_ddp_status(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.tag = normalize_optional_text(query.tag, "tag")?;
    Ok(query)
}

pub fn normalize_ddp_event_list_query(
    mut query: DdpEventListQueryDto,
) -> ApiResult<DdpEventListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| {
            normalize_sort_field(
                value,
                &[
                    "observed_at",
                    "title",
                    "attack_phase",
                    "risk_level",
                    "status",
                ],
                "ddp event",
            )
        })
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    query.attack_phase = query
        .attack_phase
        .map(|value| {
            parse_ddp_attack_phase(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase().replace('-', "_"))
        })
        .transpose()?;
    query.risk_level = query
        .risk_level
        .map(|value| {
            parse_ddp_risk_level(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.status = query
        .status
        .map(|value| {
            parse_ddp_event_status(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.asset_entry_slug = normalize_optional_text(query.asset_entry_slug, "asset_entry_slug")?;
    Ok(query)
}

pub fn normalize_ddp_incident_list_query(
    mut query: DdpIncidentListQueryDto,
) -> ApiResult<DdpIncidentListQueryDto> {
    query.collection = normalize_collection_query(query.collection)?;
    query.collection.sort_by = query
        .collection
        .sort_by
        .as_deref()
        .map(|value| {
            normalize_sort_field(
                value,
                &["created_at", "title", "status", "verdict"],
                "ddp incident",
            )
        })
        .transpose()?;
    if query.collection.sort_by.is_some() && query.collection.sort_dir.is_none() {
        query.collection.sort_dir = Some("desc".to_string());
    }
    query.status = query
        .status
        .map(|value| {
            parse_ddp_incident_status(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.verdict = query
        .verdict
        .map(|value| {
            parse_ddp_incident_verdict(&value)?;
            Ok::<String, ApiError>(value.trim().to_ascii_lowercase())
        })
        .transpose()?;
    query.event_id = normalize_optional_text(query.event_id, "event_id")?;
    Ok(query)
}
