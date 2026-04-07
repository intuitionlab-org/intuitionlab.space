use crate::service::util::{now_timestamp_string, slugify};
use crate::{
    AcgConfig, AcgConfigView, AcgEntryStatus, AcgEnvironment, AcgUpstreamTarget, AppError,
    AppState, NewAcgConfig, NewAcgUpstreamTarget, UpdateAcgConfig, UpdateAcgUpstreamTarget,
};
use std::collections::HashMap;

pub async fn list_acg_upstream_targets(
    state: &AppState,
) -> Result<Vec<AcgUpstreamTarget>, AppError> {
    let upstream_targets = state
        .acg_upstream_targets
        .read()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;

    let mut values = upstream_targets.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(values)
}

pub async fn get_acg_upstream_target(
    state: &AppState,
    id: &str,
) -> Result<Option<AcgUpstreamTarget>, AppError> {
    let upstream_targets = state
        .acg_upstream_targets
        .read()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;
    Ok(upstream_targets.get(id).cloned())
}

pub async fn list_acg_config_views(state: &AppState) -> Result<Vec<AcgConfigView>, AppError> {
    let upstream_index = snapshot_acg_upstream_index(state)?;
    Ok(list_acg_configs(state)
        .await?
        .into_iter()
        .map(|config| build_acg_config_view(&upstream_index, config))
        .collect::<Result<Vec<_>, _>>()?)
}

pub async fn get_acg_config_view(
    state: &AppState,
    id: &str,
) -> Result<Option<AcgConfigView>, AppError> {
    let Some(config) = get_acg_config(state, id).await? else {
        return Ok(None);
    };
    let upstream_index = snapshot_acg_upstream_index(state)?;
    Ok(Some(build_acg_config_view(&upstream_index, config)?))
}

pub async fn create_acg_upstream_target(
    state: &AppState,
    input: NewAcgUpstreamTarget,
) -> Result<AcgUpstreamTarget, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation(
            "acg upstream target name is empty".into(),
        ));
    }

    let base_url = input.base_url.trim().to_string();
    validate_acg_upstream_base_url(&base_url)?;

    let preferred_slug = slugify(if input.slug.trim().is_empty() {
        &name
    } else {
        input.slug.trim()
    });
    if preferred_slug.is_empty() {
        return Err(AppError::Validation(
            "acg upstream target slug is empty".into(),
        ));
    }

    let mut upstream_targets = state
        .acg_upstream_targets
        .write()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;

    if upstream_base_url_conflicts(&upstream_targets, &base_url, None) {
        return Err(AppError::Validation(format!(
            "acg upstream base_url `{base_url}` already exists"
        )));
    }

    let slug = unique_acg_upstream_slug(&upstream_targets, &preferred_slug);
    let created_at = now_timestamp_string();
    let upstream_target = AcgUpstreamTarget {
        id: slug.clone(),
        name,
        slug: slug.clone(),
        base_url,
        zone: input.zone,
        created_at,
    };

    upstream_targets.insert(slug, upstream_target.clone());
    Ok(upstream_target)
}

pub async fn update_acg_upstream_target(
    state: &AppState,
    id: &str,
    input: UpdateAcgUpstreamTarget,
) -> Result<AcgUpstreamTarget, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation(
            "acg upstream target name is empty".into(),
        ));
    }

    let base_url = input.base_url.trim().to_string();
    validate_acg_upstream_base_url(&base_url)?;

    let mut upstream_targets = state
        .acg_upstream_targets
        .write()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;

    let current = upstream_targets
        .get(id)
        .cloned()
        .ok_or_else(|| AppError::NotFound(format!("acg upstream target `{id}` not found")))?;

    if upstream_base_url_conflicts(&upstream_targets, &base_url, Some(id)) {
        return Err(AppError::Validation(format!(
            "acg upstream base_url `{base_url}` already exists"
        )));
    }

    let updated = AcgUpstreamTarget {
        name,
        base_url,
        zone: input.zone,
        ..current
    };

    upstream_targets.insert(updated.id.clone(), updated.clone());
    Ok(updated)
}

