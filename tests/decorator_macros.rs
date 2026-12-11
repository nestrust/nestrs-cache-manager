use cache_manager::CacheMethodMetadata;

#[cache_manager::Cached]
impl CatsController {
    #[CacheKey("cats")]
    #[CacheTTL(60)]
    fn find_all() {}
}

struct CatsController;

#[test]
fn cached_macro_collects_cache_metadata() {
    let metadata = CatsController::cache_metadata();
    assert_eq!(metadata.len(), 2);
    assert!(matches!(metadata[0].1, CacheMethodMetadata::Key(_)));
    assert!(matches!(metadata[1].1, CacheMethodMetadata::Ttl(_)));
}
