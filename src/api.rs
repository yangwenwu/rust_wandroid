use crate::models::{ApiError, Article, Banner, Category, NavigationGroup, Page, Profile};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;

const BASE_URL: &str = "https://wanandroid.com/";

/// Thread-safe WanAndroid API client backed by `ureq::Agent` with an in-memory cookie store.
#[derive(Clone)]
pub struct WanClient {
    agent: Arc<ureq::Agent>,
}

impl Default for WanClient {
    fn default() -> Self {
        Self::new()
    }
}

impl WanClient {
    pub fn new() -> Self {
        let tls = native_tls::TlsConnector::new().expect("failed to create TLS connector");
        let agent = ureq::AgentBuilder::new()
            .try_proxy_from_env(true)
            .timeout(Duration::from_secs(14))
            .timeout_connect(Duration::from_secs(9))
            .timeout_read(Duration::from_secs(15))
            .tls_connector(Arc::new(tls))
            .build();
        Self {
            agent: Arc::new(agent),
        }
    }

    fn request(&self, path: &str, form: Option<&[(&str, &str)]>) -> Result<Value, ApiError> {
        let url = format!("{BASE_URL}{path}");
        let resp = match form {
            Some(fields) => self.agent.post(&url).send_form(fields),
            None => self.agent.get(&url).call(),
        };

        let response = match resp {
            Ok(r) => r,
            Err(ureq::Error::Status(code, _)) => {
                return Err(ApiError {
                    code: code as i64,
                    message: format!("网络请求失败（HTTP {code}）"),
                });
            }
            Err(ureq::Error::Transport(e)) => {
                return Err(ApiError {
                    code: -1,
                    message: format!("网络错误：{e}"),
                });
            }
        };

        let text = response.into_string().map_err(|e| ApiError {
            code: -1,
            message: format!("读取响应失败：{e}"),
        })?;

        let json: Value = serde_json::from_str(&text).map_err(|e| ApiError {
            code: -1,
            message: format!("解析 JSON 失败：{e}"),
        })?;

        let error_code = json.get("errorCode").and_then(Value::as_i64).unwrap_or(-1);
        if error_code != 0 {
            let msg = get_text(&json, "errorMsg");
            return Err(ApiError {
                code: error_code,
                message: if msg.is_empty() {
                    "请求失败".to_string()
                } else {
                    msg
                },
            });
        }

        Ok(json)
    }

    // ---- 首页 ----

    pub fn home(&self, page: usize) -> Result<Page, ApiError> {
        let json = self.request(&format!("article/list/{page}/json?page_size=20"), None)?;
        Ok(parse_page(&json))
    }

    pub fn top(&self) -> Result<Vec<Article>, ApiError> {
        let json = self.request("article/top/json", None)?;
        Ok(parse_articles(json.get("data")))
    }

    pub fn banners(&self) -> Result<Vec<Banner>, ApiError> {
        let json = self.request("banner/json", None)?;
        let list = json
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|item| Banner {
                        title: plain(&get_text(item, "title")),
                        url: get_text(item, "url"),
                        image: get_text(item, "imagePath"),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(list)
    }

    pub fn hot_keys(&self) -> Result<Vec<String>, ApiError> {
        let json = self.request("hotkey/json", None)?;
        let list = json
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|item| plain(&get_text(item, "name")))
                    .filter(|s| !s.trim().is_empty())
                    .collect()
            })
            .unwrap_or_default();
        Ok(list)
    }

    // ---- 体系 / 项目 / 导航 ----

    pub fn tree(&self) -> Result<Vec<Category>, ApiError> {
        let json = self.request("tree/json", None)?;
        Ok(parse_categories(json.get("data")))
    }

    pub fn navigation(&self) -> Result<Vec<NavigationGroup>, ApiError> {
        let json = self.request("navi/json", None)?;
        let list = json
            .get("data")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|item| NavigationGroup {
                        name: plain(&get_text(item, "name")),
                        articles: parse_articles(item.get("articles")),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(list)
    }

    pub fn projects(&self) -> Result<Vec<Category>, ApiError> {
        let json = self.request("project/tree/json", None)?;
        Ok(parse_categories(json.get("data")))
    }

    pub fn category_articles(&self, id: i64, page: usize) -> Result<Page, ApiError> {
        let json = self.request(
            &format!("article/list/{page}/json?cid={id}&page_size=20"),
            None,
        )?;
        Ok(parse_page(&json))
    }

    pub fn project_articles(&self, id: i64, page: usize) -> Result<Page, ApiError> {
        let json = self.request(
            &format!("project/list/{page}/json?cid={id}&page_size=20"),
            None,
        )?;
        Ok(parse_page(&json))
    }

    pub fn latest_projects(&self, page: usize) -> Result<Page, ApiError> {
        let json = self.request(
            &format!("article/listproject/{page}/json?page_size=20"),
            None,
        )?;
        Ok(parse_page(&json))
    }

    pub fn search(&self, query: &str, page: usize) -> Result<Page, ApiError> {
        let json = self.request(
            &format!("article/query/{page}/json?page_size=20"),
            Some(&[("k", query)]),
        )?;
        Ok(parse_page(&json))
    }

    // ---- 账号与收藏 ----

    pub fn favorites(&self, page: usize) -> Result<Page, ApiError> {
        let json = self.request(&format!("lg/collect/list/{page}/json?page_size=20"), None)?;
        Ok(parse_page(&json))
    }

    pub fn shares(&self, page: usize) -> Result<Page, ApiError> {
        let json = self.request(
            &format!("user/lg/private_articles/{page}/json?page_size=20"),
            None,
        )?;
        Ok(parse_page(&json))
    }

    pub fn login(&self, user: &str, password: &str) -> Result<(), ApiError> {
        self.request(
            "user/login",
            Some(&[("username", user), ("password", password)]),
        )?;
        Ok(())
    }

    pub fn register(&self, user: &str, password: &str, repeat: &str) -> Result<(), ApiError> {
        self.request(
            "user/register",
            Some(&[
                ("username", user),
                ("password", password),
                ("repassword", repeat),
            ]),
        )?;
        Ok(())
    }

    pub fn logout(&self) -> Result<(), ApiError> {
        let _ = self.request("user/logout/json", None);
        Ok(())
    }

    pub fn profile(&self) -> Result<Profile, ApiError> {
        let json = self.request("user/lg/userinfo/json", None)?;
        let data = json.get("data").unwrap_or(&Value::Null);
        let info = data.get("userInfo").unwrap_or(&Value::Null);
        let coin = data.get("coinInfo").unwrap_or(&Value::Null);
        let nickname = get_text(info, "nickname");
        let name = if nickname.is_empty() {
            get_text(info, "username")
        } else {
            nickname
        };
        Ok(Profile {
            name,
            coins: get_text(coin, "coinCount"),
            rank: get_text(coin, "rank"),
        })
    }

    pub fn collect(&self, id: i64) -> Result<(), ApiError> {
        self.request(&format!("lg/collect/{id}/json"), Some(&[]))?;
        Ok(())
    }

    pub fn uncollect(&self, id: i64) -> Result<(), ApiError> {
        self.request(&format!("lg/uncollect_originId/{id}/json"), Some(&[]))?;
        Ok(())
    }

    pub fn remove_favorite(&self, id: i64, origin_id: i64) -> Result<(), ApiError> {
        let origin = origin_id.to_string();
        self.request(
            &format!("lg/uncollect/{id}/json"),
            Some(&[("originId", origin.as_str())]),
        )?;
        Ok(())
    }
}