pub async fn delete_acg_upstream_target(state: &AppState, id: &str) -> Result<(), AppError> {
    let acg_configs = state
        .acg_configs
        .read()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;
    if acg_configs.values().any(|config| config.upstream_id == id) {
        return Err(AppError::Validation(format!(
            "acg upstream target `{id}` is still referenced by configs"
        )));
    }
    drop(acg_configs);

    let mut upstream_targets = state
        .acg_upstream_targets
        .write()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;

    if upstream_targets.remove(id).is_some() {
        Ok(())
    } else {
        Err(AppError::NotFound(format!(
            "acg upstream target `{id}` not found"
        )))
    }
}

pub async fn list_acg_configs(state: &AppState) -> Result<Vec<AcgConfig>, AppError> {
    let acg_configs = state
        .acg_configs
        .read()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;

    let mut values = acg_configs.values().cloned().collect::<Vec<_>>();
    values.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    Ok(values)
}

pub async fn get_acg_config(state: &AppState, id: &str) -> Result<Option<AcgConfig>, AppError> {
    let acg_configs = state
        .acg_configs
        .read()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;
    Ok(acg_configs.get(id).cloned())
}

pub async fn create_acg_config(
    state: &AppState,
    input: NewAcgConfig,
) -> Result<AcgConfig, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("acg config name is empty".into()));
    }

    let host = input.host.trim().to_ascii_lowercase();
    if host.is_empty() {
        return Err(AppError::Validation("acg config host is empty".into()));
    }
    if !is_valid_acg_host(&host) {
        return Err(AppError::Validation(format!("invalid acg host `{host}`")));
    }

    let upstream_id = input.upstream_id.trim().to_string();
    if upstream_id.is_empty() {
        return Err(AppError::Validation(
            "acg config upstream_id is empty".into(),
        ));
    }
    let upstream_target = required_acg_upstream_target(state, &upstream_id)?;
    let certificate_ref = normalize_optional_string(input.certificate_ref);

    let preferred_slug = slugify(if input.slug.trim().is_empty() {
        &name
    } else {
        input.slug.trim()
    });
    if preferred_slug.is_empty() {
        return Err(AppError::Validation("acg config slug is empty".into()));
    }

    let mut acg_configs = state
        .acg_configs
        .write()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;

    if host_conflicts(&acg_configs, &host, input.environment, None) {
        return Err(AppError::Validation(format!(
            "acg host `{host}` already exists in environment `{}`",
            input.environment.as_str()
        )));
    }

    let slug = unique_acg_slug(&acg_configs, &preferred_slug, input.environment);
    let created_at = now_timestamp_string();
    let status = input.status.unwrap_or(AcgEntryStatus::Draft);

    if matches!(status, AcgEntryStatus::Ready) {
        validate_ready_transition(
            &name,
            &host,
            &upstream_target.base_url,
            input.environment,
            certificate_ref.as_deref(),
        )?;
    }

    let acg_config = AcgConfig {
        id: slug.clone(),
        name,
        slug: slug.clone(),
        host,
        upstream_id,
        certificate_ref,
        environment: input.environment,
        path_mode: input.path_mode,
        status,
        created_at,
    };

    acg_configs.insert(slug, acg_config.clone());

    Ok(acg_config)
}

pub async fn delete_acg_config(state: &AppState, id: &str) -> Result<(), AppError> {
    let mut acg_configs = state
        .acg_configs
        .write()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;

    if acg_configs.remove(id).is_some() {
        Ok(())
    } else {
        Err(AppError::NotFound(format!("acg config `{id}` not found")))
    }
}

