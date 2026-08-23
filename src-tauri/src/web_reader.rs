use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const DEFAULT_FIRECRAWL_URL: &str = "https://api.firecrawl.dev";
const DEFAULT_JINA_URL: &str = "https://r.jina.ai";
const FXTWITTER_API_ROOT: &str = "https://api.fxtwitter.com";
const READER_TIMEOUT: Duration = Duration::from_secs(45);
const MAX_READER_RESPONSE_BYTES: usize = 900_000;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebReaderSettings {
    #[serde(default)]
    pub provider: String,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub api_key: String,
}

impl Default for WebReaderSettings {
    fn default() -> Self {
        Self {
            provider: "direct".to_string(),
            base_url: String::new(),
            api_key: String::new(),
        }
    }
}

impl WebReaderSettings {
    pub fn normalized(&self) -> Self {
        let provider = match self.provider.trim().to_ascii_lowercase().as_str() {
            "firecrawl" => "firecrawl",
            "jina" => "jina",
            _ => "direct",
        };
        let default_url = match provider {
            "firecrawl" => DEFAULT_FIRECRAWL_URL,
            "jina" => DEFAULT_JINA_URL,
            _ => "",
        };
        Self {
            provider: provider.to_string(),
            base_url: if self.base_url.trim().is_empty() {
                default_url.to_string()
            } else {
                self.base_url.trim().trim_end_matches('/').to_string()
            },
            api_key: self.api_key.trim().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebReaderPage {
    pub title: String,
    pub content: String,
    pub source_url: String,
    pub provider: String,
    pub is_article: bool,
    pub has_playable_media: bool,
}

#[derive(Debug, Deserialize)]
struct FirecrawlResponse {
    success: Option<bool>,
    error: Option<String>,
    data: Option<FirecrawlData>,
}

#[derive(Debug, Deserialize)]
struct FirecrawlData {
    markdown: Option<String>,
    metadata: Option<FirecrawlMetadata>,
}

#[derive(Debug, Deserialize)]
struct FirecrawlMetadata {
    title: Option<serde_json::Value>,
    #[serde(rename = "sourceURL")]
    source_url: Option<String>,
}

pub async fn read_url(url: &Url, settings: &WebReaderSettings) -> Result<WebReaderPage, String> {
    super::validate_public_url(url)?;
    let mut errors = Vec::new();
    if let Some((handle, status_id)) = x_status_target(url) {
        match fetch_fxtwitter(url, &handle, &status_id).await {
            Ok(page) => return Ok(page),
            Err(error) => errors.push(format!("X reader: {error}")),
        }
    }

    let normalized = settings.normalized();
    if normalized.provider == "firecrawl" {
        match fetch_firecrawl(url, &normalized).await {
            Ok(page) => return Ok(page),
            Err(error) => errors.push(format!("Firecrawl: {error}")),
        }
    } else if normalized.provider == "jina" {
        match fetch_jina(url, &normalized).await {
            Ok(page) => return Ok(page),
            Err(error) => errors.push(format!("Jina Reader: {error}")),
        }
    }

    match fetch_direct(url).await {
        Ok(page) => return Ok(page),
        Err(error) => errors.push(format!("direct reader: {error}")),
    }

    if normalized.provider != "jina" {
        let jina = WebReaderSettings {
            provider: "jina".to_string(),
            base_url: DEFAULT_JINA_URL.to_string(),
            api_key: String::new(),
        };
        match fetch_jina(url, &jina).await {
            Ok(page) => return Ok(page),
            Err(error) => errors.push(format!("Jina Reader fallback: {error}")),
        }
    }

    Err(errors.join("; "))
}

fn reader_content_is_usable(content: &str) -> bool {
    let compact = content.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact
        .chars()
        .filter(|character| !character.is_whitespace())
        .count()
        < 60
    {
        return false;
    }
    let sample = compact
        .chars()
        .take(4_000)
        .collect::<String>()
        .to_ascii_lowercase();
    let blocked = (sample.contains("warning:") && sample.contains("target url returned error"))
        || sample.contains("title: just a moment")
        || sample.contains("performing security verification")
        || (sample.contains("attention required") && sample.contains("cloudflare"))
        || sample.contains("javascript is not available")
        || sample.contains("enable javascript and cookies to continue")
        || sample.contains("please verify you are human");
    !blocked
}

fn ensure_usable_reader_content(content: String, provider: &str) -> Result<String, String> {
    if reader_content_is_usable(&content) {
        Ok(content)
    } else {
        Err(format!(
            "{provider} returned no substantial readable content"
        ))
    }
}

fn jina_title(content: &str, url: &Url) -> String {
    content
        .lines()
        .find_map(|line| line.trim().strip_prefix("Title:"))
        .map(str::trim)
        .filter(|title| !title.is_empty())
        .unwrap_or_else(|| url.host_str().unwrap_or("Web source"))
        .to_string()
}

async fn fetch_direct(url: &Url) -> Result<WebReaderPage, String> {
    let fetch_url = direct_reader_url(url);
    let content = ensure_usable_reader_content(
        super::fetch_capture_source(&fetch_url).await?,
        "The webpage",
    )?;
    Ok(WebReaderPage {
        title: url.host_str().unwrap_or("Web source").to_string(),
        content,
        source_url: url.to_string(),
        provider: "direct".to_string(),
        is_article: true,
        has_playable_media: false,
    })
}

fn x_status_target(url: &Url) -> Option<(String, String)> {
    let host = url.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if !["x.com", "twitter.com", "fxtwitter.com", "fixupx.com"]
        .iter()
        .any(|domain| host == *domain || host.ends_with(&format!(".{domain}")))
    {
        return None;
    }
    let segments = url.path_segments()?.collect::<Vec<_>>();
    let status_index = segments
        .iter()
        .position(|segment| matches!(*segment, "status" | "statuses"))?;
    let status_id = segments.get(status_index + 1)?.trim();
    if !(2..=20).contains(&status_id.len()) || !status_id.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    let handle = segments
        .first()
        .copied()
        .filter(|value| {
            !matches!(*value, "i" | "web" | "status" | "statuses")
                && !value.is_empty()
                && value
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
        .unwrap_or("i");
    Some((handle.to_string(), status_id.to_string()))
}

fn article_block_markdown(block: &serde_json::Value) -> Option<String> {
    let text = block.get("text")?.as_str()?.trim();
    if text.is_empty() {
        return Some(String::new());
    }
    let prefix = match block.get("type").and_then(serde_json::Value::as_str) {
        Some("header-one") => "# ",
        Some("header-two") => "## ",
        Some("header-three") => "### ",
        Some("unordered-list-item") => "- ",
        Some("ordered-list-item") => "1. ",
        Some("blockquote") => "> ",
        _ => "",
    };
    Some(format!("{prefix}{text}"))
}

fn push_unique_url(urls: &mut Vec<String>, value: Option<&serde_json::Value>) {
    let Some(url) = value
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|url| url.starts_with("https://") || url.starts_with("http://"))
    else {
        return;
    };
    if !urls.iter().any(|existing| existing == url) {
        urls.push(url.to_string());
    }
}

fn collect_fxtwitter_media_urls(tweet: &serde_json::Value) -> Vec<String> {
    let mut urls = Vec::new();
    push_unique_url(
        &mut urls,
        tweet.pointer("/article/cover_media/media_info/original_img_url"),
    );
    if let Some(media) = tweet
        .pointer("/article/media_entities")
        .and_then(serde_json::Value::as_array)
    {
        for item in media {
            push_unique_url(&mut urls, item.pointer("/media_info/original_img_url"));
        }
    }
    for collection in ["/media/photos", "/media/videos"] {
        if let Some(media) = tweet
            .pointer(collection)
            .and_then(serde_json::Value::as_array)
        {
            for item in media {
                push_unique_url(&mut urls, item.get("url"));
                push_unique_url(&mut urls, item.get("thumbnail_url"));
            }
        }
    }
    push_unique_url(&mut urls, tweet.pointer("/media/external/url"));
    push_unique_url(&mut urls, tweet.pointer("/media/external/thumbnail_url"));
    urls
}

fn parse_fxtwitter_page(
    source_url: &Url,
    payload: &serde_json::Value,
) -> Result<WebReaderPage, String> {
    if payload.get("code").and_then(serde_json::Value::as_u64) != Some(200) {
        return Err(payload
            .get("message")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("FxTwitter could not read this post")
            .to_string());
    }
    let tweet = payload
        .get("tweet")
        .or_else(|| payload.get("status"))
        .ok_or_else(|| "FxTwitter returned no post".to_string())?;
    let article = tweet.get("article").filter(|value| !value.is_null());
    let author_name = tweet
        .pointer("/author/name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("Unknown author")
        .trim();
    let screen_name = tweet
        .pointer("/author/screen_name")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .trim();
    let title = article
        .and_then(|value| value.get("title"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            if screen_name.is_empty() {
                format!("Post by {author_name}")
            } else {
                format!("Post by {author_name} (@{screen_name})")
            }
        });
    let mut body = article
        .and_then(|value| value.pointer("/content/blocks"))
        .and_then(serde_json::Value::as_array)
        .map(|blocks| {
            blocks
                .iter()
                .filter_map(article_block_markdown)
                .collect::<Vec<_>>()
                .join("\n\n")
        })
        .unwrap_or_default();
    if body.trim().is_empty() {
        body = article
            .and_then(|value| value.get("preview_text"))
            .or_else(|| tweet.get("text"))
            .or_else(|| tweet.pointer("/raw_text/text"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
    }
    let media_urls = collect_fxtwitter_media_urls(tweet);
    if body.trim().is_empty() && media_urls.is_empty() {
        return Err("FxTwitter returned no readable post content".to_string());
    }
    let mut content = vec![format!("Title: {title}")];
    let author = if screen_name.is_empty() {
        author_name.to_string()
    } else {
        format!("{author_name} (@{screen_name})")
    };
    content.push(format!("Author: {author}"));
    if let Some(published) = article
        .and_then(|value| value.get("created_at"))
        .or_else(|| tweet.get("created_at"))
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        content.push(format!("Published: {published}"));
    }
    content.push(format!("Source: {source_url}"));
    if !body.trim().is_empty() {
        content.push(body);
    }
    if !media_urls.is_empty() {
        content.push(format!("Media:\n- {}", media_urls.join("\n- ")));
    }
    let has_playable_media = tweet
        .pointer("/media/videos")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|items| !items.is_empty())
        || tweet
            .pointer("/media/external")
            .is_some_and(|value| !value.is_null());
    Ok(WebReaderPage {
        title,
        content: super::truncate_utf8(&content.join("\n\n"), super::MAX_CAPTURE_SOURCE_BYTES),
        source_url: source_url.to_string(),
        provider: "fxtwitter".to_string(),
        is_article: article.is_some(),
        has_playable_media,
    })
}

async fn fetch_fxtwitter(
    source_url: &Url,
    handle: &str,
    status_id: &str,
) -> Result<WebReaderPage, String> {
    let v2_endpoint = Url::parse(&format!("{FXTWITTER_API_ROOT}/2/status/{status_id}"))
        .map_err(|_| "Could not build the FxTwitter v2 API URL".to_string())?;
    match fetch_fxtwitter_endpoint(source_url, v2_endpoint).await {
        Ok(page) => Ok(page),
        Err(v2_error) => {
            let legacy_endpoint =
                Url::parse(&format!("{FXTWITTER_API_ROOT}/{handle}/status/{status_id}"))
                    .map_err(|_| "Could not build the FxTwitter legacy API URL".to_string())?;
            fetch_fxtwitter_endpoint(source_url, legacy_endpoint)
                .await
                .map_err(|legacy_error| {
                    format!("v2 failed: {v2_error}; legacy failed: {legacy_error}")
                })
        }
    }
}

async fn fetch_fxtwitter_endpoint(
    source_url: &Url,
    endpoint: Url,
) -> Result<WebReaderPage, String> {
    let client = reqwest::Client::builder()
        .timeout(READER_TIMEOUT)
        .user_agent(concat!("TierNote/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|error| format!("Could not create FxTwitter client: {error}"))?;
    let response = client
        .get(endpoint)
        .send()
        .await
        .map_err(|error| format!("Could not reach FxTwitter: {error}"))?;
    let status = response.status();
    let body = read_bounded_body(response).await?;
    if !status.is_success() {
        return Err(format!("FxTwitter returned HTTP {status}"));
    }
    let payload: serde_json::Value = serde_json::from_slice(&body)
        .map_err(|error| format!("FxTwitter returned invalid JSON: {error}"))?;
    parse_fxtwitter_page(source_url, &payload)
}

fn direct_reader_url(url: &Url) -> Url {
    let host = url
        .host_str()
        .unwrap_or_default()
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let mut target = url.clone();
    if (host == "reddit.com" || host.ends_with(".reddit.com")) && url.path().contains("/comments/")
    {
        let _ = target.set_host(Some("www.reddit.com"));
        if !target.path().ends_with(".rss") {
            target.set_path(&format!("{}.rss", target.path()));
        }
        target.set_query(None);
        target.set_fragment(None);
    } else if matches!(host.as_str(), "toutiao.com" | "www.toutiao.com")
        && (url.path().starts_with("/article/") || url.path().starts_with("/i"))
    {
        let _ = target.set_host(Some("m.toutiao.com"));
    }
    target
}

fn provider_endpoint(settings: &WebReaderSettings, suffix: &str) -> Result<Url, String> {
    let base = settings.base_url.trim().trim_end_matches('/');
    let parsed = Url::parse(base).map_err(|_| "Web reader API URL is invalid".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err("Web reader API URL must use HTTP or HTTPS and include a host".to_string());
    }
    if base.ends_with(suffix) {
        Ok(parsed)
    } else {
        Url::parse(&format!("{base}{suffix}"))
            .map_err(|_| "Web reader API URL is invalid".to_string())
    }
}

async fn fetch_firecrawl(url: &Url, settings: &WebReaderSettings) -> Result<WebReaderPage, String> {
    let endpoint = provider_endpoint(settings, "/v2/scrape")?;
    let client = reqwest::Client::builder()
        .timeout(READER_TIMEOUT)
        .build()
        .map_err(|error| format!("Could not create Firecrawl client: {error}"))?;
    let mut request = client.post(endpoint).json(&serde_json::json!({
        "url": url,
        "formats": ["markdown"]
    }));
    if !settings.api_key.is_empty() {
        request = request.bearer_auth(&settings.api_key);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("Could not reach Firecrawl: {error}"))?;
    let status = response.status();
    let body = read_bounded_body(response).await?;
    if !status.is_success() {
        return Err(format!("Firecrawl returned HTTP {status}"));
    }
    let payload: FirecrawlResponse = serde_json::from_slice(&body)
        .map_err(|error| format!("Firecrawl returned invalid JSON: {error}"))?;
    if payload.success == Some(false) {
        return Err(payload
            .error
            .unwrap_or_else(|| "Firecrawl rejected the URL".to_string()));
    }
    let data = payload
        .data
        .ok_or_else(|| "Firecrawl returned no page data".to_string())?;
    let content = data
        .markdown
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| "Firecrawl returned empty page content".to_string())?;
    let content = ensure_usable_reader_content(content, "Firecrawl")?;
    let metadata = data.metadata;
    let title = metadata
        .as_ref()
        .and_then(|value| value.title.as_ref())
        .and_then(|value| {
            value
                .as_str()
                .or_else(|| value.as_array()?.first()?.as_str())
        })
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| url.host_str().unwrap_or("Web source"))
        .to_string();
    let source_url = metadata
        .and_then(|value| value.source_url)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| url.to_string());
    Ok(WebReaderPage {
        title,
        content: super::truncate_utf8(&content, super::MAX_CAPTURE_SOURCE_BYTES),
        source_url,
        provider: "firecrawl".to_string(),
        is_article: true,
        has_playable_media: false,
    })
}

async fn fetch_jina(url: &Url, settings: &WebReaderSettings) -> Result<WebReaderPage, String> {
    let base = settings.base_url.trim().trim_end_matches('/');
    let endpoint = Url::parse(&format!("{base}/{}", url.as_str()))
        .map_err(|_| "Jina Reader API URL is invalid".to_string())?;
    if !matches!(endpoint.scheme(), "http" | "https") || endpoint.host_str().is_none() {
        return Err("Jina Reader API URL must use HTTP or HTTPS and include a host".to_string());
    }
    let client = reqwest::Client::builder()
        .timeout(READER_TIMEOUT)
        .build()
        .map_err(|error| format!("Could not create Jina Reader client: {error}"))?;
    let mut request = client.get(endpoint);
    if !settings.api_key.is_empty() {
        request = request.bearer_auth(&settings.api_key);
    }
    let response = request
        .send()
        .await
        .map_err(|error| format!("Could not reach Jina Reader: {error}"))?;
    let status = response.status();
    let body = read_bounded_body(response).await?;
    if !status.is_success() {
        return Err(format!("Jina Reader returned HTTP {status}"));
    }
    let content = ensure_usable_reader_content(
        String::from_utf8_lossy(&body).trim().to_string(),
        "Jina Reader",
    )?;
    let title = jina_title(&content, url);
    Ok(WebReaderPage {
        title,
        content: super::truncate_utf8(&content, super::MAX_CAPTURE_SOURCE_BYTES),
        source_url: url.to_string(),
        provider: "jina".to_string(),
        is_article: true,
        has_playable_media: false,
    })
}

async fn read_bounded_body(mut response: reqwest::Response) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_READER_RESPONSE_BYTES as u64)
    {
        return Err("The web reader response is too large".to_string());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|error| format!("Could not finish reading the web reader response: {error}"))?
    {
        if body.len() + chunk.len() > MAX_READER_RESPONSE_BYTES {
            return Err("The web reader response is too large".to_string());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_reader_provider_defaults() {
        let firecrawl = WebReaderSettings {
            provider: "firecrawl".into(),
            ..Default::default()
        }
        .normalized();
        assert_eq!(firecrawl.base_url, DEFAULT_FIRECRAWL_URL);

        let direct = WebReaderSettings {
            provider: "unknown".into(),
            base_url: "  ".into(),
            api_key: " key ".into(),
        }
        .normalized();
        assert_eq!(direct.provider, "direct");
        assert_eq!(direct.api_key, "key");
    }

    #[test]
    fn reader_quality_gate_rejects_block_pages_and_accepts_prose() {
        let prose = "This source contains a complete explanation with concrete evidence, context, limitations, and enough readable detail to create a faithful note.";
        assert!(reader_content_is_usable(prose));
        assert!(!reader_content_is_usable(
            "Title: Just a moment. Performing security verification. Please verify you are human before continuing to the requested article."
        ));
        assert!(!reader_content_is_usable(
            "Warning: Target URL returned error 403. This page could not be accessed and no source article text was returned by the reader."
        ));
        assert!(!reader_content_is_usable(
            "JavaScript is not available. We have detected that JavaScript is disabled in this browser. Please enable JavaScript and cookies to continue."
        ));
    }

    #[test]
    fn builds_firecrawl_endpoint_without_duplicate_suffix() {
        let settings = WebReaderSettings {
            provider: "firecrawl".into(),
            base_url: "https://reader.example/v2/scrape".into(),
            ..Default::default()
        };
        assert_eq!(
            provider_endpoint(&settings, "/v2/scrape").unwrap().as_str(),
            "https://reader.example/v2/scrape"
        );
    }

    #[test]
    fn direct_reader_uses_public_reddit_rss_and_toutiao_mobile_pages() {
        let reddit = Url::parse(
            "https://old.reddit.com/r/tiernote/comments/example/a_post/?utm_source=share",
        )
        .unwrap();
        assert_eq!(
            direct_reader_url(&reddit).as_str(),
            "https://www.reddit.com/r/tiernote/comments/example/a_post/.rss"
        );

        let toutiao = Url::parse("https://www.toutiao.com/article/123/?source=share").unwrap();
        assert_eq!(
            direct_reader_url(&toutiao).as_str(),
            "https://m.toutiao.com/article/123/?source=share"
        );
    }

    #[test]
    fn recognizes_x_status_urls_without_accepting_lookalike_hosts() {
        let status = Url::parse("https://x.com/xiaoerzhan/status/2091353081376055711").unwrap();
        assert_eq!(
            x_status_target(&status),
            Some(("xiaoerzhan".into(), "2091353081376055711".into()))
        );
        let bare = Url::parse("https://twitter.com/i/web/status/2091353081376055711").unwrap();
        assert_eq!(
            x_status_target(&bare),
            Some(("i".into(), "2091353081376055711".into()))
        );
        let lookalike =
            Url::parse("https://x.com.evil.example/user/status/2091353081376055711").unwrap();
        assert_eq!(x_status_target(&lookalike), None);
    }

    #[test]
    fn parses_x_article_blocks_into_readable_source_material() {
        let source = Url::parse("https://x.com/writer/status/2091353081376055711").unwrap();
        let payload = serde_json::json!({
            "code": 200,
            "status": {
                "author": { "name": "Writer", "screen_name": "writer" },
                "created_at": "Sun Aug 23 02:33:24 +0000 2026",
                "article": {
                    "title": "A useful article",
                    "created_at": "2026-08-23T02:33:24Z",
                    "content": { "blocks": [
                        { "type": "header-two", "text": "First section" },
                        { "type": "unstyled", "text": "Substantial article prose." },
                        { "type": "atomic", "text": " " }
                    ]},
                    "cover_media": { "media_info": {
                        "original_img_url": "https://pbs.twimg.com/media/cover.jpg"
                    }}
                },
                "media": {}
            }
        });
        let page = parse_fxtwitter_page(&source, &payload).unwrap();
        assert_eq!(page.title, "A useful article");
        assert_eq!(page.provider, "fxtwitter");
        assert!(page.is_article);
        assert!(!page.has_playable_media);
        assert!(page.content.contains("## First section"));
        assert!(page.content.contains("Substantial article prose."));
        assert!(page
            .content
            .contains("https://pbs.twimg.com/media/cover.jpg"));
    }

    #[test]
    fn marks_x_video_posts_without_misclassifying_text_posts() {
        let source = Url::parse("https://x.com/writer/status/2091353081376055711").unwrap();
        let payload = serde_json::json!({
            "code": 200,
            "tweet": {
                "text": "A short video explanation",
                "author": { "name": "Writer", "screen_name": "writer" },
                "media": { "videos": [{
                    "url": "https://video.twimg.com/example.mp4",
                    "thumbnail_url": "https://pbs.twimg.com/example.jpg"
                }]}
            }
        });
        let page = parse_fxtwitter_page(&source, &payload).unwrap();
        assert!(!page.is_article);
        assert!(page.has_playable_media);
        assert!(page.content.contains("A short video explanation"));
    }
}
