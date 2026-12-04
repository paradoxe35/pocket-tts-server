//! Downloads into the data directory with resumable transfers: a file grows in `<name>.part` and
//! is renamed once complete, and an interrupted transfer continues from where it stopped with an
//! HTTP range request. `hf://owner/repo/path[@revision]` files land in
//! `<cache>/huggingface/owner/repo/<revision>/path`, URLs in `<cache>/url/<sha256><ext>`.

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct DownloadConfig {
    pub cache_dir: PathBuf,
    pub hf_token: Option<String>,
    pub hf_endpoint: String,
    pub offline: bool,
}

static CONFIG: OnceLock<DownloadConfig> = OnceLock::new();

pub fn configure(config: DownloadConfig) {
    let _ = CONFIG.set(config);
}

fn config() -> &'static DownloadConfig {
    CONFIG.get_or_init(|| DownloadConfig {
        cache_dir: PathBuf::from("data/cache"),
        hf_token: None,
        hf_endpoint: "https://huggingface.co".into(),
        offline: false,
    })
}

/// Why a download failed, when retrying cannot help.
#[derive(Debug)]
pub enum Permanent {
    Unauthorized(String),
    NotFound(String),
}

impl std::fmt::Display for Permanent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unauthorized(url) => write!(
                f,
                "access denied to {url}: the repository is gated or private, set HF_TOKEN to a token whose account accepted its terms"
            ),
            Self::NotFound(url) => write!(f, "not found: {url}"),
        }
    }
}

impl std::error::Error for Permanent {}

pub fn download_if_necessary(source: &str) -> Result<PathBuf> {
    if source.starts_with("http://") || source.starts_with("https://") {
        let target = url_cache_path(source);
        fetch(source, &target)?;
        Ok(target)
    } else if let Some(rest) = source.strip_prefix("hf://") {
        let file = HfFile::parse(rest)?;
        let target = file.cache_path(&config().cache_dir);
        fetch(&file.url(&config().hf_endpoint), &target)
            .with_context(|| format!("cannot download {source}"))?;
        Ok(target)
    } else {
        Ok(PathBuf::from(source))
    }
}

/// The local path `source` downloads to, without downloading it.
pub fn cached_path(source: &str) -> Result<Option<PathBuf>> {
    let path = if source.starts_with("http://") || source.starts_with("https://") {
        url_cache_path(source)
    } else if let Some(rest) = source.strip_prefix("hf://") {
        HfFile::parse(rest)?.cache_path(&config().cache_dir)
    } else {
        PathBuf::from(source)
    };
    Ok(path.exists().then_some(path))
}

#[derive(Debug, PartialEq, Eq)]
pub struct HfFile {
    pub repo: String,
    pub path: String,
    pub revision: String,
}

impl HfFile {
    /// `owner/name/path/in/repo[@revision]`.
    pub fn parse(spec: &str) -> Result<Self> {
        let (spec, revision) = match spec.rsplit_once('@') {
            Some((spec, revision)) => (spec, revision.to_string()),
            None => (spec, "main".to_string()),
        };
        let mut parts = spec.splitn(3, '/');
        let (Some(owner), Some(name), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            bail!("`hf://{spec}` should look like hf://<owner>/<repo>/<file>[@revision]")
        };
        if [owner, name, &revision]
            .iter()
            .any(|p| p.is_empty() || p.contains(".."))
            || path.is_empty()
            || path.split('/').any(|p| p == ".." || p.is_empty())
        {
            bail!("invalid hf:// path `hf://{spec}`")
        }
        Ok(Self {
            repo: format!("{owner}/{name}"),
            path: path.to_string(),
            revision,
        })
    }

    pub fn url(&self, endpoint: &str) -> String {
        format!(
            "{}/{}/resolve/{}/{}",
            endpoint.trim_end_matches('/'),
            self.repo,
            self.revision,
            self.path
        )
    }

    pub fn cache_path(&self, cache_dir: &Path) -> PathBuf {
        let mut path = cache_dir
            .join("huggingface")
            .join(&self.repo)
            .join(&self.revision);
        for part in self.path.split('/') {
            path.push(part);
        }
        path
    }
}

fn url_cache_path(url: &str) -> PathBuf {
    let url_path = url.split(['?', '#']).next().unwrap_or(url);
    let url_path = url_path.splitn(4, '/').nth(3).unwrap_or("");
    let suffix = Path::new(url_path)
        .extension()
        .map(|ext| format!(".{}", ext.to_string_lossy()))
        .unwrap_or_default();
    let hex: String = Sha256::digest(url.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    config()
        .cache_dir
        .join("url")
        .join(format!("{hex}{suffix}"))
}

/// One lock per target, so that two threads asking for the same file download it once.
fn target_lock(target: &Path) -> Arc<Mutex<()>> {
    static LOCKS: OnceLock<Mutex<HashMap<PathBuf, Arc<Mutex<()>>>>> = OnceLock::new();
    let mut locks = LOCKS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    locks.entry(target.to_path_buf()).or_default().clone()
}

fn client() -> &'static reqwest::blocking::Client {
    static CLIENT: OnceLock<reqwest::blocking::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::blocking::Client::builder()
            .connect_timeout(Duration::from_secs(20))
            .timeout(Duration::from_secs(600))
            .user_agent(concat!("pocket-tts-server/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("the HTTP client builds")
    })
}

