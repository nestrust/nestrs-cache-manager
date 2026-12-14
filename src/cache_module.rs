//! Port map for upstream `lib/cache.module.ts`.

use serde::{Deserialize, Serialize};

use crate::cache_constants::CACHE_MANAGER;
use crate::cache_providers::createCacheManager;
use crate::interfaces::{CacheModuleAsyncOptions, CacheModuleOptions, CacheOptions};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    Class,
    Value,
    Factory,
    Existing,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
    pub use_value: Option<serde_json::Value>,
    pub inject: Vec<String>,
    pub use_existing: Option<String>,
}

impl Provider {
    pub fn class(provide: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Class,
            use_value: None,
            inject: Vec::new(),
            use_existing: None,
        }
    }

    pub fn value<T: Serialize>(provide: impl Into<String>, value: T) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Value,
            use_value: serde_json::to_value(value).ok(),
            inject: Vec::new(),
            use_existing: None,
        }
    }

    pub fn factory(provide: impl Into<String>, inject: Vec<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Factory,
            use_value: None,
            inject,
            use_existing: None,
        }
    }

    pub fn existing(provide: impl Into<String>, use_existing: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            kind: ProviderKind::Existing,
            use_value: None,
            inject: Vec::new(),
            use_existing: Some(use_existing.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DynamicModule {
    pub global: bool,
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

impl DynamicModule {
    pub fn cache_options(&self) -> Option<CacheOptions> {
        self.providers
            .iter()
            .find(|provider| provider.provide == crate::cache_constants::CACHE_MODULE_OPTIONS)
            .and_then(|provider| provider.use_value.as_ref())
            .and_then(|value| serde_json::from_value(value.clone()).ok())
    }
}

pub struct Cache;

#[derive(Default)]
pub struct CacheModule;

use crate::{
    Keyv, KeyvStoreAdapter, cache_providers::MemoryStore,
    interfaces::cache_manager_interface::StoreConfig,
};
use nest_core::{
    hooks::NativeLifecycle,
    injector::{
        instance_wrapper::{
            DependencySpec, InjectionToken, Instance, NativeConstructor, Provider as CoreProvider,
        },
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{
        AsyncModuleOptions, IntoModuleDefinition, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct CacheRuntimeOptions {
    pub options: CacheOptions,
    pub adapters: BTreeMap<String, Arc<dyn KeyvStoreAdapter>>,
    pub is_global: bool,
}

impl From<CacheOptions> for CacheRuntimeOptions {
    fn from(options: CacheOptions) -> Self {
        Self {
            options,
            ..Default::default()
        }
    }
}

impl CacheRuntimeOptions {
    fn build(&self) -> Result<crate::CacheManager, String> {
        let stores = self.options.stores.as_deref().unwrap_or_default();
        let mut backends: Vec<Arc<dyn KeyvStoreAdapter>> = Vec::with_capacity(stores.len());
        for store in stores {
            let backend: Arc<dyn KeyvStoreAdapter> = match store {
                StoreConfig::Moka | StoreConfig::Cacheable => Arc::new(MemoryStore::default()),
                StoreConfig::KeyvStoreAdapter(name) => self
                    .adapters
                    .get(name)
                    .cloned()
                    .ok_or_else(|| format!("Cache store adapter '{name}' is not registered"))?,
            };
            backends.push(Arc::new(Keyv::new(
                backend,
                self.options.ttl_duration(),
                self.options.namespace.clone(),
            )));
        }
        Ok(crate::CacheManager::with_stores(
            self.options.clone(),
            backends,
        ))
    }
}

impl IntoModuleDefinition for DynamicModule {
    fn into_module_definition(self) -> Result<ModuleDefinition, String> {
        let options = self.cache_options().ok_or(
            "CacheModule.registerAsync requires a typed AsyncModuleOptions factory for Core imports",
        )?;
        let mut module = CacheModule::native_metadata(self.global);
        module.providers.push(NativeProvider::value(
            InjectionToken::of::<CacheRuntimeOptions>(),
            "CacheRuntimeOptions",
            Arc::new(CacheRuntimeOptions::from(options)),
        ));
        Ok(ModuleDefinition::dynamic_module(module))
    }
}

pub trait CacheRegistrationOptions {
    type Output;
    fn register(self) -> Self::Output;
}

impl CacheRegistrationOptions for CacheModuleAsyncOptions {
    type Output = DynamicModule;
    fn register(self) -> Self::Output {
        CacheModule::legacy_register_async(self)
    }
}

impl CacheRegistrationOptions for AsyncModuleOptions<CacheOptions> {
    type Output = ModuleDefinition;
    fn register(self) -> Self::Output {
        CacheModule::native_metadata(false).registerAsync(
            InjectionToken::of::<CacheRuntimeOptions>(),
            self.map(CacheRuntimeOptions::from),
        )
    }
}

impl CacheRegistrationOptions for AsyncModuleOptions<CacheRuntimeOptions> {
    type Output = ModuleDefinition;
    fn register(self) -> Self::Output {
        CacheModule::native_metadata(false)
            .registerAsync(InjectionToken::of::<CacheRuntimeOptions>(), self)
    }
}

pub trait CacheStaticOptions {
    type Output;
    fn register(self) -> Self::Output;
}

impl CacheStaticOptions for CacheModuleOptions {
    type Output = DynamicModule;
    fn register(self) -> Self::Output {
        CacheModule::legacy_register(self)
    }
}

impl CacheStaticOptions for CacheRuntimeOptions {
    type Output = ModuleDefinition;
    fn register(self) -> Self::Output {
        let mut module = CacheModule::native_metadata(self.is_global);
        module.providers.push(NativeProvider::value(
            InjectionToken::of::<CacheRuntimeOptions>(),
            "CacheRuntimeOptions",
            Arc::new(self),
        ));
        ModuleDefinition::dynamic_module(module)
    }
}

impl CacheModule {
    fn native_metadata(global: bool) -> ModuleMetadata {
        use crate::CacheManager;
        let mut module = ModuleMetadata::new::<Self>("CacheModule");
        module.global = global;
        let options = InjectionToken::of::<CacheRuntimeOptions>();
        let typed = InjectionToken::of::<CacheManager>();
        let named = InjectionToken::named(CACHE_MANAGER);
        let cache = InjectionToken::named("Cache");
        let provider = NativeProvider::new(ProviderRegistration::custom(
            typed.clone(),
            "CacheManager",
            CoreProvider::Factory {
                inject: vec![options.clone()],
            },
        ))
        .with_constructor(NativeConstructor::sync(
            vec![DependencySpec::required(options.clone())],
            |args| {
                let options = args
                    .into_iter()
                    .next()
                    .flatten()
                    .ok_or("missing cache options")?
                    .downcast::<CacheRuntimeOptions>()
                    .map_err(|_| "invalid cache options")?;
                Ok(Arc::new(options.build()?) as Instance)
            },
        ))
        .with_lifecycle(NativeLifecycle {
            onModuleDestroy: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let manager = instance
                        .downcast::<CacheManager>()
                        .map_err(|_| "invalid cache manager")?;
                    manager
                        .onModuleDestroy()
                        .await
                        .map_err(|error| error.to_string())
                })
            })),
            ..Default::default()
        });
        let legacy_options = NativeProvider::new(ProviderRegistration::custom(
            InjectionToken::named(crate::CACHE_MODULE_OPTIONS),
            "CacheOptions",
            CoreProvider::Factory { inject: vec![options.clone()] },
        )).with_constructor(NativeConstructor::sync(vec![DependencySpec::required(options)], |args| {
            let options = args.into_iter().next().flatten().ok_or("missing cache options")?
                .downcast::<CacheRuntimeOptions>().map_err(|_| "invalid cache options")?;
            Ok(Arc::new(options.options.clone()) as Instance)
        }));
        module.providers = vec![provider, legacy_options];
        for token in [&named, &cache] {
            module
                .providers
                .push(NativeProvider::new(ProviderRegistration::custom(
                    token.clone(),
                    "CacheManager alias",
                    CoreProvider::Existing(typed.clone()),
                )));
        }
        module.exports = vec![typed, named, cache];
        module
    }

    pub fn registerGlobalAsync(options: AsyncModuleOptions<CacheOptions>) -> ModuleDefinition {
        Self::native_metadata(true).registerAsync(
            InjectionToken::of::<CacheRuntimeOptions>(),
            options.map(CacheRuntimeOptions::from),
        )
    }

    pub fn register<O: CacheStaticOptions>(options: O) -> O::Output {
        options.register()
    }

    fn legacy_register(options: CacheModuleOptions) -> DynamicModule {
        DynamicModule {
            global: options.isGlobal.unwrap_or(false),
            module: "CacheModule".to_string(),
            imports: Vec::new(),
            providers: vec![
                Provider::value(
                    crate::cache_constants::CACHE_MODULE_OPTIONS,
                    &options.cache_options,
                ),
                createCacheManager(),
                Provider::existing("Cache", CACHE_MANAGER),
            ],
            exports: vec![CACHE_MANAGER.to_string(), "Cache".to_string()],
        }
    }

    pub fn registerAsync<O: CacheRegistrationOptions>(options: O) -> O::Output {
        options.register()
    }

    fn legacy_register_async(options: CacheModuleAsyncOptions) -> DynamicModule {
        let mut providers = Self::createAsyncProviders(options.clone());
        providers.push(createCacheManager());
        providers.push(Provider::existing("Cache", CACHE_MANAGER));
        providers.extend(options.extraProviders.iter().map(Provider::class));

        DynamicModule {
            global: options.isGlobal.unwrap_or(false),
            module: "CacheModule".to_string(),
            imports: options.imports,
            providers,
            exports: vec![CACHE_MANAGER.to_string(), "Cache".to_string()],
        }
    }

    pub fn register_async(options: CacheModuleAsyncOptions) -> DynamicModule {
        Self::registerAsync(options)
    }

    fn createAsyncProviders(options: CacheModuleAsyncOptions) -> Vec<Provider> {
        if options.useExisting.is_some() || options.useFactory {
            return vec![Self::createAsyncOptionsProvider(options)];
        }

        let use_class = options.useClass.clone().unwrap_or_default();
        vec![
            Self::createAsyncOptionsProvider(options),
            Provider::class(use_class),
        ]
    }

    fn createAsyncOptionsProvider(options: CacheModuleAsyncOptions) -> Provider {
        if options.useFactory {
            return Provider::factory(crate::cache_constants::CACHE_MODULE_OPTIONS, options.inject);
        }

        Provider::factory(
            crate::cache_constants::CACHE_MODULE_OPTIONS,
            vec![
                options
                    .useExisting
                    .unwrap_or_else(|| options.useClass.unwrap_or_default()),
            ],
        )
    }
}
