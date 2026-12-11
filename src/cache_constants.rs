//! Port map for upstream `lib/cache.constants.ts`.

use crate::cache_module_definition::MODULE_OPTIONS_TOKEN;

pub const CACHE_MANAGER: &str = "CACHE_MANAGER";
pub const CACHE_KEY_METADATA: &str = "cache_module:cache_key";
pub const CACHE_TTL_METADATA: &str = "cache_module:cache_ttl";
pub const CACHE_MODULE_OPTIONS: &str = MODULE_OPTIONS_TOKEN;
