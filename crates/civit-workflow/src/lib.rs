#![forbid(unsafe_code)]

pub mod automation_rules;
pub mod cache_hit_analysis;
pub mod environment_deployment;
pub mod pipeline_action_reviews;
pub mod scheduled_tasks;
pub mod scheduler;
pub mod workflow_engine;

pub use automation_rules::AutomationRuleService;
pub use cache_hit_analysis::CacheHitAnalysisService;
pub use environment_deployment::EnvironmentDeploymentService;
pub use pipeline_action_reviews::PipelineActionReviewsService;
pub use scheduled_tasks::ScheduledTaskService;
pub use scheduler::start_scheduler;
pub use workflow_engine::WorkflowService;

#[cfg(test)]
mod automation_rules_tests;
#[cfg(test)]
mod workflow_engine_tests;
