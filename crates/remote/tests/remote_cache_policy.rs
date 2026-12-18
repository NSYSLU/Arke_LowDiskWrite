//! Remote preview writes with a simulated WebDAV server.

use std::path::Path;
use std::sync::Arc;

use arke_core::remote::RemoteUrl;
use arke_remote::{RemoteError, RemoteResult, Remotes, RemotesConfig, dav};

struct MemoryServer;
impl dav::Transport for MemoryServer {
    fn send(
        &self,
        request: dav::Request<'_>,
        out: &mut dyn std::io::Write,
        _: dav::Progress<'_>,
    ) -> RemoteResult<u16> {
        if request.method == "PROPFIND" {
            out.write_all(br#"<d:multistatus xmlns:d="DAV:"><d:response><d:href>/files/a.txt</d:href>
            <d:propstat><d:prop><d:resourcetype/><d:getcontentlength>4</d:getcontentlength>
            </d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#)?;
            return Ok(207);
        }
        assert_eq!(request.method, "GET");
        out.write_all(b"data")?;
        Ok(200)
    }
}

#[test]
fn remote_previews_respect_size_limits_without_creating_cache_files() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("remote");
    let hub = Remotes::new(RemotesConfig {
        known_hosts: None,
        cache_dir: cache.clone(),
        secrets: Arc::new(arke_remote::creds::NoSecrets),
        transport: Arc::new(MemoryServer),
        portable: Arc::new(arke_remote::mtp::NoDevices),
    });
    let file = RemoteUrl::from_path(Path::new("https://u@nas.example.com/files/a.txt")).unwrap();
    arke_core::set_cache_writes(false);
    assert!(matches!(hub.read(&file, 3), Err(RemoteError::TooLarge)));
    assert_eq!(hub.read(&file, 4).unwrap(), b"data");
    assert!(!cache.exists());
    arke_core::set_cache_writes(true);
    assert_eq!(hub.read(&file, 4).unwrap(), b"data");
    assert!(cache.exists());
}
