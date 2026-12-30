use crate::error::AppError;
use percent_encoding::percent_decode_str;
use std::cmp::Ordering;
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

fn is_md_family_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "md" | "markdown" | "mdown" | "mkd"
    )
}

/// Natural ascending filename comparator that orders numeric runs by value
/// (`1_시작.md < 2_대기.md < ... < 9_단원정리.md < 10_마무리.md < ... < 99 < 100`)
/// without overflowing fixed-width integers.
pub fn natural_filename_cmp(a: &str, b: &str) -> Ordering {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut i = 0usize;
    let mut j = 0usize;
    let mut tie_break = Ordering::Equal;

    while i < ab.len() && j < bb.len() {
        let a_digit = ab[i].is_ascii_digit();
        let b_digit = bb[j].is_ascii_digit();

        if a_digit && b_digit {
            let a_start = i;
            let b_start = j;
            while i < ab.len() && ab[i].is_ascii_digit() {
                i += 1;
            }
            while j < bb.len() && bb[j].is_ascii_digit() {
                j += 1;
            }
            let a_raw = &ab[a_start..i];
            let b_raw = &bb[b_start..j];

            let a_nz = a_raw.iter().position(|&c| c != b'0').unwrap_or(a_raw.len());
            let b_nz = b_raw.iter().position(|&c| c != b'0').unwrap_or(b_raw.len());
            let a_sig = &a_raw[a_nz..];
            let b_sig = &b_raw[b_nz..];

            match a_sig.len().cmp(&b_sig.len()).then_with(|| a_sig.cmp(b_sig)) {
                Ordering::Equal => {
                    if tie_break == Ordering::Equal {
                        tie_break = a_raw.len().cmp(&b_raw.len());
                    }
                }
                non_eq => return non_eq,
            }
        } else if !a_digit && !b_digit {
            let a_start = i;
            let b_start = j;
            while i < ab.len() && !ab[i].is_ascii_digit() {
                i += 1;
            }
            while j < bb.len() && !bb[j].is_ascii_digit() {
                j += 1;
            }
            let a_txt = &a[a_start..i];
            let b_txt = &b[b_start..j];
            let a_low = a_txt.to_lowercase();
            let b_low = b_txt.to_lowercase();
            match a_low.cmp(&b_low) {
                Ordering::Equal => {
                    if tie_break == Ordering::Equal {
                        tie_break = a_txt.cmp(b_txt);
                    }
                }
                non_eq => return non_eq,
            }
        } else {
            return if a_digit {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
    }

    ab.len()
        .cmp(&bb.len())
        .then(tie_break)
        .then_with(|| a.cmp(b))
}

/// Information about sibling Markdown files in the same folder as the active file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderNavInfo {
    pub has_prev: bool,
    pub has_next: bool,
    pub prev_path: Option<PathBuf>,
    pub next_path: Option<PathBuf>,
    pub prev_name: Option<String>,
    pub next_name: Option<String>,
    pub position: usize,
    pub total: usize,
}

/// Scans `current_path`'s parent directory for sibling Markdown documents sorted naturally.
pub fn inspect_folder_siblings(current_path: &Path) -> FolderNavInfo {
    let canonical_curr =
        fs::canonicalize(current_path).unwrap_or_else(|_| current_path.to_path_buf());
    let Some(parent) = canonical_curr.parent() else {
        return FolderNavInfo::default();
    };
    let include_txt = canonical_curr
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("txt"));

    let Ok(read_dir) = fs::read_dir(parent) else {
        return FolderNavInfo::default();
    };

    let mut siblings: Vec<(String, PathBuf)> = Vec::new();
    for entry in read_dir.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Some(ext) = p.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let accepted = is_md_family_ext(ext) || (include_txt && ext.eq_ignore_ascii_case("txt"));
        if !accepted {
            continue;
        }
        let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        siblings.push((name.to_string(), p));
    }

    siblings.sort_by(|(na, _), (nb, _)| natural_filename_cmp(na, nb));
    let total = siblings.len();
    if total == 0 {
        return FolderNavInfo::default();
    }

    let curr_name = canonical_curr
        .file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_lowercase());

    let idx = siblings.iter().position(|(name, p)| {
        fs::canonicalize(p).ok().as_deref() == Some(canonical_curr.as_path())
            || curr_name
                .as_deref()
                .is_some_and(|cn| name.to_lowercase() == cn)
    });

    let Some(pos) = idx else {
        return FolderNavInfo::default();
    };

    let prev = if pos > 0 {
        Some(&siblings[pos - 1])
    } else {
        None
    };
    let next = if pos + 1 < total {
        Some(&siblings[pos + 1])
    } else {
        None
    };

    FolderNavInfo {
        has_prev: prev.is_some(),
        has_next: next.is_some(),
        prev_path: prev.map(|(_, p)| p.clone()),
        next_path: next.map(|(_, p)| p.clone()),
        prev_name: prev.map(|(n, _)| n.clone()),
        next_name: next.map(|(n, _)| n.clone()),
        position: pos + 1,
        total,
    }
}

