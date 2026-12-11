//! Port map for upstream `lib/decorators/index.ts`.

pub mod cache_key_decorator;
pub mod cache_ttl_decorator;

pub use cache_key_decorator::{CacheKey, CacheKeyFactory, CacheKeyMetadata};
pub use cache_ttl_decorator::{CacheTTL, CacheTTLFactory, CacheTTLMetadata};

#[derive(Clone)]
pub enum CacheMethodMetadata {
    Key(CacheKeyMetadata),
    Ttl(CacheTTLMetadata),
}

impl CacheMethodMetadata {
    pub fn key(key: impl Into<String>) -> Self {
        Self::Key(CacheKeyMetadata::Key(key.into()))
    }

    pub fn ttl(ttl: u64) -> Self {
        Self::Ttl(CacheTTLMetadata::Ttl(ttl))
    }
}
