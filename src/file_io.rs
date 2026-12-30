use crate::error::AppError;
use percent_encoding::percent_decode_str;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

/// Original line ending style preserved when saving explicitly.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    Crlf,
}

/// Loaded Markdown document from disk with normalized LF line endings in memory.
#[derive(Debug, Clone)]
pub struct LoadedFile {
    pub canonical_path: PathBuf,
    pub content: String,
    pub has_bom: bool,
    pub line_ending: LineEnding,
    pub mtime: Option<SystemTime>,
}

/// Reads a UTF-8 Markdown file (stripping optional UTF-8 BOM and remembering CRLF/LF style).
pub fn read_markdown_file(path: &Path) -> Result<LoadedFile, AppError> {
    if !path.exists() {
        return Err(AppError::FileNotFound {
            path: path.to_path_buf(),
        });
    }

    let canonical_path = fs::canonicalize(path).map_err(|e| {
        AppError::io(
            format!("파일 경로를 확인할 수 없습니다 ({})", path.display()),
            e,
        )
    })?;

    let raw_bytes = fs::read(&canonical_path).map_err(|e| {
        AppError::io(
            format!("파일을 읽을 수 없습니다 ({})", canonical_path.display()),
            e,
        )
    })?;

    let text = String::from_utf8(raw_bytes).map_err(|_| AppError::InvalidUtf8 {
        path: canonical_path.clone(),
    })?;

    let (has_bom, without_bom) = if let Some(stripped) = text.strip_prefix('\u{FEFF}') {
        (true, stripped)
    } else {
        (false, text.as_str())
    };

    let line_ending = if without_bom.contains("\r\n") {
        LineEnding::Crlf
    } else {
        LineEnding::Lf
    };

    let normalized = without_bom.replace("\r\n", "\n");
    let mtime = read_mtime(&canonical_path);

    Ok(LoadedFile {
        canonical_path,
        content: normalized,
        has_bom,
        line_ending,
        mtime,
    })
}

/// Writes Markdown content to disk strictly when explicitly requested by the user's Save action.
pub fn write_markdown_file(
    path: &Path,
    content: &str,
    has_bom: bool,
    line_ending: LineEnding,
) -> Result<Option<SystemTime>, AppError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
        && !parent.exists()
    {
        fs::create_dir_all(parent).map_err(|e| {
            AppError::io(
                format!("저장 폴더를 생성할 수 없습니다 ({})", parent.display()),
                e,
            )
        })?;
    }

    let body = match line_ending {
        LineEnding::Lf => content.replace("\r\n", "\n"),
        LineEnding::Crlf => content.replace("\r\n", "\n").replace('\n', "\r\n"),
    };

    let mut bytes = Vec::with_capacity(body.len() + if has_bom { 3 } else { 0 });
    if has_bom {
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
    }
    bytes.extend_from_slice(body.as_bytes());

    fs::write(path, bytes)
        .map_err(|e| AppError::io(format!("파일을 저장할 수 없습니다 ({})", path.display()), e))?;

    Ok(read_mtime(path))
}

/// Returns the file's last modification timestamp, if readable.
pub fn read_mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).ok()?.modified().ok()
}

/// Securely resolves a local relative image referenced from a Markdown document.
/// Strictly permits only allow-listed image file extensions and rejects NUL bytes or non-files.
pub fn resolve_tab_asset(
    base_dir: &Path,
    encoded_rel_path: &str,
) -> Result<(Vec<u8>, &'static str), AppError> {
    let decoded = percent_decode_str(encoded_rel_path)
        .decode_utf8()
        .map_err(|_| AppError::AssetForbidden {
            reason: "잘못된 UTF-8 이미지 경로".into(),
        })?;

    if decoded.is_empty() || decoded.contains('\0') {
        return Err(AppError::AssetForbidden {
            reason: "빈 경로 또는 잘못된 문자".into(),
        });
    }

    let cleaned = decoded.replace('\\', "/");
    let rel_path = Path::new(&cleaned);

    // Build safe joined path relative to base_dir. Do not permit absolute drive roots.
    if rel_path.is_absolute()
        || rel_path
            .components()
            .any(|c| matches!(c, Component::Prefix(_) | Component::RootDir))
    {
        return Err(AppError::AssetForbidden {
            reason: "절대 경로 이미지는 허용되지 않습니다".into(),
        });
    }

    let candidate = base_dir.join(rel_path);
    let canonical = fs::canonicalize(&candidate).map_err(|_| AppError::FileNotFound {
        path: candidate.clone(),
    })?;

    let meta = fs::metadata(&canonical).map_err(|e| {
        AppError::io(
            format!("이미지 메타데이터 조회 실패 ({})", canonical.display()),
            e,
        )
    })?;

    if !meta.is_file() {
        return Err(AppError::AssetForbidden {
            reason: "일반 파일이 아닙니다".into(),
        });
    }

    let mime = image_mime_for_path(&canonical).ok_or_else(|| AppError::AssetForbidden {
        reason: "허용되지 않은 파일 확장자 (이미지 파일만 허용)".into(),
    })?;

    let bytes = fs::read(&canonical).map_err(|e| {
        AppError::io(
            format!("이미지 파일 읽기 실패 ({})", canonical.display()),
            e,
        )
    })?;

    Ok((bytes, mime))
}

fn image_mime_for_path(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "svg" => Some("image/svg+xml"),
        "bmp" => Some("image/bmp"),
        "ico" => Some("image/x-icon"),
        "avif" => Some("image/avif"),
        _ => None,
    }
}

/// Checks if a dropped or CLI-supplied file path is a supported text/Markdown document.
pub fn is_supported_markdown_path(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdown" | "mkd" | "txt"
    )
}