pub async fn update_acg_config(
    state: &AppState,
    id: &str,
    input: UpdateAcgConfig,
) -> Result<AcgConfig, AppError> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("acg config name is empty".into()));
    }

    let host = input.host.trim().to_ascii_lowercase();
    if host.is_empty() {
        return Err(AppError::Validation("acg config host is empty".into()));
    }
    if !is_valid_acg_host(&host) {
        return Err(AppError::Validation(format!("invalid acg host `{host}`")));
    }

    let upstream_id = input.upstream_id.trim().to_string();
    if upstream_id.is_empty() {
        return Err(AppError::Validation(
            "acg config upstream_id is empty".into(),
        ));
    }
    let upstream_target = required_acg_upstream_target(state, &upstream_id)?;
    let certificate_ref = normalize_optional_string(input.certificate_ref);

    let mut acg_configs = state
        .acg_configs
        .write()
        .map_err(|_| AppError::Config("acg config store poisoned".into()))?;

    let current = acg_configs
        .get(id)
        .cloned()
        .ok_or_else(|| AppError::NotFound(format!("acg config `{id}` not found")))?;

    if host_conflicts(&acg_configs, &host, input.environment, Some(id)) {
        return Err(AppError::Validation(format!(
            "acg host `{host}` already exists in environment `{}`",
            input.environment.as_str()
        )));
    }

    if matches!(current.status, AcgEntryStatus::Ready) {
        validate_ready_transition(
            &name,
            &host,
            &upstream_target.base_url,
            input.environment,
            certificate_ref.as_deref(),
        )?;
    }

    let updated = AcgConfig {
        name,
        host,
        upstream_id,
        certificate_ref,
        environment: input.environment,
        path_mode: input.path_mode,
        ..current
    };

    acg_configs.insert(updated.id.clone(), updated.clone());
    Ok(updated)
}

pub async fn transition_acg_config_status(
    state: &AppState,
    id: &str,
    target_status: AcgEntryStatus,
) -> Result<AcgConfig, AppError> {
    loop {
        let current = {
            let acg_configs = state
                .acg_configs
                .read()
                .map_err(|_| AppError::Config("acg config store poisoned".into()))?;
            acg_configs
                .get(id)
                .cloned()
                .ok_or_else(|| AppError::NotFound(format!("acg config `{id}` not found")))?
        };

        if current.status == target_status {
            return Ok(current);
        }

        let next_status = match (current.status, target_status) {
            (AcgEntryStatus::Draft, AcgEntryStatus::Ready)
            | (AcgEntryStatus::Disabled, AcgEntryStatus::Ready) => {
                let upstream_target = required_acg_upstream_target(state, &current.upstream_id)?;
                validate_ready_transition(
                    &current.name,
                    &current.host,
                    &upstream_target.base_url,
                    current.environment,
                    current.certificate_ref.as_deref(),
                )?;
                AcgEntryStatus::Ready
            }
            (AcgEntryStatus::Ready, AcgEntryStatus::Disabled)
            | (AcgEntryStatus::Draft, AcgEntryStatus::Disabled) => AcgEntryStatus::Disabled,
            _ => {
                return Err(AppError::Validation(format!(
                    "unsupported acg status transition `{}` -> `{}`",
                    current.status.as_str(),
                    target_status.as_str()
                )))
            }
        };

        let mut acg_configs = state
            .acg_configs
            .write()
            .map_err(|_| AppError::Config("acg config store poisoned".into()))?;
        let Some(live) = acg_configs.get(id).cloned() else {
            return Err(AppError::NotFound(format!("acg config `{id}` not found")));
        };

        if live != current {
            continue;
        }

        let updated = AcgConfig {
            status: next_status,
            ..live
        };
        acg_configs.insert(updated.id.clone(), updated.clone());
        return Ok(updated);
    }
}

fn unique_acg_slug(
    acg_configs: &HashMap<String, AcgConfig>,
    preferred_slug: &str,
    environment: AcgEnvironment,
) -> String {
    if !slug_conflicts(acg_configs, preferred_slug, environment) {
        return preferred_slug.to_string();
    }

    for idx in 2..10_000 {
        let candidate = format!("{preferred_slug}-{idx}");
        if !slug_conflicts(acg_configs, &candidate, environment) {
            return candidate;
        }
    }

    preferred_slug.to_string()
}

