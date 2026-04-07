//! Shared service contract for the IntuitionLab workspace.
//!
//! This crate defines DTOs, input models, error envelopes, and route semantics
//! shared by external delivery surfaces and transport carriers. It does not own
//! any HTTP framework integration.

mod contracts;
mod error;
pub mod parsing;
pub mod routes;

pub use contracts::{
    AcgConfigCollectionDto, AcgConfigDto, AcgConfigListQueryDto, AcgUpstreamCollectionDto,
    AcgUpstreamListQueryDto, AcgUpstreamTargetDto, CollectionPageDto, CollectionQueryDto,
    CollectionResponseDto, CollectionSummaryDto, ConceptGraphDto, ConceptGraphEdgeDto,
    ConceptGraphNodeDto, CreateAcgConfigRequestDto,
    CreateAcgUpstreamTargetRequestDto, CreateDdpEventRequestDto, CreateDdpIncidentRequestDto,
    CreateDdpResourceRequestDto, DdpEventCollectionDto, DdpEventDto, DdpEventListQueryDto,
    DdpIncidentCollectionDto, DdpIncidentDto, DdpIncidentListQueryDto, DdpResourceCollectionDto,
    DdpResourceDto, DdpResourceListQueryDto, HealthStatusDto, InsightCollectionDto,
    InsightDetailDto, InsightPreviewDto, InsightsListQueryDto, PlatformSummaryDto,
    TransitionAcgConfigStatusRequestDto, UpdateAcgConfigRequestDto,
    UpdateAcgUpstreamTargetRequestDto,
};
pub use error::{ApiError, ApiErrorDetail, ApiErrorEnvelope, ApiResult};
