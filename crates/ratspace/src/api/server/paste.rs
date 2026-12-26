//! Prepare a private Wayland paste on the socket worker, never on the render loop.
use anyhow::{Result, ensure};
use serde_json::Value;
use std::{fs::OpenOptions, io::Read, os::unix::fs::OpenOptionsExt, path::Path, sync::Arc};

const MAX_IMAGE: u64 = 16 * 1024 * 1024;

pub(crate) struct Paste {
    pub mime: &'static str,
    pub bytes: Arc<[u8]>,
}

impl Paste {
    pub fn prepare(params: &Value) -> Result<Self> {
        match (params.get("text"), params.get("path")) {
            (Some(Value::String(text)), None) if !text.is_empty() => Ok(Self {
                mime: "text/plain;charset=utf-8",
                bytes: Arc::from(text.as_bytes()),
            }),
            (None, Some(Value::String(path))) => Self::file(Path::new(path)),
            _ => anyhow::bail!("provide either text or an absolute file path"),
        }
    }

    fn file(path: &Path) -> Result<Self> {
        ensure!(path.is_absolute(), "expected an absolute path");
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(
                (rustix::fs::OFlags::NONBLOCK | rustix::fs::OFlags::NOFOLLOW).bits() as i32,
            )
            .open(path)?;
        let metadata = file.metadata()?;
        ensure!(metadata.is_file(), "expected a regular file");
        let mut bytes = vec![];
        let mut reader = file.take(MAX_IMAGE + 1);
        reader.by_ref().take(32).read_to_end(&mut bytes)?;
        let mime = match image::guess_format(&bytes) {
            Ok(image::ImageFormat::Png) => "image/png",
            Ok(image::ImageFormat::Jpeg) => "image/jpeg",
            Ok(image::ImageFormat::WebP) => "image/webp",
            _ => {
                let mut uri = String::from("file://");
                for part in path.components().skip(1) {
                    uri.push('/');
                    uri.extend(percent_encoding::percent_encode(
                        part.as_os_str().as_encoded_bytes(),
                        percent_encoding::NON_ALPHANUMERIC,
                    ));
                }
                uri.push_str("\r\n");
                return Ok(Self {
                    mime: "text/uri-list",
                    bytes: uri.into_bytes().into(),
                });
            }
        };
        ensure!(metadata.len() <= MAX_IMAGE, "image exceeds 16 MiB");
        reader.read_to_end(&mut bytes)?;
        ensure!(bytes.len() as u64 <= MAX_IMAGE, "image exceeds 16 MiB");
        Ok(Self {
            mime,
            bytes: bytes.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn offers_image_bytes_or_a_file_uri_and_rejects_special_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a b");
        let image = b"\x89PNG\r\n\x1a\nexample";
        std::fs::write(&path, image).unwrap();
        let paste = Paste::prepare(&json!({"path":path})).unwrap();
        assert_eq!(paste.mime, "image/png");
        assert_eq!(&*paste.bytes, image);
        std::fs::write(&path, b"text").unwrap();
        let paste = Paste::file(&path).unwrap();
        assert_eq!(paste.mime, "text/uri-list");
        assert!(paste.bytes.ends_with(b"/a%20b\r\n"));
        assert!(Paste::file(Path::new("/dev/zero")).is_err());
        assert!(Paste::file(Path::new("relative")).is_err());
        assert!(Paste::prepare(&json!({"path":path,"text":"ambiguous"})).is_err());
    }
}