fn unique_acg_upstream_slug(
    upstream_targets: &HashMap<String, AcgUpstreamTarget>,
    preferred_slug: &str,
) -> String {
    if !upstream_slug_conflicts(upstream_targets, preferred_slug) {
        return preferred_slug.to_string();
    }

    for idx in 2..10_000 {
        let candidate = format!("{preferred_slug}-{idx}");
        if !upstream_slug_conflicts(upstream_targets, &candidate) {
            return candidate;
        }
    }

    preferred_slug.to_string()
}

fn slug_conflicts(
    acg_configs: &HashMap<String, AcgConfig>,
    slug: &str,
    environment: AcgEnvironment,
) -> bool {
    acg_configs
        .values()
        .any(|item| item.slug == slug && item.environment == environment)
}

fn upstream_slug_conflicts(
    upstream_targets: &HashMap<String, AcgUpstreamTarget>,
    slug: &str,
) -> bool {
    upstream_targets.values().any(|item| item.slug == slug)
}

fn host_conflicts(
    acg_configs: &HashMap<String, AcgConfig>,
    host: &str,
    environment: AcgEnvironment,
    current_id: Option<&str>,
) -> bool {
    acg_configs.values().any(|item| {
        item.host == host
            && item.environment == environment
            && current_id.map(|id| item.id != id).unwrap_or(true)
    })
}

fn upstream_base_url_conflicts(
    upstream_targets: &HashMap<String, AcgUpstreamTarget>,
    base_url: &str,
    current_id: Option<&str>,
) -> bool {
    upstream_targets
        .values()
        .any(|item| item.base_url == base_url && current_id.map(|id| item.id != id).unwrap_or(true))
}

fn validate_ready_transition(
    name: &str,
    host: &str,
    upstream_base_url: &str,
    environment: AcgEnvironment,
    certificate_ref: Option<&str>,
) -> Result<(), AppError> {
    if name.trim().is_empty() {
        return Err(AppError::Validation(
            "ready acg config requires a non-empty name".into(),
        ));
    }

    if host.trim().is_empty() {
        return Err(AppError::Validation(
            "ready acg config requires a non-empty host".into(),
        ));
    }

    if !(upstream_base_url.starts_with("http://") || upstream_base_url.starts_with("https://")) {
        return Err(AppError::Validation(
            "ready acg config requires a valid upstream_base_url".into(),
        ));
    }

    if requires_certificate_for_ready(environment, host) && certificate_ref.is_none() {
        return Err(AppError::Validation(
            "ready production external acg config requires certificate_ref".into(),
        ));
    }

    Ok(())
}

fn requires_certificate_for_ready(environment: AcgEnvironment, host: &str) -> bool {
    matches!(environment, AcgEnvironment::Production) && !host.ends_with(".internal")
}

fn is_valid_acg_host(host: &str) -> bool {
    host.chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-')
}

fn normalize_optional_string(value: Option<String>) -> Option<String> {
    value.and_then(|raw| {
        let normalized = raw.trim().to_string();
        (!normalized.is_empty()).then_some(normalized)
    })
}

fn validate_acg_upstream_base_url(base_url: &str) -> Result<(), AppError> {
    if !(base_url.starts_with("http://") || base_url.starts_with("https://")) {
        return Err(AppError::Validation(
            "acg upstream base_url must start with http:// or https://".into(),
        ));
    }
    Ok(())
}

fn required_acg_upstream_target(state: &AppState, id: &str) -> Result<AcgUpstreamTarget, AppError> {
    let upstream_targets = state
        .acg_upstream_targets
        .read()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;
    upstream_targets.get(id).cloned().ok_or_else(|| {
        AppError::Validation(format!(
            "acg config references unknown upstream target `{id}`"
        ))
    })
}

