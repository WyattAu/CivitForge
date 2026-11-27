#![forbid(unsafe_code)]

pub mod error;
pub mod migrations;
pub mod models;
pub mod pool;
pub mod pool_config;
pub mod replica_config;
pub mod repository;
pub mod session;
pub mod session_consistency;

pub use error::{DbError, Result};
pub use models::{
    ActivityEvent, AdminDashboardConfig, ApiAnalyticV10, ApiAnalyticV11, ApiAnalyticV12,
    ApiAnalyticV13, ApiDocsV9, ApiDocsV10, ApiDocsV11, ApiDocsV12,
    AutomationRuleExecutionHistoryV21, AutomationRulePerformanceV21, BranchProtectionRule,
    CodeQualityMetricV20, CodeQualityThresholdV20, DataArchive, DataMigration, DatabaseBackup,
    DatabaseRecoveryPoint, EmailVerificationCode, FeatureFlag, FeatureFlagEvent, Issue, Org,
    PerformanceTestAlertHistoryV21, PerformanceTestAlertV21, Pipeline, PrComment, PrReviewer,
    PrStatusCheck, PrTimeline, PullRequest, RateLimitAlertV5, RateLimitAlertV6, RateLimitAlertV7,
    RateLimitTierV7, RateLimitTierV8, RateLimitTierV9, RateLimitTierV10, Release, ReleaseAsset,
    Repository, ScheduledTaskPerformanceV21, ScheduledTaskResourceUsageV21, SshKey, Team,
    TeamMember, TestSuiteBaselineV20, TestSuiteMetricV20, User, WebAuthnCredential,
    WorkflowExecutionLogV21, WorkflowTemplateV20,
};
pub use pool::DatabasePool;
pub use pool_config::PoolConfig;
pub use repository::{DbRepository, OrgUsage};
pub use session::{Session, SessionManager};
