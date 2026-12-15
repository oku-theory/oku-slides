//! The photo bank: keyless search and download on Openverse, the only host the app contacts.
//!
//! Each call is confirmed by the user first (`photo_tools`); this module holds the guards that
//! hold whatever the agent asks: one fixed host over https, an id that parses as a UUID, a
//! redirect only to that same host, a time and a size bound, and a license check on what the
//! service answers. The downloaded bytes are untrusted: they go through the paste guards of the
//! session like any pasted image (`Session::attach`).

use std::time::Duration;

use async_trait::async_trait;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use snafu::{Backtrace, ResultExt, Snafu, ensure};

/// The one host contacted.
pub const HOST: &str = "api.openverse.org";
/// Results asked of a search.
const PAGE_SIZE: usize = 8;
/// Longest query sent, in characters.
const MAX_QUERY_CHARS: usize = 200;
/// Largest photo kept, in bytes (the service's `thumb` is about 600 px wide).
pub const MAX_PHOTO_BYTES: usize = 8 * 1024 * 1024;
/// Time allowed to a call.
const TIMEOUT: Duration = Duration::from_secs(20);
/// Redirects followed, all within [`HOST`].
const MAX_REDIRECTS: usize = 3;
/// Longest title and creator kept, in characters.
const MAX_TITLE_CHARS: usize = 120;
const MAX_CREATOR_CHARS: usize = 80;

/// Which licenses a search accepts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Licenses {
    /// CC0 and public domain marks: no credit is owed.
    #[default]
    Free,
    /// Also CC BY: the credit must be shown (`credit` of the image).
    Attribution,
}

impl Licenses {
    /// The `license` parameter of the service.
    fn query(self) -> &'static str {
        match self {
            Self::Free => "cc0,pdm",
            Self::Attribution => "cc0,pdm,by",
        }
    }
}

/// A photo as a search or a download describes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Photo {
    /// The service's id, a UUID.
    pub id: String,
    /// Its title, cleaned and bounded.
    pub title: String,
    /// Its author, when the service knows it.
    pub creator: Option<String>,
    /// `cc0`, `pdm` or `by`.
    pub license: String,
    /// The line to show with the photo, `credit` of the image widget.
    pub credit: String,
    /// Whether the license requires showing the credit.
    pub credit_required: bool,
    /// Where the work lives, for the user.
    pub landing_url: Option<String>,
}

/// A photo and its bytes.
#[derive(Debug)]
pub struct Fetched {
    /// What the service says about it.
    pub photo: Photo,
    /// The image bytes, still untrusted.
    pub bytes: Vec<u8>,
}

