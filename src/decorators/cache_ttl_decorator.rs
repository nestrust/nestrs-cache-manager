//! Port map for upstream `lib/decorators/cache-ttl.decorator.ts`.

use std::sync::Arc;

use crate::cache_constants::CACHE_TTL_METADATA;
use crate::interceptors::ExecutionContext;

pub type CacheTTLFactory = Arc<dyn Fn(&ExecutionContext) -> u64 + Send + Sync>;

#[derive(Clone)]
pub enum CacheTTLMetadata {
    Ttl(u64),
    Factory(CacheTTLFactory),
}

impl CacheTTLMetadata {
    pub fn resolve(&self, ctx: &ExecutionContext) -> u64 {
        match self {
            Self::Ttl(ttl) => *ttl,
            Self::Factory(factory) => factory(ctx),
        }
    }
}

pub fn CacheTTL(ttl: u64) -> (String, CacheTTLMetadata) {
    (CACHE_TTL_METADATA.to_string(), CacheTTLMetadata::Ttl(ttl))
}

pub fn CacheTTLFactory(factory: CacheTTLFactory) -> (String, CacheTTLMetadata) {
    (
        CACHE_TTL_METADATA.to_string(),
        CacheTTLMetadata::Factory(factory),
    )
}
