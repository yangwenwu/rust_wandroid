use std::fmt;

/// A normalized article row reused across home, top, category, project,
/// search, favorites, shares, and navigation screens.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Article {
    pub description: String,
    pub id: i64,
    pub origin_id: i64,
    pub title: String,
    pub link: String,
    pub author: String,
    pub date: String,
    pub category: String,
    #[serde(skip)]
    pub collected: bool,
}

impl Article {
    /// Original article id used when toggling collect status.
    pub fn target_id(&self) -> i64 {
        if self.origin_id > 0 {
            self.origin_id
        } else {
            self.id
        }
    }
}

/// Recursive category node shared by knowledge tree and project tree.
#[derive(Debug, Clone)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub children: Vec<Category>,
}

/// Home banner item.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Banner {
    pub title: String,
    pub url: String,
    #[allow(dead_code)]
    pub image: String,
}

/// Navigation group containing related site links.
#[derive(Debug, Clone)]
pub struct NavigationGroup {
    pub name: String,
    pub articles: Vec<Article>,
}

/// Paginated article list response.
#[derive(Debug, Clone)]
pub struct Page {
    pub articles: Vec<Article>,
    pub over: bool,
}

/// Logged-in user profile information.
#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub coins: String,
    pub rank: String,
}

/// API or network error returned by `WanClient`.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub code: i64,
    pub message: String,
}

impl ApiError {
    pub fn is_auth_expired(&self) -> bool {
        self.code == -1001
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ApiError {}