const ATTEMPTS: u32 = 6;

fn fetch(url: &str, target: &Path) -> Result<()> {
    if target.exists() {
        return Ok(());
    }
    let lock = target_lock(target);
    let _guard = lock.lock().unwrap_or_else(|e| e.into_inner());
    if target.exists() {
        return Ok(());
    }
    if config().offline {
        bail!(
            "{} is not in the cache and OFFLINE is set",
            target.display()
        )
    }
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("cannot create {}", dir.display()))?;
    }
    let part = part_path(target);
    let mut last_error = None;
    let mut attempt = 0;
    while attempt < ATTEMPTS {
        let before = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        if attempt > 0 {
            let wait = Duration::from_millis(500 * 2u64.pow(attempt.min(5)));
            log::warn!(
                "retrying {url} in {:?} ({})",
                wait,
                last_error.as_ref().unwrap()
            );
            std::thread::sleep(wait);
        }
        match fetch_once(url, &part) {
            Ok(()) => {
                std::fs::rename(&part, target)
                    .with_context(|| format!("cannot move {} into place", part.display()))?;
                return Ok(());
            }
            Err(e) if e.downcast_ref::<Permanent>().is_some() => return Err(e),
            Err(e) => {
                last_error = Some(e);
                // A transfer that moved forward before failing does not use up an attempt.
                let after = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                if after <= before {
                    attempt += 1;
                }
            }
        }
    }
    Err(last_error.unwrap()).with_context(|| format!("cannot download {url}"))
}

fn part_path(target: &Path) -> PathBuf {
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    target.with_file_name(name)
}

fn is_hub_url(url: &str) -> bool {
    url.starts_with(config().hf_endpoint.trim_end_matches('/'))
}

fn fetch_once(url: &str, part: &Path) -> Result<()> {
    let have = std::fs::metadata(part).map(|m| m.len()).unwrap_or(0);
    let mut request = client().get(url);
    if let Some(token) = config().hf_token.as_deref().filter(|_| is_hub_url(url)) {
        request = request.bearer_auth(token);
    }
    if have > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let mut response = request.send()?;
    let status = response.status();
    if status == reqwest::StatusCode::UNAUTHORIZED || status == reqwest::StatusCode::FORBIDDEN {
        return Err(Permanent::Unauthorized(url.to_string()).into());
    }
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(Permanent::NotFound(url.to_string()).into());
    }
    if status == reqwest::StatusCode::RANGE_NOT_SATISFIABLE && have > 0 {
        // The part file is already whole, or the server changed: start again.
        std::fs::remove_file(part)?;
        bail!("the server refused to resume, starting over");
    }
    if !status.is_success() {
        bail!("HTTP {status} for {url}");
    }
    let resumed = status == reqwest::StatusCode::PARTIAL_CONTENT;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resumed)
        .truncate(!resumed)
        .open(part)?;
    let start = if resumed { have } else { 0 };
    let total = response.content_length().map(|len| len + start);
    if resumed {
        log::info!("resuming {url} at {start} bytes");
    }
    let mut written = start;
    let mut next_report = total.map_or(0.1, |t| {
        ((start as f64 / t as f64) * 10.0).floor() / 10.0 + 0.1
    });
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let n = response.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        file.write_all(&buffer[..n])?;
        written += n as u64;
        if let Some(total) = total.filter(|&t| t > 20_000_000) {
            let fraction = written as f64 / total as f64;
            if fraction >= next_report {
                log::info!(
                    "downloading {}: {:.0}% of {} MB",
                    url.rsplit('/').next().unwrap_or(url),
                    fraction * 100.0,
                    total / 1_000_000
                );
                next_report += 0.1;
            }
        }
    }
    file.flush()?;
    if let Some(total) = total
        && written != total
    {
        bail!("transfer ended at {written} of {total} bytes");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hf_paths_split_into_repo_path_and_revision() {
        let file =
            HfFile::parse("kyutai/pocket-tts/languages/english/model.safetensors@abc").unwrap();
        assert_eq!(file.repo, "kyutai/pocket-tts");
        assert_eq!(file.path, "languages/english/model.safetensors");
        assert_eq!(file.revision, "abc");
        assert_eq!(
            file.url("https://huggingface.co/"),
            "https://huggingface.co/kyutai/pocket-tts/resolve/abc/languages/english/model.safetensors"
        );
        assert_eq!(
            file.cache_path(Path::new("/c")),
            PathBuf::from(
                "/c/huggingface/kyutai/pocket-tts/abc/languages/english/model.safetensors"
            )
        );
        assert_eq!(
            HfFile::parse("user/repo/config.yaml").unwrap().revision,
            "main"
        );
    }

    #[test]
    fn hf_paths_that_escape_the_cache_are_refused() {
        assert!(HfFile::parse("user/repo").is_err());
        assert!(HfFile::parse("user/repo/../../etc/passwd").is_err());
        assert!(HfFile::parse("user/../x").is_err());
        assert!(HfFile::parse("user/repo/a@..").is_err());
    }

    #[test]
    fn part_files_sit_next_to_their_target() {
        assert_eq!(
            part_path(Path::new("/a/model.safetensors")),
            PathBuf::from("/a/model.safetensors.part")
        );
    }
}
