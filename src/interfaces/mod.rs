//! Port map for upstream `lib/interfaces/index.ts`.

pub mod cache_manager_interface;
pub mod cache_module_interface;

pub use cache_manager_interface::CacheManagerOptions;
pub use cache_module_interface::{
    CacheModuleAsyncOptions, CacheModuleOptions, CacheOptions, CacheOptionsFactory,
};