fn snapshot_acg_upstream_index(
    state: &AppState,
) -> Result<HashMap<String, AcgUpstreamTarget>, AppError> {
    let upstream_targets = state
        .acg_upstream_targets
        .read()
        .map_err(|_| AppError::Config("acg upstream target store poisoned".into()))?;
    Ok(upstream_targets.clone())
}

fn build_acg_config_view(
    upstream_index: &HashMap<String, AcgUpstreamTarget>,
    config: AcgConfig,
) -> Result<AcgConfigView, AppError> {
    let upstream = upstream_index.get(&config.upstream_id).ok_or_else(|| {
        AppError::Validation(format!(
            "acg config references unknown upstream target `{}`",
            config.upstream_id
        ))
    })?;

    Ok(AcgConfigView {
        id: config.id,
        name: config.name,
        slug: config.slug,
        host: config.host,
        upstream_id: upstream.id.clone(),
        upstream_name: upstream.name.clone(),
        upstream_base_url: upstream.base_url.clone(),
        certificate_ref: config.certificate_ref,
        environment: config.environment,
        path_mode: config.path_mode,
        status: config.status,
        created_at: config.created_at,
    })
}

#[cfg(test)]
mod tests {
    use super::{create_acg_config, create_acg_upstream_target, update_acg_config};
    use crate::{
        AcgEntryStatus, AcgEnvironment, AcgPathMode, AcgUpstreamZone, AppError, AppState,
        NewAcgConfig, NewAcgUpstreamTarget, UpdateAcgConfig,
    };
    use std::collections::HashMap;
    use std::future::Future;
    use std::sync::{Arc, RwLock};

    #[test]
    fn update_acg_config_updates_existing_entry_in_place() {
        run_async(async {
            let state = test_state();
            let upstream_v1 = create_test_upstream(
                &state,
                "User Center Origin",
                "user-center-origin",
                "https://api.example.com",
            )
            .await;
            let upstream_v2 = create_test_upstream(
                &state,
                "User Center Origin V2",
                "user-center-origin-v2",
                "https://api-v2.example.com",
            )
            .await;
            let created = create_acg_config(
                &state,
                NewAcgConfig {
                    name: "User Center".to_string(),
                    slug: "user-center".to_string(),
                    host: "user.example.com".to_string(),
                    upstream_id: upstream_v1.id.clone(),
                    certificate_ref: Some("cert-user-center-v1".to_string()),
                    environment: AcgEnvironment::Production,
                    path_mode: AcgPathMode::StripPrefix,
                    status: Some(AcgEntryStatus::Ready),
                },
            )
            .await
            .expect("create should succeed");

            let updated = update_acg_config(
                &state,
                &created.id,
                UpdateAcgConfig {
                    name: "User Center Gateway".to_string(),
                    host: "users.example.com".to_string(),
                    upstream_id: upstream_v2.id.clone(),
                    certificate_ref: Some("cert-user-center-v2".to_string()),
                    environment: AcgEnvironment::Production,
                    path_mode: AcgPathMode::KeepPrefix,
                },
            )
            .await
            .expect("update should succeed");

            assert_eq!(updated.id, created.id);
            assert_eq!(updated.slug, created.slug);
            assert_eq!(updated.status, AcgEntryStatus::Ready);
            assert_eq!(updated.name, "User Center Gateway");
            assert_eq!(updated.host, "users.example.com");
            assert_eq!(updated.upstream_id, upstream_v2.id);
            assert_eq!(
                updated.certificate_ref.as_deref(),
                Some("cert-user-center-v2")
            );
            assert_eq!(updated.path_mode, AcgPathMode::KeepPrefix);
        });
    }

