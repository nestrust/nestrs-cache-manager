//! Port map for upstream `lib/decorators/cache-key.decorator.ts`.

use std::sync::Arc;

use crate::cache_constants::CACHE_KEY_METADATA;
use crate::interceptors::ExecutionContext;

pub type CacheKeyFactory = Arc<dyn Fn(&ExecutionContext) -> Option<String> + Send + Sync>;

#[derive(Clone)]
pub enum CacheKeyMetadata {
    Key(String),
    Factory(CacheKeyFactory),
}

impl CacheKeyMetadata {
    pub fn resolve(&self, ctx: &ExecutionContext) -> Option<String> {
        match self {
            Self::Key(key) => Some(key.clone()),
            Self::Factory(factory) => factory(ctx),
        }
    }
}

pub fn CacheKey(key: impl Into<String>) -> (String, CacheKeyMetadata) {
    (
        CACHE_KEY_METADATA.to_string(),
        CacheKeyMetadata::Key(key.into()),
    )
}

pub fn CacheKeyFactory(factory: CacheKeyFactory) -> (String, CacheKeyMetadata) {
    (
        CACHE_KEY_METADATA.to_string(),
        CacheKeyMetadata::Factory(factory),
    )
}
