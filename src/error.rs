use crate::i18n::ResolvedLang;
use std::fmt;
use std::path::PathBuf;

/// Unified error type for Graphite core and desktop shell operations.
#[derive(Debug)]
pub enum AppError {
    Io {
        context: String,
        source: std::io::Error,
    },
    InvalidUtf8 {
        path: PathBuf,
    },
    FileNotFound {
        path: PathBuf,
    },
    InvalidTab {
        tab_id: u64,
    },
    AssetForbidden {
        reason: String,
    },
    Serialization(serde_json::Error),
    Window(String),
    WebView(String),
}

impl AppError {
    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }

    /// Returns a user-friendly localized error message for dialogs or toast notifications.
    pub fn localized_message(&self, lang: ResolvedLang) -> String {
        match lang {
            ResolvedLang::Ko => self.user_message(),
            ResolvedLang::En => match self {
                Self::Io { context, source } => format!("{context}: {source}"),
                Self::InvalidUtf8 { path } => format!(
                    "Cannot open file because it is not valid UTF-8 text: {}",
                    path.display()
                ),
                Self::FileNotFound { path } => format!("File not found: {}", path.display()),
                Self::InvalidTab { tab_id } => format!("Tab (ID {tab_id}) could not be found."),
                Self::AssetForbidden { reason } => format!("Asset access denied: {reason}"),
                Self::Serialization(err) => format!("Internal serialization error: {err}"),
                Self::Window(msg) => format!("Window initialization error: {msg}"),
                Self::WebView(msg) => format!("Viewer engine error: {msg}"),
            },
        }
    }

    /// Returns a user-friendly Korean error message suitable for dialogs or toast notifications.
    pub fn user_message(&self) -> String {
        match self {
            Self::Io { context, source } => format!("{context}: {source}"),
            Self::InvalidUtf8 { path } => format!(
                "UTF-8 텍스트 형식이 아닌 파일이라 열 수 없습니다: {}",
                path.display()
            ),
            Self::FileNotFound { path } => {
                format!("파일을 찾을 수 없습니다: {}", path.display())
            }
            Self::InvalidTab { tab_id } => format!("요청한 탭(ID {tab_id})을 찾을 수 없습니다."),
            Self::AssetForbidden { reason } => {
                format!("이미지 리소스 접근이 거부되었습니다: {reason}")
            }
            Self::Serialization(err) => format!("내부 데이터 처리 중 오류가 발생했습니다: {err}"),
            Self::Window(msg) => format!("창 초기화 또는 제어 오류: {msg}"),
            Self::WebView(msg) => format!("뷰어 엔진 오류: {msg}"),
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.user_message())
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Serialization(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(source: std::io::Error) -> Self {
        Self::Io {
            context: "파일 입출력 오류".to_string(),
            source,
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        Self::Serialization(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_messages_are_clear_and_korean() {
        let err = AppError::InvalidUtf8 {
            path: PathBuf::from("broken.md"),
        };
        assert!(err.user_message().contains("UTF-8"));
        assert!(err.user_message().contains("broken.md"));

        let missing = AppError::FileNotFound {
            path: PathBuf::from("missing.md"),
        };
        assert!(missing.user_message().contains("찾을 수 없습니다"));

        let tab = AppError::InvalidTab { tab_id: 99 };
        assert!(tab.user_message().contains("99"));

        let forbidden = AppError::AssetForbidden {
            reason: "허용되지 않은 확장자".into(),
        };
        assert!(forbidden.user_message().contains("거부"));
    }
}
