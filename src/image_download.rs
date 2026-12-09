use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;
use tokio::io::AsyncWriteExt;

use crate::gyazo_api::{GyazoImageDetail, fetch_image_bytes, get_image};

/// `gyazo_download_image` に渡される保存先の指定。
#[derive(Debug, Clone)]
pub(crate) struct GyazoDownloadImageRequest {
    pub(crate) image_ref: String,
    /// 保存先ディレクトリ。存在する絶対パスのみ受け付ける。
    pub(crate) directory: String,
    /// 保存時のファイル名。省略時は `{image_id}.{拡張子}`。
    pub(crate) file_name: Option<String>,
    /// 既存ファイルを上書きするか。既定では上書きしない。
    pub(crate) overwrite: bool,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct GyazoDownloadImageResult {
    pub(crate) saved_path: String,
    pub(crate) mime_type: String,
    pub(crate) size_bytes: u64,
    pub(crate) image: GyazoImageDetail,
}

pub(crate) async fn download_image_to_file(
    access_token: &str,
    request: GyazoDownloadImageRequest,
) -> Result<GyazoDownloadImageResult> {
    let directory = validate_download_directory(&request.directory).await?;
    if let Some(file_name) = request.file_name.as_deref() {
        validate_download_file_name(file_name)?;
    }

    let image = get_image(access_token, &request.image_ref).await?;
    let image_url = image.url.clone().ok_or_else(|| {
        anyhow!("この画像の URL を取得できませんでした (画像本体を保存できません)")
    })?;
    let (bytes, mime_type) = fetch_image_bytes(&image_url).await?;

    let file_name = match request.file_name {
        Some(file_name) => file_name,
        None => default_download_file_name(&image.image_id, &mime_type, &image_url),
    };
    let saved_path = directory.join(&file_name);
    write_image_file(&saved_path, &bytes, request.overwrite).await?;

    Ok(GyazoDownloadImageResult {
        saved_path: saved_path.display().to_string(),
        mime_type: normalize_mime_type(&mime_type),
        size_bytes: bytes.len() as u64,
        image,
    })
}

/// 保存先ディレクトリが、存在する絶対パスであることを検証する。
async fn validate_download_directory(directory: &str) -> Result<PathBuf> {
    let path = Path::new(directory);
    if !path.is_absolute() {
        bail!("directory は絶対パスで指定してください: {directory}");
    }
    let metadata = tokio::fs::metadata(path)
        .await
        .with_context(|| format!("保存先ディレクトリ {directory} を確認できませんでした"))?;
    if !metadata.is_dir() {
        bail!("directory にはディレクトリを指定してください: {directory}");
    }
    Ok(path.to_path_buf())
}

/// ファイル名にパス区切りや `..` が含まれていないことを検証する。
/// 保存先を directory の直下に限定するための検査。
fn validate_download_file_name(file_name: &str) -> Result<()> {
    if file_name.trim().is_empty() {
        bail!("file_name を空にはできません");
    }
    if file_name == "." || file_name == ".." {
        bail!("file_name に . または .. は指定できません: {file_name}");
    }
    if file_name.contains(['/', '\\', ':']) || file_name.chars().any(char::is_control) {
        bail!(
            "file_name にパス区切り文字 (/ \\ :) や制御文字は含められません。ディレクトリは directory で指定してください: {file_name}"
        );
    }
    Ok(())
}

/// `Content-Type` の `; charset=...` 等のパラメータを取り除き、小文字に揃える。
fn normalize_mime_type(mime_type: &str) -> String {
    mime_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

fn extension_for_mime_type(mime_type: &str) -> Option<&'static str> {
    match normalize_mime_type(mime_type).as_str() {
        "image/png" => Some("png"),
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

/// 画像 URL の末尾の拡張子 (英数字のみ) を取り出す。
fn extension_from_url(image_url: &str) -> Option<String> {
    let path = image_url.split(['?', '#']).next()?;
    let file_name = path.rsplit('/').next()?;
    let (_, extension) = file_name.rsplit_once('.')?;
    (!extension.is_empty() && extension.chars().all(|ch| ch.is_ascii_alphanumeric()))
        .then(|| extension.to_ascii_lowercase())
}

/// MIME type、URL の拡張子の順に拡張子を決め、どちらも不明なら `bin` とする。
fn default_download_file_name(image_id: &str, mime_type: &str, image_url: &str) -> String {
    let extension = extension_for_mime_type(mime_type)
        .map(ToOwned::to_owned)
        .or_else(|| extension_from_url(image_url))
        .unwrap_or_else(|| "bin".to_string());
    format!("{image_id}.{extension}")
}

async fn write_image_file(path: &Path, bytes: &[u8], overwrite: bool) -> Result<()> {
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true);
    if overwrite {
        options.create(true).truncate(true);
    } else {
        // 存在確認と書き込みの間に競合が起きないよう、作成と同時に存在を検査する。
        options.create_new(true);
    }

    let mut file = options.open(path).await.map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            anyhow!(
                "保存先 {} は既に存在します。上書きする場合は overwrite に true を指定してください",
                path.display()
            )
        } else {
            anyhow!("保存先 {} を開けませんでした: {error}", path.display())
        }
    })?;
    file.write_all(bytes)
        .await
        .with_context(|| format!("{} への書き込みに失敗しました", path.display()))?;
    file.flush()
        .await
        .with_context(|| format!("{} への書き込みに失敗しました", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        default_download_file_name, extension_for_mime_type, extension_from_url,
        normalize_mime_type, validate_download_directory, validate_download_file_name,
        write_image_file,
    };

    fn unique_temp_dir(name: &str) -> std::path::PathBuf {
        let unique = uuid::Uuid::new_v4();
        let dir = std::env::temp_dir().join(format!("gyazo-mcp-download-test-{name}-{unique}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn validate_download_file_name_accepts_plain_name() {
        assert!(validate_download_file_name("screenshot.png").is_ok());
        assert!(validate_download_file_name("日本語 name.jpg").is_ok());
    }

    #[test]
    fn validate_download_file_name_rejects_path_traversal_and_separators() {
        for name in [
            "",
            "  ",
            ".",
            "..",
            "../evil.png",
            "a/b.png",
            "a\\b.png",
            "/etc/passwd",
            "C:evil.png",
            "a\0b.png",
            "a\nb.png",
        ] {
            assert!(
                validate_download_file_name(name).is_err(),
                "{name:?} が拒否されていません"
            );
        }
    }

    #[test]
    fn extension_for_mime_type_ignores_parameters_and_case() {
        assert_eq!(extension_for_mime_type("image/png"), Some("png"));
        assert_eq!(
            extension_for_mime_type("IMAGE/JPEG; charset=binary"),
            Some("jpg")
        );
        assert_eq!(extension_for_mime_type("image/gif"), Some("gif"));
        assert_eq!(extension_for_mime_type("image/webp"), Some("webp"));
        assert_eq!(extension_for_mime_type("application/octet-stream"), None);
    }

    #[test]
    fn normalize_mime_type_strips_parameters() {
        assert_eq!(normalize_mime_type("Image/PNG; charset=x"), "image/png");
    }

    #[test]
    fn extension_from_url_reads_alphanumeric_extension_only() {
        assert_eq!(
            extension_from_url("https://i.gyazo.com/abc.PNG?x=1"),
            Some("png".to_string())
        );
        assert_eq!(extension_from_url("https://i.gyazo.com/abc"), None);
        assert_eq!(extension_from_url("https://i.gyazo.com/abc.p/ng"), None);
        assert_eq!(extension_from_url("https://i.gyazo.com/abc.a-b"), None);
    }

    #[test]
    fn default_download_file_name_prefers_mime_then_url_then_bin() {
        assert_eq!(
            default_download_file_name("abc", "image/png", "https://i.gyazo.com/abc.jpg"),
            "abc.png"
        );
        assert_eq!(
            default_download_file_name(
                "abc",
                "application/octet-stream",
                "https://i.gyazo.com/abc.jpg"
            ),
            "abc.jpg"
        );
        assert_eq!(
            default_download_file_name(
                "abc",
                "application/octet-stream",
                "https://i.gyazo.com/abc"
            ),
            "abc.bin"
        );
    }

    #[tokio::test]
    async fn validate_download_directory_rejects_relative_missing_and_file_paths() {
        assert!(validate_download_directory("relative/dir").await.is_err());

        let dir = unique_temp_dir("validate");
        assert!(
            validate_download_directory(dir.join("missing").to_str().unwrap())
                .await
                .is_err()
        );

        let file = dir.join("file.txt");
        std::fs::write(&file, b"x").unwrap();
        assert!(
            validate_download_directory(file.to_str().unwrap())
                .await
                .is_err()
        );

        assert_eq!(
            validate_download_directory(dir.to_str().unwrap())
                .await
                .unwrap(),
            dir
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn write_image_file_saves_new_file() {
        let dir = unique_temp_dir("save");
        let path = dir.join("a.png");

        write_image_file(&path, b"png-bytes", false).await.unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"png-bytes");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn write_image_file_refuses_to_overwrite_existing_file_by_default() {
        let dir = unique_temp_dir("no-overwrite");
        let path = dir.join("a.png");
        std::fs::write(&path, b"original").unwrap();

        let error = write_image_file(&path, b"new", false).await.unwrap_err();

        assert!(error.to_string().contains("overwrite"), "{error}");
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn write_image_file_overwrites_and_truncates_when_allowed() {
        let dir = unique_temp_dir("overwrite");
        let path = dir.join("a.png");
        std::fs::write(&path, b"original-long-content").unwrap();

        write_image_file(&path, b"new", true).await.unwrap();

        assert_eq!(std::fs::read(&path).unwrap(), b"new");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
