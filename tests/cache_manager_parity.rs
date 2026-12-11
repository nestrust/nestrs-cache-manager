use std::sync::Arc;
use std::time::Duration;

use cache_manager::decorators::{CacheKeyMetadata, CacheTTLMetadata};
use cache_manager::interceptors::cache_interceptor::{Metadata, handled};
use cache_manager::{
    CACHE_KEY_METADATA, CACHE_MANAGER, CACHE_MODULE_OPTIONS, CacheInterceptor, CacheManager,
    CacheManagerOptions, CacheModule, CacheModuleAsyncOptions, CacheModuleOptions,
    ExecutionContext, InterceptorResponse, ProviderKind, Request,
};
use serde_json::json;

#[test]
fn cache_module_register_exports_cache_manager_and_alias() {
    let module = CacheModule::register(
        CacheModuleOptions::new(CacheManagerOptions {
            ttl: Some(5000),
            ..Default::default()
        })
        .global(true),
    );

    assert!(module.global);
    assert_eq!(module.module, "CacheModule");
    assert_eq!(module.exports, vec![CACHE_MANAGER, "Cache"]);
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == CACHE_MODULE_OPTIONS)
    );
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == CACHE_MANAGER && p.kind == ProviderKind::Factory)
    );
    assert_eq!(module.cache_options().unwrap().ttl, Some(5000));
}

#[test]
fn cache_module_register_async_appends_extra_providers() {
    let module = CacheModule::registerAsync(CacheModuleAsyncOptions {
        useFactory: true,
        inject: vec!["ConfigService".to_string()],
        extraProviders: vec!["ExtraProvider".to_string()],
        isGlobal: Some(true),
        ..Default::default()
    });

    assert!(module.global);
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == CACHE_MODULE_OPTIONS
                && p.kind == ProviderKind::Factory
                && p.inject == vec!["ConfigService"])
    );
    assert!(
        module
            .providers
            .iter()
            .any(|p| p.provide == "ExtraProvider")
    );
}

#[tokio::test]
async fn cache_manager_get_set_del_and_ttl_follow_cache_manager_shape() {
    let manager = CacheManager::new(CacheManagerOptions {
        ttl: Some(30),
        ..Default::default()
    });

    manager.set("key", json!({"value": 1}), None).await.unwrap();
    assert_eq!(manager.get("key").await.unwrap(), Some(json!({"value": 1})));

    tokio::time::sleep(Duration::from_millis(45)).await;
    assert_eq!(manager.get("key").await.unwrap(), None);

    manager.set("key", "value", Some(1000)).await.unwrap();
    assert!(manager.del("key").await.unwrap());
    assert_eq!(manager.get("key").await.unwrap(), None);
}

#[tokio::test]
async fn cache_interceptor_tracks_get_url_sets_headers_and_caches_response() {
    let manager = CacheManager::new(CacheManagerOptions::default());
    let interceptor = CacheInterceptor::new(manager);
    let mut context = ExecutionContext::http(
        "handler",
        "Controller",
        Request {
            method: "GET".to_string(),
            url: "/cats".to_string(),
        },
    );

    let response = interceptor
        .intercept(&mut context, Arc::new(|| handled(json!({"name": "Milo"}))))
        .await
        .unwrap();
    assert_eq!(
        response,
        InterceptorResponse::Handled(json!({"name": "Milo"}))
    );
    assert_eq!(
        context.response().unwrap().headers.get("X-Cache"),
        Some(&"MISS".to_string())
    );

    let response = interceptor
        .intercept(
            &mut context,
            Arc::new(|| handled(json!({"name": "Ignored"}))),
        )
        .await
        .unwrap();
    assert_eq!(
        response,
        InterceptorResponse::Cached(json!({"name": "Milo"}))
    );
    assert_eq!(
        context.response().unwrap().headers.get("X-Cache"),
        Some(&"HIT".to_string())
    );
}

#[tokio::test]
async fn cache_interceptor_uses_custom_key_and_ttl_metadata() {
    let manager = CacheManager::new(CacheManagerOptions::default());
    let interceptor = CacheInterceptor::new(manager);
    let mut context = ExecutionContext::default();
    context.set_metadata(
        CACHE_KEY_METADATA,
        Metadata::CacheKey(CacheKeyMetadata::Key("events".to_string())),
    );
    context.set_metadata(
        cache_manager::CACHE_TTL_METADATA,
        Metadata::CacheTTL(CacheTTLMetadata::Ttl(30)),
    );

    interceptor
        .intercept(&mut context, Arc::new(|| handled("value")))
        .await
        .unwrap();
    assert_eq!(
        interceptor.cacheManager.get("events").await.unwrap(),
        Some(json!("value"))
    );

    tokio::time::sleep(Duration::from_millis(45)).await;
    assert_eq!(interceptor.cacheManager.get("events").await.unwrap(), None);
}

#[tokio::test]
async fn cache_interceptor_does_not_cache_streamable_file() {
    let manager = CacheManager::new(CacheManagerOptions::default());
    let interceptor = CacheInterceptor::new(manager);
    let mut context = ExecutionContext::http(
        "handler",
        "Controller",
        Request {
            method: "GET".to_string(),
            url: "/file".to_string(),
        },
    );

    interceptor
        .intercept(
            &mut context,
            Arc::new(|| Ok(InterceptorResponse::StreamableFile)),
        )
        .await
        .unwrap();
    assert_eq!(interceptor.cacheManager.get("/file").await.unwrap(), None);
}
