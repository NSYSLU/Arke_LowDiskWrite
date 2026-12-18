//! Isolate the process-wide cache setting from parallel unit tests.

use arke_core::set_cache_writes;
use arke_core::thumb_cache::{ThumbCache, ThumbKey};

#[test]
fn disabling_disk_cache_before_and_after_open_keeps_records_in_memory() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("thumbs");
    let cache = ThumbCache::new(4096, Some((dir.clone(), 1 << 20)));
    let key = |size| ThumbKey {
        path: "photo".into(),
        modified: None,
        size,
        px: 0,
    };
    set_cache_writes(false);
    assert_eq!(cache.disk_bytes(), 0);
    cache.load_record(&key(1), || Some(vec![1])).unwrap();
    assert_eq!(&*cache.load_record(&key(1), || None).unwrap(), &[1]);
    assert!(!dir.exists());

    set_cache_writes(true);
    cache.load_record(&key(2), || Some(vec![2])).unwrap();
    let before = cache.disk_bytes();
    assert!(before > 0);
    set_cache_writes(false);
    cache.load_record(&key(3), || Some(vec![3])).unwrap();
    assert_eq!(cache.disk_bytes(), before);
    cache.release_memory();
    assert!(cache.load_record(&key(3), || None).is_none());
    set_cache_writes(true);
    assert_eq!(&*cache.load_record(&key(2), || None).unwrap(), &[2]);
}