/// Checks whether a string looks like a Windows absolute path (`C:/...` or `C:\...`).
pub fn is_windows_abs_path(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'/' || b[2] == b'\\')
}

/// Strips `file:///` prefix into a local filesystem path when applicable.
pub fn strip_file_url(s: &str) -> Option<&str> {
    let lower = s.to_ascii_lowercase();
    let rest = if lower.starts_with("file:///") {
        &s[8..]
    } else if lower.starts_with("file://localhost/") {
        &s[17..]
    } else {
        return None;
    };
    if is_windows_abs_path(rest) {
        Some(rest)
    } else if rest.len() >= 4 && rest.starts_with('/') && is_windows_abs_path(&rest[1..]) {
        Some(&rest[1..])
    } else {
        Some(rest)
    }
}

/// Resolves a local Markdown hyperlink (relative, Windows absolute, `file:///`, or `/open-local/...`).
/// Strictly restricts targets to supported Markdown files and returns `(canonical_path, optional_fragment)`.
pub fn resolve_local_markdown_link(
    active_file: Option<&Path>,
    raw_href: &str,
) -> Result<(PathBuf, Option<String>), AppError> {
    let trimmed = raw_href.trim();
    if trimmed.is_empty() || trimmed.contains('\0') {
        return Err(AppError::AssetForbidden {
            reason: "빈 링크 또는 잘못된 문자입니다".into(),
        });
    }

    let stripped = if let Some(rest) = trimmed.strip_prefix("/open-local/") {
        percent_decode_str(rest)
            .decode_utf8()
            .map_err(|_| AppError::AssetForbidden {
                reason: "잘못된 UTF-8 파일 경로입니다".into(),
            })?
            .into_owned()
    } else {
        trimmed.to_string()
    };

    let (before_hash, fragment) = match stripped.split_once('#') {
        Some((p, frag)) => (
            p,
            if frag.is_empty() {
                None
            } else {
                Some(frag.to_string())
            },
        ),
        None => (stripped.as_str(), None),
    };
    let path_part = before_hash.split('?').next().unwrap_or(before_hash);
    let decoded_raw =
        percent_decode_str(path_part)
            .decode_utf8()
            .map_err(|_| AppError::AssetForbidden {
                reason: "잘못된 UTF-8 파일 경로입니다".into(),
            })?;
    let unurl = strip_file_url(&decoded_raw).unwrap_or(&decoded_raw);
    let normalized = unurl.replace('\\', "/");

    if normalized.is_empty() || normalized.contains('\0') {
        return Err(AppError::AssetForbidden {
            reason: "유효하지 않은 로컬 파일 경로입니다".into(),
        });
    }

    let raw_path = Path::new(&normalized);
    let candidate = if is_windows_abs_path(&normalized) || raw_path.is_absolute() {
        raw_path.to_path_buf()
    } else {
        let Some(base_dir) = active_file.and_then(Path::parent) else {
            return Err(AppError::AssetForbidden {
                reason: "저장되지 않은 문서에서는 상대 경로 링크를 열 수 없습니다".into(),
            });
        };
        base_dir.join(raw_path)
    };

    if !is_supported_markdown_path(&candidate) {
        return Err(AppError::AssetForbidden {
            reason: "Markdown(.md) 파일 링크만 새 탭으로 열 수 있습니다".into(),
        });
    }

    let canonical = fs::canonicalize(&candidate).map_err(|_| AppError::FileNotFound {
        path: candidate.clone(),
    })?;
    let meta = fs::metadata(&canonical).map_err(|e| {
        AppError::io(
            format!("링크 파일 메타데이터 조회 실패 ({})", canonical.display()),
            e,
        )
    })?;
    if !meta.is_file() {
        return Err(AppError::AssetForbidden {
            reason: "일반 파일이 아닙니다".into(),
        });
    }

    Ok((canonical, fragment))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn natural_sort_orders_numeric_prefixes_correctly() {
        let mut names = vec![
            "10_마무리.md",
            "2_대기.md",
            "1_시작.md",
            "9_단원정리.md",
            "100_부록.md",
            "11_심화.md",
            "99_복습.md",
        ];
        names.sort_by(|a, b| natural_filename_cmp(a, b));
        assert_eq!(
            names,
            vec![
                "1_시작.md",
                "2_대기.md",
                "9_단원정리.md",
                "10_마무리.md",
                "11_심화.md",
                "99_복습.md",
                "100_부록.md",
            ]
        );

        assert_eq!(
            natural_filename_cmp(
                "doc99999999999999999999999.md",
                "doc100000000000000000000000.md"
            ),
            Ordering::Less
        );
        assert_eq!(natural_filename_cmp("01_a.md", "1_a.md"), Ordering::Greater);
        assert_eq!(
            natural_filename_cmp("a2b10.md", "a2b2.md"),
            Ordering::Greater
        );
    }

    #[test]
    fn inspects_folder_siblings_in_natural_order_and_excludes_non_md() {
        let dir = TempDir::new().expect("tempdir");
        for f in [
            "1_시작.md",
            "2_대기.md",
            "9_단원정리.md",
            "10_마무리.md",
            "notes.txt",
            "img.png",
        ] {
            fs::write(dir.path().join(f), "# doc").expect("write");
        }

        let nav1 = inspect_folder_siblings(&dir.path().join("1_시작.md"));
        assert!(!nav1.has_prev);
        assert!(nav1.has_next);
        assert_eq!(nav1.next_name.as_deref(), Some("2_대기.md"));
        assert_eq!((nav1.position, nav1.total), (1, 4));

        let nav9 = inspect_folder_siblings(&dir.path().join("9_단원정리.md"));
        assert_eq!(nav9.prev_name.as_deref(), Some("2_대기.md"));
        assert_eq!(nav9.next_name.as_deref(), Some("10_마무리.md"));
        assert_eq!((nav9.position, nav9.total), (3, 4));

        let nav10 = inspect_folder_siblings(&dir.path().join("10_마무리.md"));
        assert!(nav10.has_prev);
        assert!(!nav10.has_next);
        assert_eq!(nav10.prev_name.as_deref(), Some("9_단원정리.md"));
        assert_eq!((nav10.position, nav10.total), (4, 4));
    }

    #[test]
    fn resolves_local_markdown_links_and_blocks_non_markdown() {
        let dir = TempDir::new().expect("tempdir");
        let sub = dir.path().join("sub");
        fs::create_dir_all(&sub).expect("mkdir");
        let main_doc = dir.path().join("1_시작.md");
        let linked = sub.join("한글 문서.md");
        let bad = dir.path().join("evil.exe");
        fs::write(&main_doc, "# main").expect("write");
        fs::write(&linked, "# linked").expect("write");
        fs::write(&bad, "bin").expect("write");

        let (p1, f1) = resolve_local_markdown_link(
            Some(&main_doc),
            "./sub/%ED%95%9C%EA%B8%80%20%EB%AC%B8%EC%84%9C.md#sec-1",
        )
        .expect("relative encoded");
        assert_eq!(p1, fs::canonicalize(&linked).unwrap());
        assert_eq!(f1.as_deref(), Some("sec-1"));

        let (p2, _) =
            resolve_local_markdown_link(Some(&main_doc), r".\sub\한글 문서.md").expect("backslash");
        assert_eq!(p2, fs::canonicalize(&linked).unwrap());

        let (p3, _) =
            resolve_local_markdown_link(Some(&linked), "../1_시작.md").expect("parent rel");
        assert_eq!(p3, fs::canonicalize(&main_doc).unwrap());

        let abs_str = linked.display().to_string();
        let (p4, _) = resolve_local_markdown_link(None, &abs_str).expect("abs path");
        assert_eq!(p4, fs::canonicalize(&linked).unwrap());

        let file_url = format!("file:///{}", abs_str.replace('\\', "/"));
        let (p5, _) = resolve_local_markdown_link(None, &file_url).expect("file url");
        assert_eq!(p5, fs::canonicalize(&linked).unwrap());

        assert!(matches!(
            resolve_local_markdown_link(Some(&main_doc), "./evil.exe"),
            Err(AppError::AssetForbidden { .. })
        ));
        assert!(matches!(
            resolve_local_markdown_link(None, "./sub/한글 문서.md"),
            Err(AppError::AssetForbidden { .. })
        ));
        assert!(matches!(
            resolve_local_markdown_link(Some(&main_doc), "./missing.md"),
            Err(AppError::FileNotFound { .. })
        ));
    }
}