    #[test]
    fn update_acg_config_rejects_duplicate_host_in_same_environment() {
        run_async(async {
            let state = test_state();
            let upstream_a = create_test_upstream(
                &state,
                "Gateway A Origin",
                "gateway-a-origin",
                "https://a.internal",
            )
            .await;
            let upstream_b = create_test_upstream(
                &state,
                "Gateway B Origin",
                "gateway-b-origin",
                "https://b.internal",
            )
            .await;
            create_acg_config(
                &state,
                NewAcgConfig {
                    name: "Gateway A".to_string(),
                    slug: "gateway-a".to_string(),
                    host: "a.example.com".to_string(),
                    upstream_id: upstream_a.id,
                    certificate_ref: None,
                    environment: AcgEnvironment::Staging,
                    path_mode: AcgPathMode::StripPrefix,
                    status: Some(AcgEntryStatus::Draft),
                },
            )
            .await
            .expect("first config should succeed");

            let second = create_acg_config(
                &state,
                NewAcgConfig {
                    name: "Gateway B".to_string(),
                    slug: "gateway-b".to_string(),
                    host: "b.example.com".to_string(),
                    upstream_id: upstream_b.id.clone(),
                    certificate_ref: None,
                    environment: AcgEnvironment::Staging,
                    path_mode: AcgPathMode::StripPrefix,
                    status: Some(AcgEntryStatus::Draft),
                },
            )
            .await
            .expect("second config should succeed");

            let err = update_acg_config(
                &state,
                &second.id,
                UpdateAcgConfig {
                    name: "Gateway B".to_string(),
                    host: "a.example.com".to_string(),
                    upstream_id: upstream_b.id,
                    certificate_ref: None,
                    environment: AcgEnvironment::Staging,
                    path_mode: AcgPathMode::StripPrefix,
                },
            )
            .await
            .expect_err("duplicate host update should fail");

            assert!(
                matches!(err, AppError::Validation(message) if message.contains("already exists")),
                "unexpected error: {err:?}"
            );
        });
    }

    #[test]
    fn update_ready_acg_config_requires_certificate_for_production_external_host() {
        run_async(async {
            let state = test_state();
            let upstream = create_test_upstream(
                &state,
                "Edge Origin",
                "edge-origin",
                "https://edge.internal",
            )
            .await;
            let created = create_acg_config(
                &state,
                NewAcgConfig {
                    name: "External Gateway".to_string(),
                    slug: "external-gateway".to_string(),
                    host: "edge.example.com".to_string(),
                    upstream_id: upstream.id.clone(),
                    certificate_ref: Some("cert-edge-v1".to_string()),
                    environment: AcgEnvironment::Production,
                    path_mode: AcgPathMode::StripPrefix,
                    status: Some(AcgEntryStatus::Ready),
                },
            )
            .await
            .expect("ready config should succeed");

            let err = update_acg_config(
                &state,
                &created.id,
                UpdateAcgConfig {
                    name: "External Gateway".to_string(),
                    host: "edge.example.com".to_string(),
                    upstream_id: upstream.id,
                    certificate_ref: None,
                    environment: AcgEnvironment::Production,
                    path_mode: AcgPathMode::StripPrefix,
                },
            )
            .await
            .expect_err("ready external config without cert should fail");

            assert!(
                matches!(err, AppError::Validation(message) if message.contains("certificate_ref")),
                "unexpected error: {err:?}"
            );
        });
    }

    fn test_state() -> AppState {
        AppState::new(
            None,
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
            Arc::new(RwLock::new(HashMap::new())),
        )
    }

    async fn create_test_upstream(
        state: &AppState,
        name: &str,
        slug: &str,
        base_url: &str,
    ) -> crate::AcgUpstreamTarget {
        create_acg_upstream_target(
            state,
            NewAcgUpstreamTarget {
                name: name.to_string(),
                slug: slug.to_string(),
                base_url: base_url.to_string(),
                zone: AcgUpstreamZone::Internal,
            },
        )
        .await
        .expect("upstream target should succeed")
    }

    fn run_async<T>(future: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("runtime should build")
            .block_on(future)
    }
}
