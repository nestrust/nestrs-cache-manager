# @nestjs/cache-manager to Rust map

Source baseline: `cache-manager-upstream` package `@nestjs/cache-manager` 3.1.2.

| Upstream file | Rust file | Notes |
| --- | --- | --- |
| `lib/index.ts` | `src/lib.rs` | Public module and re-export surface. |
| `lib/cache.constants.ts` | `src/cache_constants.rs` | `CACHE_MANAGER`, metadata keys, module options token. |
| `lib/cache.module-definition.ts` | `src/cache_module_definition.rs` | `ConfigurableModuleClass`, `MODULE_OPTIONS_TOKEN`. |
| `lib/cache.module.ts` | `src/cache_module.rs` | `Cache`, `CacheModule::register`, `CacheModule::registerAsync`, providers/exports. |
| `lib/cache.providers.ts` | `src/cache_providers.rs` | `createCacheManager`, `isCacheable`, cache manager runtime, Keyv-like store trait. |
| `lib/decorators/index.ts` | `src/decorators/mod.rs` | Decorator re-exports. |
| `lib/decorators/cache-key.decorator.ts` | `src/decorators/cache_key_decorator.rs` | `CacheKeyFactory`, `CacheKey`. |
| `lib/decorators/cache-ttl.decorator.ts` | `src/decorators/cache_ttl_decorator.rs` | `CacheTTLFactory`, `CacheTTL`. |
| `lib/interceptors/index.ts` | `src/interceptors/mod.rs` | Interceptor re-export. |
| `lib/interceptors/cache.interceptor.ts` | `src/interceptors/cache_interceptor.rs` | `CacheInterceptor::intercept`, `trackBy`, `isRequestCacheable`, `setHeadersWhenHttp`. |
| `lib/interfaces/index.ts` | `src/interfaces/mod.rs` | Interface re-exports. |
| `lib/interfaces/cache-manager.interface.ts` | `src/interfaces/cache_manager_interface.rs` | `CacheManagerOptions`. |
| `lib/interfaces/cache-module.interface.ts` | `src/interfaces/cache_module_interface.rs` | `CacheOptions`, module options, async options, factory trait. |

## Behavior covered

- Static and async module registration.
- `isGlobal` and `extraProviders` propagation.
- Cache manager `get`, `set`, `del`, `reset`, default TTL, per-call TTL.
- Interceptor route-key tracking, custom key metadata, TTL metadata, `X-Cache` hit/miss headers.
- Streamable-file responses are not cached.
- Store lifecycle hook shape via `onModuleDestroy`.