/// Why the photo bank refused or failed.
#[derive(Debug, Snafu)]
#[snafu(visibility(pub(crate)))]
pub enum PhotoError {
    /// The service could not be reached.
    #[snafu(display("the photo service could not be reached"))]
    Network {
        /// The transport error.
        source: reqwest::Error,
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The service answered with a failure status.
    #[snafu(display("the photo service answered {status}"))]
    Status {
        /// The HTTP status.
        status: u16,
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The answer is not the JSON expected.
    #[snafu(display("the photo service sent an answer that is not understood"))]
    Malformed {
        /// The parse error.
        source: serde_json::Error,
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The photo or the answer is over its size bound.
    #[snafu(display("the photo is larger than {MAX_PHOTO_BYTES} bytes"))]
    TooLarge {
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The id the agent gave is not a UUID.
    #[snafu(display("not a photo id"))]
    BadId {
        /// The parse error.
        source: uuid::Error,
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The photo's license is not CC0, public domain or CC BY.
    #[snafu(display("the photo's license {license} is not allowed"))]
    LicenseNotAllowed {
        /// The license the service names.
        license: String,
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The search has no words.
    #[snafu(display("empty search"))]
    EmptyQuery {
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The answer is about another work than the one asked.
    #[snafu(display("the photo service answered for another photo"))]
    Mismatch {
        /// Where it happened.
        backtrace: Backtrace,
    },
    /// The HTTP client could not be built.
    #[snafu(display("the photo service could not be set up"))]
    Client {
        /// The builder error.
        source: reqwest::Error,
        /// Where it happened.
        backtrace: Backtrace,
    },
}

/// Where photos come from: Openverse in the app, a fake in tests.
#[async_trait]
pub trait PhotoSource: Send + Sync {
    /// Photos for `query`, among `licenses`.
    ///
    /// # Errors
    ///
    /// Fails if the query is empty or the service does not answer in a way that is understood.
    async fn search(&self, query: &str, licenses: Licenses) -> Result<Vec<Photo>, PhotoError>;

    /// The photo `id` and its bytes.
    ///
    /// # Errors
    ///
    /// Fails if `id` is not a UUID, the license is not allowed, the photo is too large, or the
    /// service does not answer.
    async fn fetch(&self, id: &str) -> Result<Fetched, PhotoError>;
}

/// The keyless Openverse API.
#[derive(Debug, Default)]
pub struct Openverse;

#[async_trait]
impl PhotoSource for Openverse {
    async fn search(&self, query: &str, licenses: Licenses) -> Result<Vec<Photo>, PhotoError> {
        let query: String = query.trim().chars().take(MAX_QUERY_CHARS).collect();
        ensure!(!query.is_empty(), EmptyQuerySnafu);
        let url = search_url(&query, licenses);
        let body = get(&url, MAX_JSON_BYTES).await?;
        parse_results(&body)
    }

    async fn fetch(&self, id: &str) -> Result<Fetched, PhotoError> {
        let id = uuid::Uuid::parse_str(id).context(BadIdSnafu)?.hyphenated().to_string();
        let detail = get(&format!("https://{HOST}/v1/images/{id}/"), MAX_JSON_BYTES).await?;
        let photo = parse_one(&detail)?;
        ensure!(photo.id == id, MismatchSnafu);
        ensure!(is_allowed(&photo.license), LicenseNotAllowedSnafu { license: photo.license });
        let bytes = get(&format!("https://{HOST}/v1/images/{id}/thumb/"), MAX_PHOTO_BYTES).await?;
        Ok(Fetched { photo, bytes })
    }
}

/// Longest landing page address kept.
const MAX_URL_CHARS: usize = 300;

/// Longest JSON answer read.
const MAX_JSON_BYTES: usize = 1024 * 1024;

/// The licenses a download accepts, whatever the search asked.
fn is_allowed(license: &str) -> bool {
    matches!(license, "cc0" | "pdm" | "by")
}

/// The search URL: the query percent-encoded, mature content excluded.
fn search_url(query: &str, licenses: Licenses) -> String {
    format!(
        "https://{HOST}/v1/images/?q={}&license={}&page_size={PAGE_SIZE}&mature=false",
        encode(query),
        licenses.query()
    )
}

const HEX: [char; 16] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F'];

/// `s` percent-encoded: only the unreserved ASCII bytes stay.
fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            out.push('%');
            out.extend([HEX[usize::from(b >> 4)], HEX[usize::from(b & 15)]]);
        }
    }
    out
}

/// The client: system roots, no cookie, a bounded time, and redirects only within [`HOST`].
fn client() -> Result<reqwest::Client, PhotoError> {
    let redirects = reqwest::redirect::Policy::custom(|attempt| {
        let same = attempt.url().scheme() == "https" && attempt.url().host_str() == Some(HOST);
        if same && attempt.previous().len() < MAX_REDIRECTS { attempt.follow() } else { attempt.stop() }
    });
    reqwest::Client::builder()
        .https_only(true)
        .redirect(redirects)
        .timeout(TIMEOUT)
        .user_agent("oku-slides")
        .build()
        .context(ClientSnafu)
}

/// The body of `url`, at most `max` bytes.
async fn get(url: &str, max: usize) -> Result<Vec<u8>, PhotoError> {
    let mut response = client()?.get(url).send().await.context(NetworkSnafu)?;
    let status = response.status();
    ensure!(status.is_success(), StatusSnafu { status: status.as_u16() });
    ensure!(response.content_length().is_none_or(|n| n <= max as u64), TooLargeSnafu);
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.context(NetworkSnafu)? {
        ensure!(body.len() + chunk.len() <= max, TooLargeSnafu);
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// What the service says of one work; the fields used.
#[derive(Debug, Deserialize)]
struct Work {
    id: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creator: Option<String>,
    license: String,
    #[serde(default)]
    license_version: Option<String>,
    #[serde(default)]
    foreign_landing_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Results {
    results: Vec<Work>,
}

/// The photos of a search answer; one with an id that is not a UUID is left out.
fn parse_results(body: &[u8]) -> Result<Vec<Photo>, PhotoError> {
    let answer: Results = serde_json::from_slice(body).context(MalformedSnafu)?;
    Ok(answer
        .results
        .into_iter()
        .filter_map(Work::into_photo)
        .filter(|p| is_allowed(&p.license))
        .take(PAGE_SIZE)
        .collect())
}

/// The photo of a detail answer.
fn parse_one(body: &[u8]) -> Result<Photo, PhotoError> {
    let work: Work = serde_json::from_slice(body).context(MalformedSnafu)?;
    let license = work.license.to_ascii_lowercase();
    work.into_photo().ok_or_else(|| LicenseNotAllowedSnafu { license }.build())
}

impl Work {
    /// `None` if the id is not a UUID (it would be refused at download anyway).
    fn into_photo(self) -> Option<Photo> {
        let id = uuid::Uuid::parse_str(&self.id).ok()?.hyphenated().to_string();
        let license = self.license.to_ascii_lowercase();
        let title = clean(self.title.as_deref().unwrap_or_default(), MAX_TITLE_CHARS);
        let creator = self.creator.as_deref().map(|c| clean(c, MAX_CREATOR_CHARS)).filter(|c| !c.is_empty());
        let credit = credit_line(&title, creator.as_deref(), &license, self.license_version.as_deref());
        // A landing page is shown to the user: https only.
        let landing_url = self.foreign_landing_url.filter(|u| {
            u.starts_with("https://")
                && u.len() <= MAX_URL_CHARS
                && !u.contains(char::is_whitespace)
                && !u.contains(char::is_control)
        });
        Some(Photo { id, title, creator, credit_required: license == "by", license, credit, landing_url })
    }
}

/// `s` without control characters, trimmed and cut to `max` characters.
fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control()).take(max).collect::<String>().trim().to_owned()
}

/// The credit to show under a photo: title, author, license.
fn credit_line(title: &str, creator: Option<&str>, license: &str, version: Option<&str>) -> String {
    let label = match (license, version) {
        ("cc0", _) => "CC0".to_owned(),
        ("pdm", _) => "Public Domain Mark".to_owned(),
        (other, Some(v)) => format!("CC {} {v}", other.to_ascii_uppercase()),
        (other, None) => format!("CC {}", other.to_ascii_uppercase()),
    };
    let mut parts = Vec::new();
    if !title.is_empty() {
        parts.push(title.to_owned());
    }
    if let Some(c) = creator {
        parts.push(c.to_owned());
    }
    parts.push(label);
    parts.join(" / ")
}

#[cfg(test)]
#[path = "photos_tests.rs"]
mod photos_tests;
