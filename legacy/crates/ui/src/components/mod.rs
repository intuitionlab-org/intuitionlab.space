//! Shared UI component taxonomy.
//!
//! Layers:
//! - `primitives`: minimal visual units with no page semantics
//! - `feedback`: reusable system feedback components
//! - `shells`: page or workspace skeletons with slots
//! - `patterns`: stable cross-page UI patterns

mod feedback;
mod patterns;
mod primitives;
mod shells;

pub use feedback::FeedbackBanner;
pub use patterns::{
    ActionTile, ActivityItem, CapabilityCard, ConsoleEntryCard, GuidancePanel, MarketingPanel,
    MetricCard, NarrativeCard, PathStep, ServiceDirectoryCard, ServicePulseCard, WorkspaceHero,
};
pub use primitives::{FactChip, ServiceStatusChip};
pub use shells::{ConsoleShell, ServiceMarketingShell};