fn get_text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

fn plain(s: &str) -> String {
    let mut clean = String::new();
    let mut rest = s;
    // Remove the API's search highlighting without dropping Rust/Java generics.
    while let Some(start) = rest.find("<em") {
        clean.push_str(&rest[..start]);
        rest = &rest[start..];
        if !rest.starts_with("<em ") && !rest.starts_with("<em>") {
            clean.push('<');
            rest = &rest[1..];
            continue;
        }
        let Some(end) = rest.find('>') else {
            break;
        };
        rest = &rest[end + 1..];
    }
    clean.push_str(rest);
    let clean = clean
        .replace("</em>", "")
        .replace("<br>", "\n")
        .replace("<br/>", "\n");
    html_escape::decode_html_entities(&clean).into_owned()
}

fn parse_article(v: &Value) -> Article {
    let author = get_text(v, "author");
    let share_user = get_text(v, "shareUser");
    let final_author = if !author.trim().is_empty() {
        author
    } else if !share_user.trim().is_empty() {
        share_user
    } else {
        "佚名".to_string()
    };

    let nice_date = get_text(v, "niceDate");
    let date = if !nice_date.is_empty() {
        nice_date
    } else {
        get_text(v, "niceShareDate")
    };

    Article {
        id: v.get("id").and_then(Value::as_i64).unwrap_or(0),
        origin_id: v.get("originId").and_then(Value::as_i64).unwrap_or(-1),
        description: plain(&get_text(v, "desc")),
        title: plain(&get_text(v, "title")),
        link: get_text(v, "link"),
        author: final_author,
        date,
        category: plain(&get_text(v, "chapterName")),
        collected: v.get("collect").and_then(Value::as_bool).unwrap_or(false),
    }
}

fn parse_articles(v: Option<&Value>) -> Vec<Article> {
    v.and_then(Value::as_array)
        .map(|arr| arr.iter().map(parse_article).collect())
        .unwrap_or_default()
}

fn parse_category(v: &Value) -> Category {
    Category {
        id: v.get("id").and_then(Value::as_i64).unwrap_or(0),
        name: plain(&get_text(v, "name")),
        children: parse_categories(v.get("children")),
    }
}

fn parse_categories(v: Option<&Value>) -> Vec<Category> {
    v.and_then(Value::as_array)
        .map(|arr| arr.iter().map(parse_category).collect())
        .unwrap_or_default()
}

fn parse_page(json: &Value) -> Page {
    let data = json.get("data").unwrap_or(&Value::Null);
    let data = data.get("shareArticles").unwrap_or(data);
    Page {
        articles: parse_articles(data.get("datas")),
        over: data.get("over").and_then(Value::as_bool).unwrap_or(true),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keyword_highlight_is_not_source_code() {
        assert_eq!(
            plain("<em class='highlight'>Rust</em> Vec<T> &amp; Kotlin"),
            "Rust Vec<T> & Kotlin"
        );
    }
    #[test]
    fn page_formats_and_privacy() {
        let row = serde_json::json!({"id":22,"title":"test","originId":11,"collect":true});
        let data = serde_json::json!({"datas":[row],"over":false});
        for body in [
            serde_json::json!({"data":data}),
            serde_json::json!({"data":{"shareArticles":data}}),
        ] {
            let page = parse_page(&body);
            assert!(!page.over);
            assert_eq!(page.articles[0].target_id(), 11);
            assert!(page.articles[0].collected);
            assert!(serde_json::to_value(&page.articles[0])
                .unwrap()
                .get("collected")
                .is_none());
        }
    }
}
