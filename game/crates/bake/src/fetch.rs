//! HTTP downloads through the cache.

use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use crate::cache;

const USER_AGENT: &str = "map-bake/0.1";
const TRIES: u32 = 6;
/// Longer after each failure in a row, as a busy server asks for.
const RETRY_PAUSE: Duration = Duration::from_secs(20);
/// Between one download and the next from a server.
const PAUSE: Duration = Duration::from_secs(1);
const MAX_BODY: u64 = 2 << 30;

pub struct Fetcher {
    dir: PathBuf,
    /// `None` when offline: no request can be made at all.
    agent: Option<ureq::Agent>,
}

impl Fetcher {
    pub fn new(dir: PathBuf, offline: bool) -> Fetcher {
        let agent = (!offline).then(|| {
            ureq::Agent::config_builder()
                .user_agent(USER_AGENT)
                .timeout_global(Some(Duration::from_secs(900)))
                .build()
                .into()
        });
        Fetcher { dir, agent }
    }

    /// The response cached under `key`, or else downloaded, checked with
    /// `parse` and only then cached. Errors name `source`.
    pub fn get<T>(
        &self,
        source: &str,
        key: &str,
        url: &str,
        query: &[(&str, String)],
        parse: impl Fn(&[u8]) -> Result<T, String>,
    ) -> Result<T, String> {
        let path = self.dir.join(key);
        if let Some(bytes) = cache::read(&path) {
            return parse(&bytes).map_err(|e| format!("{source}: cached {}: {e}", path.display()));
        }
        let Some(agent) = &self.agent else {
            return Err(format!(
                "{source}: {} is not in the cache and --offline is set",
                path.display()
            ));
        };
        eprintln!("{source}: downloading {key}");
        let mut error = String::new();
        for attempt in 0..TRIES {
            if attempt > 0 {
                let pause = RETRY_PAUSE * attempt;
                eprintln!("{source}: {error}; retrying in {} s", pause.as_secs());
                sleep(pause);
            }
            match download(agent, url, query).and_then(|bytes| Ok((parse(&bytes)?, bytes))) {
                Ok((value, bytes)) => {
                    cache::write(&path, &bytes)
                        .map_err(|e| format!("{source}: writing {}: {e}", path.display()))?;
                    sleep(PAUSE);
                    return Ok(value);
                }
                Err(e) => error = e,
            }
        }
        Err(format!("{source}: {error}"))
    }
}

fn download(agent: &ureq::Agent, url: &str, query: &[(&str, String)]) -> Result<Vec<u8>, String> {
    let fail = |e: ureq::Error| format!("request to {url} failed: {e}");
    let mut response = agent
        .get(url)
        .query_pairs(query.iter().map(|(k, v)| (*k, v.as_str())))
        .call()
        .map_err(fail)?;
    response
        .body_mut()
        .with_config()
        .limit(MAX_BODY)
        .read_to_vec()
        .map_err(fail)
}
