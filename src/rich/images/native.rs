use std::{
    io::{self, Read},
    net::IpAddr,
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{Duration, Instant},
};

use cap_std::{ambient_authority, fs::Dir};
use ureq::{
    Agent, Error,
    config::Config,
    http::Uri,
    unversioned::{
        resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver},
        transport::{DefaultConnector, NextTimeout},
    },
};
use url::Url;

use super::ImageOptions;

pub(super) struct NativeImages {
    options: ImageOptions,
    root: OnceLock<Result<AssetRoot, String>>,
    agent: OnceLock<Agent>,
    remote_elapsed: Duration,
}

struct AssetRoot {
    dir: Dir,
    path: PathBuf,
    original: PathBuf,
    base: PathBuf,
}

impl AssetRoot {
    fn new(options: &ImageOptions) -> Result<Self, String> {
        let root = options
            .asset_root
            .as_deref()
            .or(options.schema_directory.as_deref())
            .ok_or("Local image access requires a schema file or an explicit asset root")?;
        let original = std::path::absolute(root).map_err(|e| format!("Invalid asset root: {e}"))?;
        let path = original
            .canonicalize()
            .map_err(|e| format!("Cannot open image asset root: {e}"))?;
        let dir = Dir::open_ambient_dir(&path, ambient_authority())
            .map_err(|e| format!("Cannot open image asset root: {e}"))?;
        let base = match options.schema_directory.as_deref() {
            Some(schema_dir) => schema_dir
                .canonicalize()
                .map_err(|e| format!("Invalid schema directory: {e}"))?,
            None => path.clone(),
        };
        Ok(Self {
            dir,
            path,
            original,
            base,
        })
    }

    fn read(&self, path: &Path, limit: usize) -> Result<Vec<u8>, String> {
        // Resolve leading parents from the trusted schema directory first. This
        // permits ../assets/chart.png when an explicit root is a sibling.
        // All remaining components (including symlinks) go through the root capability.
        let mut base = self.base.as_path();
        let mut rest = path;
        while let Ok(tail) = rest.strip_prefix("..") {
            base = base.parent().unwrap_or(base);
            rest = tail;
        }
        let candidate = base.join(rest);
        let relative = candidate
            .strip_prefix(&self.path)
            .or_else(|_| candidate.strip_prefix(&self.original))
            .map_err(|_| "Image path is outside the asset root")?;
        // Both operations use the directory capability, including symlink resolution.
        let info = self
            .dir
            .metadata(relative)
            .map_err(|e| format!("Cannot read image under asset root: {e}"))?;
        if !info.is_file() {
            return Err("Image path must be a regular file under the asset root".into());
        }
        let file = self
            .dir
            .open(relative)
            .map_err(|e| format!("Cannot open image under asset root: {e}"))?;
        let info = file.metadata().map_err(|e| e.to_string())?;
        if !info.is_file() || info.len() > limit as u64 {
            return Err("Image is not a regular file within the byte limit".into());
        }
        read_limited(file, limit)
    }
}

impl NativeImages {
    pub fn new(options: &ImageOptions) -> Self {
        Self {
            options: options.clone(),
            root: OnceLock::new(),
            agent: OnceLock::new(),
            remote_elapsed: Duration::ZERO,
        }
    }

    pub fn read(&mut self, src: &str, limit: usize) -> Result<Vec<u8>, String> {
        let local = if Path::new(src).is_absolute() {
            PathBuf::from(src)
        } else if let Ok(url) = Url::parse(src) {
            match url.scheme() {
                "https" => return self.remote(url, limit),
                "file" if url.host_str().is_none_or(|host| host == "localhost") => {
                    url.to_file_path().map_err(|_| "Invalid local file URL")?
                }
                _ => {
                    return Err(
                        "Images require a local file, data URL or opted-in HTTPS URL".into(),
                    );
                }
            }
        } else {
            PathBuf::from(src)
        };
        self.root
            .get_or_init(|| AssetRoot::new(&self.options))
            .as_ref()
            .map_err(Clone::clone)?
            .read(&local, limit)
    }

    fn remote(&mut self, url: Url, limit: usize) -> Result<Vec<u8>, String> {
        if !self.options.allow_remote {
            return Err(
                "Remote images are disabled; enable --allow-remote-images to fetch this figure"
                    .into(),
            );
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err("Image URL must not contain credentials".into());
        }
        let remaining = Duration::from_secs(30)
            .checked_sub(self.remote_elapsed)
            .filter(|time| !time.is_zero())
            .ok_or("Session remote image time limit reached")?;
        let agent = self.agent.get_or_init(|| {
            let config = Config::builder()
                .https_only(true)
                .proxy(None)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(8)))
                .build();
            Agent::with_parts(config, DefaultConnector::default(), PublicResolver)
        });
        let started = Instant::now();
        let fetched = fetch_image(agent, &url, limit, remaining.min(Duration::from_secs(8)));
        self.remote_elapsed += started.elapsed();
        fetched
    }
}

fn fetch_image(
    agent: &Agent,
    url: &Url,
    limit: usize,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let mut response = agent
        .get(url.as_str())
        .config()
        .timeout_global(Some(timeout))
        .build()
        .call()
        .map_err(|error| format!("HTTPS image request failed: {error}"))?;
    if !response.status().is_success() {
        return Err(format!("Image server returned {}", response.status()));
    }
    read_limited(response.body_mut().as_reader(), limit)
}

fn read_limited(reader: impl Read, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Image read failed: {error}"))?;
    if bytes.len() > limit {
        return Err("Image exceeds the per-image or session byte limit".into());
    }
    Ok(bytes)
}

#[derive(Debug)]
struct PublicResolver;

impl Resolver for PublicResolver {
    fn resolve(
        &self,
        uri: &Uri,
        config: &Config,
        timeout: NextTimeout,
    ) -> Result<ResolvedSocketAddrs, Error> {
        let addresses = DefaultResolver::default().resolve(uri, config, timeout)?;
        if addresses
            .iter()
            .any(|address| !public_address(address.ip()))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "Remote images require public Internet addresses",
            )
            .into());
        }
        // The connector receives exactly the validated addresses with no second DNS lookup.
        Ok(addresses)
    }
}

// Restrict outbound image traffic to public unicast. Special-use allocations
// come from the IANA IPv4/IPv6 Special-Purpose Address Registries.
fn public_address(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, c, _] = ip.octets();
            a != 0
                && a != 10
                && a != 127
                && a < 224
                && !matches!(
                    (a, b, c),
                    (100, 64..=127, _)
                        | (169, 254, _)
                        | (172, 16..=31, _)
                        | (192, 0, 0 | 2)
                        | (192, 88, 99)
                        | (192, 168, _)
                        | (198, 18 | 19, _)
                        | (198, 51, 100)
                        | (203, 0, 113)
                )
        }
        IpAddr::V6(ip) => {
            let [a, b, ..] = ip.segments();
            (0x2000..0x4000).contains(&a)
                && !matches!(
                    (a, b),
                    (0x2001, 0..=0x1ff | 0xdb8) | (0x2002, _) | (0x3fff, 0..=0x0fff)
                )
        }
    }
}
