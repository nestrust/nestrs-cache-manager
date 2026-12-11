//! Port map for upstream `lib/interceptors/index.ts`.

pub mod cache_interceptor;

pub use cache_interceptor::{
    CacheInterceptor, CallHandler, ExecutionContext, HttpAdapter, InterceptorResponse, Request,
    Response,
};
